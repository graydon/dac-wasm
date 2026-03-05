use crate::error::DecodeError;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.to_string())
}

pub fn is_idchar(c: char) -> bool {
    matches!(c,
        '0'..='9' | 'A'..='Z' | 'a'..='z' |
        '!' | '#' | '$' | '%' | '&' | '\'' | '*' | '+' | '-' | '.' | '/' |
        ':' | '<' | '=' | '>' | '?' | '@' | '\\' | '^' | '_' | '`' | '|' | '~'
    )
}

pub fn read_idchars(input: &[char], pos: &mut usize) -> String {
    let start = *pos;
    while *pos < input.len() && is_idchar(input[*pos]) {
        *pos += 1;
    }
    input[start..*pos].iter().collect()
}

pub fn skip_whitespace_and_comments(input: &[char], pos: &mut usize) -> Result<(), DecodeError> {
    loop {
        // whitespace
        while *pos < input.len() && matches!(input[*pos], ' ' | '\t' | '\n' | '\r') {
            *pos += 1;
        }
        if *pos >= input.len() {
            return Ok(());
        }
        // line comment
        if *pos + 1 < input.len() && input[*pos] == ';' && input[*pos + 1] == ';' {
            *pos += 2;
            while *pos < input.len() && input[*pos] != '\n' {
                *pos += 1;
            }
            continue;
        }
        // block comment (nesting)
        if *pos + 1 < input.len() && input[*pos] == '(' && input[*pos + 1] == ';' {
            *pos += 2;
            let mut depth = 1u32;
            while *pos < input.len() && depth > 0 {
                if *pos + 1 < input.len() {
                    if input[*pos] == '(' && input[*pos + 1] == ';' {
                        depth += 1;
                        *pos += 2;
                        continue;
                    }
                    if input[*pos] == ';' && input[*pos + 1] == ')' {
                        depth -= 1;
                        *pos += 2;
                        continue;
                    }
                }
                *pos += 1;
            }
            if depth != 0 {
                return Err(err("unterminated block comment"));
            }
            continue;
        }
        break;
    }
    Ok(())
}

fn strip_underscores(s: &str) -> String {
    s.chars().filter(|&c| c != '_').collect()
}

fn parse_hex_u64(s: &str) -> Result<u64, DecodeError> {
    u64::from_str_radix(&strip_underscores(s), 16).map_err(|_| err("invalid hex integer"))
}

fn parse_dec_u64(s: &str) -> Result<u64, DecodeError> {
    strip_underscores(s).parse::<u64>().map_err(|_| err("invalid decimal integer"))
}

/// Classify a numeric token string into a Token.
pub fn classify_number(s: &str) -> Result<super::wat_lexer::Token, DecodeError> {
    use super::wat_lexer::Token;
    let (sign, body) = if s.starts_with('+') {
        (Some('+'), &s[1..])
    } else if s.starts_with('-') {
        (Some('-'), &s[1..])
    } else {
        (None, s)
    };

    // inf
    if body == "inf" {
        return Ok(Token::Inf(sign == Some('-')));
    }
    // nan / nan:0xN
    if body == "nan" {
        return Ok(Token::Nan);
    }
    if let Some(rest) = body.strip_prefix("nan:0x") {
        let payload = parse_hex_u64(rest)?;
        return Ok(Token::NanPayload(payload));
    }

    let is_hex = body.starts_with("0x") || body.starts_with("0X");
    let is_float = if is_hex {
        let after = &body[2..];
        after.contains('.') || after.contains('p') || after.contains('P')
    } else {
        body.contains('.') || body.contains('e') || body.contains('E')
    };

    if is_float {
        let f = parse_float(s)?;
        return Ok(Token::Float(f));
    }

    // integer
    let raw = if is_hex { &body[2..] } else { body };
    let val = if is_hex { parse_hex_u64(raw)? } else { parse_dec_u64(raw)? };

    match sign {
        Some('+') => Ok(Token::SignedInt(val as i64)),
        Some('-') => Ok(Token::SignedInt(-(val as i64))),
        _ => Ok(Token::UnsignedInt(val)),
    }
}

fn parse_float(s: &str) -> Result<f64, DecodeError> {
    let (sign, body) = if s.starts_with('+') {
        (1.0f64, &s[1..])
    } else if s.starts_with('-') {
        (-1.0f64, &s[1..])
    } else {
        (1.0f64, s)
    };

    if body.starts_with("0x") || body.starts_with("0X") {
        parse_hex_float(sign, &body[2..])
    } else {
        let clean = strip_underscores(body);
        let v: f64 = clean.parse().map_err(|_| err("invalid float"))?;
        Ok(sign * v)
    }
}

fn parse_hex_float(sign: f64, body: &str) -> Result<f64, DecodeError> {
    // body is after "0x", e.g. "1.fp+10"
    let (mantissa_str, exp) = if let Some(i) = body.find(|c: char| c == 'p' || c == 'P') {
        (&body[..i], body[i + 1..].parse::<i32>().map_err(|_| err("invalid hex float exponent"))?)
    } else {
        (body, 0i32)
    };

    let (int_s, frac_s) = if let Some(dot) = mantissa_str.find('.') {
        (&mantissa_str[..dot], &mantissa_str[dot + 1..])
    } else {
        (mantissa_str, "")
    };

    let int_part = if int_s.is_empty() { 0u64 } else { parse_hex_u64(int_s)? };
    let mut value = int_part as f64;

    if !frac_s.is_empty() {
        let clean = strip_underscores(frac_s);
        let frac_val = u64::from_str_radix(&clean, 16).map_err(|_| err("invalid hex frac"))?;
        value += frac_val as f64 / 16f64.powi(clean.len() as i32);
    }

    value *= (2.0f64).powi(exp);
    Ok(sign * value)
}

pub fn parse_string(input: &[char], pos: &mut usize) -> Result<Vec<u8>, DecodeError> {
    assert_eq!(input[*pos], '"');
    *pos += 1;
    let mut bytes = Vec::new();
    while *pos < input.len() {
        let c = input[*pos];
        if c == '"' {
            *pos += 1;
            return Ok(bytes);
        }
        if c == '\\' {
            *pos += 1;
            if *pos >= input.len() {
                return Err(err("unterminated string escape"));
            }
            let esc = input[*pos];
            *pos += 1;
            match esc {
                't' => bytes.push(0x09),
                'n' => bytes.push(0x0A),
                'r' => bytes.push(0x0D),
                '"' => bytes.push(0x22),
                '\'' => bytes.push(0x27),
                '\\' => bytes.push(0x5C),
                'u' => {
                    if *pos >= input.len() || input[*pos] != '{' {
                        return Err(err("expected '{' in unicode escape"));
                    }
                    *pos += 1;
                    let start = *pos;
                    while *pos < input.len() && input[*pos] != '}' {
                        *pos += 1;
                    }
                    if *pos >= input.len() {
                        return Err(err("unterminated unicode escape"));
                    }
                    let hex: String = input[start..*pos].iter().collect();
                    *pos += 1; // skip '}'
                    let cp = u32::from_str_radix(&hex, 16).map_err(|_| err("invalid unicode escape"))?;
                    let ch = char::from_u32(cp).ok_or_else(|| err("invalid unicode scalar"))?;
                    let mut buf = [0u8; 4];
                    let encoded = ch.encode_utf8(&mut buf);
                    bytes.extend_from_slice(encoded.as_bytes());
                }
                _ if esc.is_ascii_hexdigit() => {
                    if *pos >= input.len() || !input[*pos].is_ascii_hexdigit() {
                        return Err(err("expected two hex digits in \\HH escape"));
                    }
                    let hi = esc.to_digit(16).unwrap() as u8;
                    let lo = input[*pos].to_digit(16).unwrap() as u8;
                    *pos += 1;
                    bytes.push(hi * 16 + lo);
                }
                _ => return Err(err("invalid string escape")),
            }
        } else {
            let code = c as u32;
            if code < 0x20 || code == 0x7F {
                return Err(err("invalid character in string"));
            }
            let mut buf = [0u8; 4];
            let encoded = c.encode_utf8(&mut buf);
            bytes.extend_from_slice(encoded.as_bytes());
            *pos += 1;
        }
    }
    Err(err("unterminated string literal"))
}
