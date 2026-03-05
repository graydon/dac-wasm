use crate::error::DecodeError;
use crate::wat_lex_impl::{
    classify_number, is_idchar, parse_string, read_idchars, skip_whitespace_and_comments,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LParen,
    RParen,
    Keyword(String),
    UnsignedInt(u64),
    SignedInt(i64),
    Float(f64),
    Inf(bool),
    Nan,
    NanPayload(u64),
    Str(Vec<u8>),
    Id(String),
    Reserved(String),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, DecodeError> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let mut tokens = Vec::new();

    loop {
        skip_whitespace_and_comments(&chars, &mut pos)?;
        if pos >= chars.len() {
            break;
        }
        let c = chars[pos];

        match c {
            '(' => {
                tokens.push(Token::LParen);
                pos += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                pos += 1;
            }
            '"' => {
                let bytes = parse_string(&chars, &mut pos)?;
                tokens.push(Token::Str(bytes));
            }
            '$' => {
                pos += 1; // skip '$'
                let name = read_idchars(&chars, &mut pos);
                tokens.push(Token::Id(format!("${}", name)));
            }
            _ if starts_number(c, &chars, pos) => {
                let tok_str = read_num_token(&chars, &mut pos);
                tokens.push(classify_number(&tok_str)?);
            }
            'a'..='z' => {
                let kw = read_idchars(&chars, &mut pos);
                // "inf", "nan", "nan:0x..." are numeric literals, not keywords
                if kw == "inf" || kw == "nan" || kw.starts_with("nan:0x") {
                    tokens.push(classify_number(&kw)?);
                } else {
                    tokens.push(Token::Keyword(kw));
                }
            }
            _ if is_idchar(c) => {
                let s = read_idchars(&chars, &mut pos);
                tokens.push(Token::Reserved(s));
            }
            _ => {
                return Err(DecodeError::Other(format!(
                    "unexpected character: {:?}",
                    c
                )));
            }
        }
    }
    Ok(tokens)
}

/// Check if the current position starts a numeric token.
fn starts_number(c: char, chars: &[char], pos: usize) -> bool {
    if c.is_ascii_digit() {
        return true;
    }
    if (c == '+' || c == '-') && pos + 1 < chars.len() {
        let next = chars[pos + 1];
        if next.is_ascii_digit() {
            return true;
        }
        // +inf, -inf, +nan, -nan
        if next == 'i' || next == 'n' {
            return true;
        }
    }
    false
}

/// Read a full numeric token (digits, hex prefix, dots, exponent parts, nan:0x..., inf).
fn read_num_token(chars: &[char], pos: &mut usize) -> String {
    let start = *pos;
    // optional sign
    if *pos < chars.len() && (chars[*pos] == '+' || chars[*pos] == '-') {
        *pos += 1;
    }
    // Read idchars (all num-like tokens are subsets of idchars, plus ':' is an idchar)
    read_idchars(chars, pos);
    chars[start..*pos].iter().collect()
}
