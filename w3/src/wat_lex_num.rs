use crate::error::DecodeError;
use crate::wat_lexer::Token;

fn strip_underscores(s: &str) -> String {
    s.chars().filter(|&c| c != '_').collect()
}

fn parse_hex_digits(s: &str) -> Result<u64, DecodeError> {
    let clean = strip_underscores(s);
    if clean.is_empty() {
        return Err(DecodeError::Other("empty hex literal".into()));
    }
    u64::from_str_radix(&clean, 16)
        .map_err(|e| DecodeError::Other(format!("bad hex int: {e}")))
}

fn parse_dec_digits(s: &str) -> Result<u64, DecodeError> {
    let clean = strip_underscores(s);
    if clean.is_empty() {
        return Err(DecodeError::Other("empty decimal literal".into()));
    }
    clean
        .parse::<u64>()
        .map_err(|e| DecodeError::Other(format!("bad dec int: {e}")))
}

/// Try to parse a hex float from `body` (after optional sign has been stripped).
/// `body` must start after the "0x" prefix.
fn parse_hex_float(hex_body: &str, negative: bool) -> Result<f64, DecodeError> {
    // Reconstruct a string that Rust can't parse natively; we compute manually.
    // Format: HEXDIGITS[.HEXDIGITS][p[+-]DIGITS]
    let (mantissa_str, exp_str) = match hex_body.to_ascii_lowercase().find('p') {
        Some(idx) => (&hex_body[..idx], Some(&hex_body[idx + 1..])),
        None => (hex_body, None),
    };
    let (int_part, frac_part) = match mantissa_str.find('.') {
        Some(idx) => (&mantissa_str[..idx], Some(&mantissa_str[idx + 1..])),
        None => (mantissa_str, None),
    };
    let int_clean = strip_underscores(int_part);
    let mut value: f64 = 0.0;
    for ch in int_clean.chars() {
        let d = ch
            .to_digit(16)
            .ok_or_else(|| DecodeError::Other("bad hex float digit".into()))?;
        value = value * 16.0 + d as f64;
    }
    if let Some(frac) = frac_part {
        let frac_clean = strip_underscores(frac);
        let mut place = 1.0_f64 / 16.0;
        for ch in frac_clean.chars() {
            let d = ch
                .to_digit(16)
                .ok_or_else(|| DecodeError::Other("bad hex float frac digit".into()))?;
            value += d as f64 * place;
            place /= 16.0;
        }
    }
    if let Some(es) = exp_str {
        let exp_clean = strip_underscores(es);
        let exp: i32 = exp_clean
            .parse()
            .map_err(|e| DecodeError::Other(format!("bad hex float exp: {e}")))?;
        value *= (2.0_f64).powi(exp);
    }
    if negative {
        value = -value;
    }
    Ok(value)
}

/// Parse a decimal float from `body` (sign already stripped).
fn parse_dec_float(body: &str, negative: bool) -> Result<f64, DecodeError> {
    let clean = strip_underscores(body);
    let value: f64 = clean
        .parse()
        .map_err(|e| DecodeError::Other(format!("bad float: {e}")))?;
    Ok(if negative { -value } else { value })
}

/// Given the full numeric token string, classify and return the appropriate Token.
pub fn classify_number(tok: &str) -> Result<Token, DecodeError> {
    let (sign, body) = if tok.starts_with('+') {
        (Some('+'), &tok[1..])
    } else if tok.starts_with('-') {
        (Some('-'), &tok[1..])
    } else {
        (None, tok)
    };
    let negative = sign == Some('-');

    // inf
    if body == "inf" {
        return Ok(Token::Inf(negative));
    }
    // nan / nan:0xN
    if body == "nan" {
        return Ok(Token::Nan);
    }
    if body.starts_with("nan:0x") {
        let hex_part = &body[6..];
        let payload = parse_hex_digits(hex_part)?;
        return Ok(Token::NanPayload(payload));
    }

    let is_hex = body.starts_with("0x") || body.starts_with("0X");
    let num_body = if is_hex { &body[2..] } else { body };

    // Determine if float: contains '.', or 'e'/'E' (dec) or 'p'/'P' (hex)
    let is_float = if is_hex {
        num_body.contains('.') || num_body.to_ascii_lowercase().contains('p')
    } else {
        num_body.contains('.') || num_body.to_ascii_lowercase().contains('e')
    };

    if is_float {
        let val = if is_hex {
            parse_hex_float(num_body, negative)?
        } else {
            parse_dec_float(body, negative)?
        };
        return Ok(Token::Float(val));
    }

    // Integer
    let raw = if is_hex {
        parse_hex_digits(num_body)?
    } else {
        parse_dec_digits(num_body)?
    };

    match sign {
        Some('+') => Ok(Token::SignedInt(raw as i64)),
        Some('-') => Ok(Token::SignedInt(-(raw as i64))),
        _ => Ok(Token::UnsignedInt(raw)),
    }
}
