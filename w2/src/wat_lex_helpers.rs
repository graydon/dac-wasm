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

// Re-export classify_number so existing `use crate::wat_lex_helpers::classify_number` still works.
pub(crate) use crate::wat_lex_helpers_ext::classify_number;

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
