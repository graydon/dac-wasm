//! Extended lexer helpers — number classification and float parsing.

use crate::wat_lexer::Token;

/// Strip underscores from a digit string.
fn strip_us(s: &str) -> String {
    s.chars().filter(|&ch| ch != '_').collect()
}

/// Parse a numeric token from the raw idchar span. Returns the Token variant.
pub(crate) fn classify_number(raw: &str) -> Token {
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
