//! WAT (WebAssembly Text Format) lexer / tokenizer.

use crate::error::DecodeError;
use crate::wat_lex_helpers::{
    skip_whitespace_and_comments, read_idchars, classify_number, parse_string,
    Cursor,
};

/// A single WAT token.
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

/// Tokenize a WAT source string into a sequence of tokens.
pub fn tokenize(input: &str) -> Result<Vec<Token>, DecodeError> {
    let mut c = Cursor::new(input.as_bytes());
    let mut tokens = Vec::new();

    loop {
        skip_whitespace_and_comments(&mut c)?;
        let b = match c.peek() {
            None => break,
            Some(b) => b,
        };

        match b {
            b'(' => {
                // Block comment "(;" is already consumed by skip helper, so if we
                // reach here it's a real LParen.
                c.advance();
                tokens.push(Token::LParen);
            }
            b')' => {
                c.advance();
                tokens.push(Token::RParen);
            }
            b'"' => {
                c.advance(); // skip opening quote
                let bytes = parse_string(&mut c)?;
                tokens.push(Token::Str(bytes));
            }
            b'$' => {
                c.advance(); // skip '$'
                let name = read_idchars(&mut c);
                tokens.push(Token::Id(format!("${}", name)));
            }
            b if b.is_ascii_digit()
                || ((b == b'+' || b == b'-')
                    && looks_like_number(&c)) =>
            {
                let raw = read_idchars(&mut c);
                tokens.push(classify_number(&raw));
            }
            b if b.is_ascii_lowercase() => {
                let kw = read_idchars(&mut c);
                if kw == "inf" || kw == "nan" || kw.starts_with("nan:0x") {
                    tokens.push(classify_number(&kw));
                } else {
                    tokens.push(Token::Keyword(kw));
                }
            }
            _ => {
                // Reserved — consume idchars if any, else single byte
                let tok = read_idchars(&mut c);
                if tok.is_empty() {
                    c.advance();
                    tokens.push(Token::Reserved(String::from(b as char)));
                } else {
                    tokens.push(Token::Reserved(tok));
                }
            }
        }
    }

    Ok(tokens)
}

/// Peek ahead to decide if +/- starts a numeric token (not just a keyword-like idchar run).
fn looks_like_number(c: &Cursor) -> bool {
    // pos is at '+' or '-'; check the byte after it
    match c.src.get(c.pos + 1) {
        Some(b) if b.is_ascii_digit() => true,
        Some(b'i') => c.src.get(c.pos + 2) == Some(&b'n') && c.src.get(c.pos + 3) == Some(&b'f'),
        Some(b'n') => c.src.get(c.pos + 2) == Some(&b'a') && c.src.get(c.pos + 3) == Some(&b'n'),
        _ => false,
    }
}
