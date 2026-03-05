use crate::error::DecodeError;

/// Encode a Unicode scalar value as UTF-8 bytes, appending to `out`.
fn encode_utf8(codepoint: u32, out: &mut Vec<u8>) -> Result<(), DecodeError> {
    if codepoint > 0x10FFFF || (0xD800..=0xDFFF).contains(&codepoint) {
        return Err(DecodeError::Other(format!(
            "invalid unicode scalar: 0x{codepoint:X}"
        )));
    }
    let ch = char::from_u32(codepoint)
        .ok_or_else(|| DecodeError::Other(format!("invalid codepoint: 0x{codepoint:X}")))?;
    let mut buf = [0u8; 4];
    let encoded = ch.encode_utf8(&mut buf);
    out.extend_from_slice(encoded.as_bytes());
    Ok(())
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Parse a WAT string literal starting just after the opening `"`.
/// Returns (byte contents, number of bytes consumed including closing `"`).
pub fn parse_string(src: &[u8]) -> Result<(Vec<u8>, usize), DecodeError> {
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        if i >= src.len() {
            return Err(DecodeError::Other("unterminated string".into()));
        }
        let b = src[i];
        if b == b'"' {
            return Ok((out, i + 1));
        }
        if b == b'\\' {
            i += 1;
            if i >= src.len() {
                return Err(DecodeError::Other("unterminated escape".into()));
            }
            match src[i] {
                b't' => { out.push(0x09); i += 1; }
                b'n' => { out.push(0x0A); i += 1; }
                b'r' => { out.push(0x0D); i += 1; }
                b'"' => { out.push(0x22); i += 1; }
                b'\'' => { out.push(0x27); i += 1; }
                b'\\' => { out.push(0x5C); i += 1; }
                b'u' => {
                    // \u{HEXNUM}
                    i += 1;
                    if i >= src.len() || src[i] != b'{' {
                        return Err(DecodeError::Other("expected '{' after \\u".into()));
                    }
                    i += 1; // skip '{'
                    let start = i;
                    while i < src.len() && src[i] != b'}' {
                        i += 1;
                    }
                    if i >= src.len() {
                        return Err(DecodeError::Other("unterminated \\u{".into()));
                    }
                    let hex_str = std::str::from_utf8(&src[start..i])
                        .map_err(|_| DecodeError::Other("bad unicode escape".into()))?;
                    let cp = u32::from_str_radix(hex_str, 16)
                        .map_err(|_| DecodeError::Other("bad unicode hex".into()))?;
                    encode_utf8(cp, &mut out)?;
                    i += 1; // skip '}'
                }
                c => {
                    // \HH — two hex digits
                    let hi = hex_val(c)
                        .ok_or_else(|| DecodeError::Other("bad escape char".into()))?;
                    i += 1;
                    if i >= src.len() {
                        return Err(DecodeError::Other("incomplete hex escape".into()));
                    }
                    let lo = hex_val(src[i])
                        .ok_or_else(|| DecodeError::Other("bad hex escape digit".into()))?;
                    out.push(hi << 4 | lo);
                    i += 1;
                }
            }
            continue;
        }
        if b < 0x20 || b == 0x7F {
            return Err(DecodeError::Other(format!(
                "illegal char 0x{b:02X} in string"
            )));
        }
        out.push(b);
        i += 1;
    }
}
