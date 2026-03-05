use crate::error::DecodeError;

/// Cursor over a byte slice for lexing.
pub(crate) struct Cursor<'a> {
    pub src: &'a [u8],
    pub pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(src: &'a [u8]) -> Self {
        Self { src, pos: 0 }
    }
    pub fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }
    pub fn advance(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

}

pub(crate) fn is_idchar(b: u8) -> bool {
    matches!(b, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z'
        | b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*' | b'+' | b'-' | b'.'
        | b'/' | b':' | b'<' | b'=' | b'>' | b'?' | b'@' | b'\\' | b'^' | b'_'
        | b'`' | b'|' | b'~')
}

pub(crate) fn skip_whitespace_and_comments(c: &mut Cursor) -> Result<(), DecodeError> {
    loop {
        match c.peek() {
            Some(b' ' | b'\t' | b'\n' | b'\r') => { c.advance(); }
            Some(b';') if c.src.get(c.pos + 1) == Some(&b';') => {
                c.pos += 2;
                while let Some(b) = c.peek() {
                    c.advance();
                    if b == b'\n' { break; }
                }
            }
            Some(b'(') if c.src.get(c.pos + 1) == Some(&b';') => {
                c.pos += 2;
                let mut depth: u32 = 1;
                while depth > 0 {
                    match c.advance() {
                        None => return Err(DecodeError::Other("unterminated block comment".into())),
                        Some(b'(') if c.peek() == Some(b';') => { c.advance(); depth += 1; }
                        Some(b';') if c.peek() == Some(b')') => { c.advance(); depth -= 1; }
                        _ => {}
                    }
                }
            }
            _ => return Ok(()),
        }
    }
}

pub(crate) fn read_idchars(c: &mut Cursor) -> String {
    let start = c.pos;
    while c.peek().map_or(false, is_idchar) {
        c.advance();
    }
    String::from_utf8_lossy(&c.src[start..c.pos]).into_owned()
}

/// Strip underscores from a digit string.
fn strip_us(s: &str) -> String {
    s.chars().filter(|&ch| ch != '_').collect()
}

/// Parse a numeric token from the raw idchar span. Returns the Token variant.
pub(crate) fn classify_number(raw: &str) -> super::wat_lexer::Token {
    use super::wat_lexer::Token;
    let (negative, body) = if let Some(rest) = raw.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = raw.strip_prefix('+') {
        (false, rest)
    } else {
        (false, raw) // no sign ⇒ unsigned path
    };
    let signed = raw.starts_with('+') || raw.starts_with('-');

    // inf
    if body == "inf" {
        return Token::Inf(negative);
    }
    // nan / nan:0xHEX
    if body == "nan" {
        return Token::Nan;
    }
    if let Some(hex) = body.strip_prefix("nan:0x") {
        let hex = strip_us(hex);
        if let Ok(v) = u64::from_str_radix(&hex, 16) {
            return Token::NanPayload(v);
        }
        return Token::Reserved(raw.to_string());
    }

    // Determine hex vs decimal
    let is_hex = body.starts_with("0x") || body.starts_with("0X");
    let digits_part = if is_hex { &body[2..] } else { body };

    // Check if it's a float (has '.', 'e'/'E' for dec, 'p'/'P' for hex)
    let is_float = if is_hex {
        digits_part.contains('.') || digits_part.contains('p') || digits_part.contains('P')
    } else {
        digits_part.contains('.') || digits_part.contains('e') || digits_part.contains('E')
    };

    if is_float {
        if let Some(f) = parse_float(negative, is_hex, digits_part) {
            return Token::Float(f);
        }
        return Token::Reserved(raw.to_string());
    }

    // Integer
    let clean = strip_us(digits_part);
    if signed {
        // SignedInt
        let val = if is_hex {
            u64::from_str_radix(&clean, 16).ok()
        } else {
            clean.parse::<u64>().ok()
        };
        match val {
            Some(v) => {
                let i = if negative { -(v as i64) } else { v as i64 };
                Token::SignedInt(i)
            }
            None => Token::Reserved(raw.to_string()),
        }
    } else {
        let val = if is_hex {
            u64::from_str_radix(&clean, 16).ok()
        } else {
            clean.parse::<u64>().ok()
        };
        match val {
            Some(v) => Token::UnsignedInt(v),
            None => Token::Reserved(raw.to_string()),
        }
    }
}

fn parse_float(negative: bool, is_hex: bool, digits: &str) -> Option<f64> {
    // Build a string that Rust's f64 parser (or manual hex-float) can handle.
    let sign_str = if negative { "-" } else { "" };
    if !is_hex {
        // Decimal float — clean underscores and parse via stdlib
        let clean = strip_us(digits);
        let s = format!("{}{}", sign_str, clean);
        return s.parse::<f64>().ok();
    }
    // Hex float: significand * 2^exp
    let d = strip_us(digits);
    let (mantissa_str, exp_str) = if let Some(i) = d.find(|c: char| c == 'p' || c == 'P') {
        (&d[..i], Some(&d[i + 1..]))
    } else {
        (d.as_str(), None)
    };
    let (int_part, frac_part) = if let Some(dot) = mantissa_str.find('.') {
        (&mantissa_str[..dot], Some(&mantissa_str[dot + 1..]))
    } else {
        (mantissa_str, None)
    };
    // Convert integer part
    let mut value: f64 = u64::from_str_radix(int_part, 16).ok()? as f64;
    if let Some(frac) = frac_part {
        if !frac.is_empty() {
            let frac_val = u64::from_str_radix(frac, 16).ok()? as f64;
            value += frac_val / 16f64.powi(frac.len() as i32);
        }
    }
    let exp: i32 = match exp_str {
        Some(e) if !e.is_empty() => e.parse().ok()?,
        _ => 0,
    };
    value *= (2.0f64).powi(exp);
    if negative { value = -value; }
    Some(value)
}

/// Parse a WAT string literal. Cursor should be just past the opening '"'.
pub(crate) fn parse_string(c: &mut Cursor) -> Result<Vec<u8>, DecodeError> {
    let mut buf = Vec::new();
    loop {
        match c.advance() {
            None => return Err(DecodeError::Other("unterminated string".into())),
            Some(b'"') => return Ok(buf),
            Some(b'\\') => {
                match c.advance() {
                    None => return Err(DecodeError::Other("unterminated escape".into())),
                    Some(b't') => buf.push(0x09),
                    Some(b'n') => buf.push(0x0A),
                    Some(b'r') => buf.push(0x0D),
                    Some(b'"') => buf.push(0x22),
                    Some(b'\'') => buf.push(0x27),
                    Some(b'\\') => buf.push(0x5C),
                    Some(b'u') => {
                        if c.advance() != Some(b'{') {
                            return Err(DecodeError::Other("expected '{' in \\u escape".into()));
                        }
                        let start = c.pos;
                        while c.peek().map_or(false, |b| b != b'}') { c.advance(); }
                        let hex = std::str::from_utf8(&c.src[start..c.pos])
                            .map_err(|_| DecodeError::Other("bad unicode escape".into()))?;
                        let cp = u32::from_str_radix(hex, 16)
                            .map_err(|_| DecodeError::Other("bad unicode codepoint".into()))?;
                        let ch = char::from_u32(cp)
                            .ok_or_else(|| DecodeError::Other("invalid unicode scalar".into()))?;
                        let mut tmp = [0u8; 4];
                        buf.extend_from_slice(ch.encode_utf8(&mut tmp).as_bytes());
                        if c.advance() != Some(b'}') {
                            return Err(DecodeError::Other("expected '}' in \\u escape".into()));
                        }
                    }
                    Some(h1) if h1.is_ascii_hexdigit() => {
                        let h2 = c.advance().ok_or_else(|| DecodeError::Other("truncated hex escape".into()))?;
                        let byte = hex_byte(h1, h2)?;
                        buf.push(byte);
                    }
                    Some(other) => return Err(DecodeError::Other(format!("unknown escape: \\{}", other as char))),
                }
            }
            Some(b) if b >= 0x20 && b != 0x7F => buf.push(b),
            Some(b) => return Err(DecodeError::Other(format!("invalid string char: 0x{:02x}", b))),
        }
    }
}

fn hex_byte(h1: u8, h2: u8) -> Result<u8, DecodeError> {
    let hi = hex_val(h1)?;
    let lo = hex_val(h2)?;
    Ok((hi << 4) | lo)
}

fn hex_val(b: u8) -> Result<u8, DecodeError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(DecodeError::Other(format!("invalid hex digit: {}", b as char))),
    }
}
