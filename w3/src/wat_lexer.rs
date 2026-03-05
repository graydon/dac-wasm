use crate::error::DecodeError;
use crate::wat_lex_num::classify_number;
use crate::wat_lex_str::parse_string;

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

fn is_idchar(c: u8) -> bool {
    matches!(c,
        b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z'
        | b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*' | b'+' | b'-' | b'.'
        | b'/' | b':' | b'<' | b'=' | b'>' | b'?' | b'@' | b'\\' | b'^' | b'_'
        | b'`' | b'|' | b'~'
    )
}

struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Self {
        Lexer { src: input.as_bytes(), pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek2(&self) -> Option<u8> {
        self.src.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> u8 {
        let b = self.src[self.pos];
        self.pos += 1;
        b
    }

    fn skip_whitespace_and_comments(&mut self) -> Result<(), DecodeError> {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n' | b'\r') => { self.pos += 1; }
                Some(b';') if self.peek2() == Some(b';') => {
                    // line comment
                    self.pos += 2;
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == b'\n' { break; }
                    }
                }
                Some(b'(') if self.peek2() == Some(b';') => {
                    self.skip_block_comment()?;
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn skip_block_comment(&mut self) -> Result<(), DecodeError> {
        self.pos += 2; // skip "(;"
        let mut depth: u32 = 1;
        while depth > 0 {
            if self.pos + 1 >= self.src.len() {
                return Err(DecodeError::Other("unterminated block comment".into()));
            }
            let a = self.src[self.pos];
            let b = self.src[self.pos + 1];
            if a == b'(' && b == b';' {
                depth += 1;
                self.pos += 2;
            } else if a == b';' && b == b')' {
                depth -= 1;
                self.pos += 2;
            } else {
                self.pos += 1;
            }
        }
        Ok(())
    }

    fn read_idchars(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.src.len() && is_idchar(self.src[self.pos]) {
            self.pos += 1;
        }
        String::from_utf8_lossy(&self.src[start..self.pos]).into_owned()
    }

    fn lex_string(&mut self) -> Result<Token, DecodeError> {
        self.pos += 1; // skip opening '"'
        let (bytes, consumed) = parse_string(&self.src[self.pos..])?;
        self.pos += consumed;
        Ok(Token::Str(bytes))
    }

    fn lex_id(&mut self) -> Token {
        let start = self.pos;
        self.pos += 1; // skip '$'
        while self.pos < self.src.len() && is_idchar(self.src[self.pos]) {
            self.pos += 1;
        }
        Token::Id(String::from_utf8_lossy(&self.src[start..self.pos]).into_owned())
    }

    fn starts_number(&self) -> bool {
        match self.peek() {
            Some(b'0'..=b'9') => true,
            Some(b'+' | b'-') => matches!(
                self.peek2(),
                Some(b'0'..=b'9') | Some(b'i') | Some(b'n')
            ),
            _ => false,
        }
    }

    fn lex_number_or_kw(&mut self) -> Result<Token, DecodeError> {
        // Collect idchars — longest match
        let tok_str = self.read_idchars();
        if tok_str.is_empty() {
            return Err(DecodeError::Other("unexpected empty token".into()));
        }
        let first = tok_str.as_bytes()[0];
        // If starts with digit or sign, try numeric
        if first.is_ascii_digit() || first == b'+' || first == b'-' {
            return classify_number(&tok_str);
        }
        // lowercase letter → keyword
        if first.is_ascii_lowercase() {
            if tok_str == "inf" || tok_str == "nan" || tok_str.starts_with("nan:0x") {
                return classify_number(&tok_str);
            }
            return Ok(Token::Keyword(tok_str));
        }
        Ok(Token::Reserved(tok_str))
    }

    fn next_token(&mut self) -> Result<Option<Token>, DecodeError> {
        self.skip_whitespace_and_comments()?;
        if self.pos >= self.src.len() {
            return Ok(None);
        }
        let b = self.peek().unwrap();
        let tok = match b {
            b'(' => { self.advance(); Token::LParen }
            b')' => { self.advance(); Token::RParen }
            b'"' => self.lex_string()?,
            b'$' => self.lex_id(),
            _ if self.starts_number() || b.is_ascii_lowercase() || is_idchar(b) => {
                self.lex_number_or_kw()?
            }
            _ => {
                self.advance();
                Token::Reserved(String::from(b as char))
            }
        };
        Ok(Some(tok))
    }
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, DecodeError> {
    let mut lexer = Lexer::new(input);
    let mut tokens = Vec::new();
    while let Some(tok) = lexer.next_token()? {
        tokens.push(tok);
    }
    Ok(tokens)
}
