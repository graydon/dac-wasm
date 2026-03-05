//! WAT type parser — parses WebAssembly types from a token stream.

use crate::error::DecodeError;
use crate::types::{ElemType, FuncType, GlobalType, Limits, MemoryType, TableType, ValueType};
use crate::wat_lexer::Token;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

fn peek(tokens: &[Token]) -> Option<&Token> {
    tokens.first()
}

fn keyword_at(tokens: &[Token], i: usize) -> Option<&str> {
    match tokens.get(i) {
        Some(Token::Keyword(k)) => Some(k.as_str()),
        _ => None,
    }
}

/// Parse a value type from a keyword token (i32/i64/f32/f64).
pub fn parse_valtype(tokens: &[Token]) -> Result<(ValueType, usize), DecodeError> {
    match keyword_at(tokens, 0) {
        Some("i32") => Ok((ValueType::I32, 1)),
        Some("i64") => Ok((ValueType::I64, 1)),
        Some("f32") => Ok((ValueType::F32, 1)),
        Some("f64") => Ok((ValueType::F64, 1)),
        _ => Err(err("expected value type keyword")),
    }
}

/// Parse a function type body (tokens after the opening `(func`).
pub fn parse_functype(tokens: &[Token]) -> Result<(FuncType, usize), DecodeError> {
    let mut pos = 0;
    let mut params = Vec::new();
    let mut results = Vec::new();

    // Consume (param ...) groups
    while matches!(peek(&tokens[pos..]), Some(Token::LParen))
        && keyword_at(tokens, pos + 1) == Some("param")
    {
        pos += 2; // skip LParen + "param"
        // optional $id — skip it
        if matches!(peek(&tokens[pos..]), Some(Token::Id(_))) {
            pos += 1;
        }
        // collect value types until RParen
        while !matches!(peek(&tokens[pos..]), Some(Token::RParen)) {
            let (vt, n) = parse_valtype(&tokens[pos..])?;
            params.push(vt);
            pos += n;
        }
        pos += 1; // consume RParen
    }

    // Consume (result ...) groups
    while matches!(peek(&tokens[pos..]), Some(Token::LParen))
        && keyword_at(tokens, pos + 1) == Some("result")
    {
        pos += 2; // skip LParen + "result"
        while !matches!(peek(&tokens[pos..]), Some(Token::RParen)) {
            let (vt, n) = parse_valtype(&tokens[pos..])?;
            results.push(vt);
            pos += n;
        }
        pos += 1; // consume RParen
    }

    Ok((FuncType { params, results }, pos))
}

/// Parse limits: one or two unsigned integers.
pub fn parse_limits(tokens: &[Token]) -> Result<(Limits, usize), DecodeError> {
    let min = match tokens.first() {
        Some(Token::UnsignedInt(v)) => *v as u32,
        _ => return Err(err("expected unsigned integer for limits min")),
    };
    // Check for optional max
    if let Some(Token::UnsignedInt(v)) = tokens.get(1) {
        Ok((Limits { min, max: Some(*v as u32) }, 2))
    } else {
        Ok((Limits { min, max: None }, 1))
    }
}

/// Parse a memory type (just limits).
pub fn parse_memtype(tokens: &[Token]) -> Result<(MemoryType, usize), DecodeError> {
    let (limits, n) = parse_limits(tokens)?;
    Ok((MemoryType { limits }, n))
}

/// Parse a table type: limits followed by `funcref`.
pub fn parse_tabletype(tokens: &[Token]) -> Result<(TableType, usize), DecodeError> {
    let (limits, n) = parse_limits(tokens)?;
    match keyword_at(tokens, n) {
        Some("funcref") | Some("anyfunc") => Ok((
            TableType { element_type: ElemType::FuncRef, limits },
            n + 1,
        )),
        _ => Err(err("expected 'funcref' after table limits")),
    }
}

/// Parse a global type: valtype (immutable) or `(mut valtype)` (mutable).
pub fn parse_globaltype(tokens: &[Token]) -> Result<(GlobalType, usize), DecodeError> {
    if matches!(peek(tokens), Some(Token::LParen))
        && keyword_at(tokens, 1) == Some("mut")
    {
        let (vt, n) = parse_valtype(&tokens[2..])?;
        match tokens.get(2 + n) {
            Some(Token::RParen) => Ok((
                GlobalType { value_type: vt, mutable_: true },
                3 + n,
            )),
            _ => Err(err("expected ')' after mut valtype")),
        }
    } else {
        let (vt, n) = parse_valtype(tokens)?;
        Ok((GlobalType { value_type: vt, mutable_: false }, n))
    }
}
