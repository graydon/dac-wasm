pub use crate::wat_lex_impl_aux::{classify_number, parse_string};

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

pub(crate) fn strip_underscores(s: &str) -> String {
    s.chars().filter(|&c| c != '_').collect()
}

pub(crate) fn parse_hex_u64(s: &str) -> Result<u64, DecodeError> {
    u64::from_str_radix(&strip_underscores(s), 16).map_err(|_| err("invalid hex integer"))
}

pub(crate) fn parse_dec_u64(s: &str) -> Result<u64, DecodeError> {
    strip_underscores(s).parse::<u64>().map_err(|_| err("invalid decimal integer"))
}
