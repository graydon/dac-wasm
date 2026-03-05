use crate::error::DecodeError;
use crate::types::{ElemType, FuncType, GlobalType, Limits, MemoryType, TableType, ValueType};
use crate::wat_lexer::Token;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

fn peek(tokens: &[Token]) -> Option<&Token> {
    tokens.first()
}

/// Parse a value type from a keyword token (i32/i64/f32/f64).
pub fn parse_valtype(tokens: &[Token]) -> Result<(ValueType, usize), DecodeError> {
    match peek(tokens) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "i32" => Ok((ValueType::I32, 1)),
            "i64" => Ok((ValueType::I64, 1)),
            "f32" => Ok((ValueType::F32, 1)),
            "f64" => Ok((ValueType::F64, 1)),
            _ => Err(err(&format!("unknown value type: {k}"))),
        },
        _ => Err(err("expected value type keyword")),
    }
}

/// Parse a function type starting AFTER the opening '(' and 'func' keyword.
pub fn parse_functype(tokens: &[Token]) -> Result<(FuncType, usize), DecodeError> {
    let mut params = Vec::new();
    let mut results = Vec::new();
    let mut pos = 0;

    // Parse (param ...) groups
    while let Some(Token::LParen) = tokens.get(pos) {
        if tokens.get(pos + 1) != Some(&Token::Keyword("param".into())) {
            break;
        }
        pos += 2; // skip LParen + "param"

        // skip optional $id
        if matches!(tokens.get(pos), Some(Token::Id(_))) {
            pos += 1;
        }

        // consume valtypes until RParen
        loop {
            match tokens.get(pos) {
                Some(Token::RParen) => { pos += 1; break; }
                Some(Token::Keyword(_)) => {
                    let (vt, n) = parse_valtype(&tokens[pos..])?;
                    params.push(vt);
                    pos += n;
                }
                _ => return Err(err("expected value type or ')' in param")),
            }
        }
    }

    // Parse (result ...) groups
    while let Some(Token::LParen) = tokens.get(pos) {
        if tokens.get(pos + 1) != Some(&Token::Keyword("result".into())) {
            break;
        }
        pos += 2; // skip LParen + "result"

        loop {
            match tokens.get(pos) {
                Some(Token::RParen) => { pos += 1; break; }
                Some(Token::Keyword(_)) => {
                    let (vt, n) = parse_valtype(&tokens[pos..])?;
                    results.push(vt);
                    pos += n;
                }
                _ => return Err(err("expected value type or ')' in result")),
            }
        }
    }

    Ok((FuncType { params, results }, pos))
}

/// Parse limits: one required u32 and one optional u32.
pub fn parse_limits(tokens: &[Token]) -> Result<(Limits, usize), DecodeError> {
    let min = match tokens.get(0) {
        Some(Token::UnsignedInt(v)) => *v as u32,
        _ => return Err(err("expected unsigned integer for limits min")),
    };
    match tokens.get(1) {
        Some(Token::UnsignedInt(v)) => Ok((Limits { min, max: Some(*v as u32) }, 2)),
        _ => Ok((Limits { min, max: None }, 1)),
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
    match tokens.get(n) {
        Some(Token::Keyword(k)) if k == "funcref" => Ok((
            TableType { element_type: ElemType::FuncRef, limits },
            n + 1,
        )),
        _ => Err(err("expected 'funcref' after table limits")),
    }
}

/// Parse a global type: either `valtype` (immutable) or `(mut valtype)` (mutable).
pub fn parse_globaltype(tokens: &[Token]) -> Result<(GlobalType, usize), DecodeError> {
    if matches!(tokens.get(0), Some(Token::LParen)) {
        // (mut valtype)
        match tokens.get(1) {
            Some(Token::Keyword(k)) if k == "mut" => {}
            _ => return Err(err("expected 'mut' in mutable global type")),
        }
        let (vt, n) = parse_valtype(&tokens[2..])?;
        match tokens.get(2 + n) {
            Some(Token::RParen) => Ok((
                GlobalType { value_type: vt, mutable_: true },
                3 + n,
            )),
            _ => Err(err("expected ')' closing mutable global type")),
        }
    } else {
        let (vt, n) = parse_valtype(tokens)?;
        Ok((GlobalType { value_type: vt, mutable_: false }, n))
    }
}
