use crate::error::DecodeError;
use crate::types::{ElemType, FuncType, GlobalType, Limits, MemoryType, TableType, ValueType};
use crate::wat_lexer::Token;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

fn peek(tokens: &[Token]) -> Option<&Token> {
    tokens.first()
}

fn expect_kw<'a>(tokens: &'a [Token], kw: &str) -> Result<&'a Token, DecodeError> {
    match tokens.first() {
        Some(Token::Keyword(k)) if k == kw => Ok(&tokens[0]),
        _ => Err(err(&format!("expected keyword '{kw}'"))),
    }
}

/// Parse a value type from a keyword token (i32/i64/f32/f64).
pub fn parse_valtype(tokens: &[Token]) -> Result<(ValueType, usize), DecodeError> {
    match peek(tokens) {
        Some(Token::Keyword(k)) => {
            let vt = match k.as_str() {
                "i32" => ValueType::I32,
                "i64" => ValueType::I64,
                "f32" => ValueType::F32,
                "f64" => ValueType::F64,
                other => return Err(err(&format!("unknown valtype '{other}'"))),
            };
            Ok((vt, 1))
        }
        _ => Err(err("expected value type keyword")),
    }
}

/// Parse a function type from tokens that follow the `func` keyword inside `(func ...)`.
pub fn parse_functype(tokens: &[Token]) -> Result<(FuncType, usize), DecodeError> {
    let mut pos = 0;
    let mut params = Vec::new();
    let mut results = Vec::new();

    // Helper closure-like approach: detect whether the next group is (param ...) or (result ...).
    loop {
        if !matches!(tokens.get(pos), Some(Token::LParen)) {
            break;
        }
        match tokens.get(pos + 1) {
            Some(Token::Keyword(k)) if k == "param" => {
                pos += 2; // skip LParen + "param"
                // optional Id (parameter name — ignored)
                if matches!(tokens.get(pos), Some(Token::Id(_))) {
                    pos += 1;
                }
                // one or more valtypes until RParen
                while !matches!(tokens.get(pos), Some(Token::RParen) | None) {
                    let (vt, n) = parse_valtype(&tokens[pos..])?;
                    params.push(vt);
                    pos += n;
                }
                if !matches!(tokens.get(pos), Some(Token::RParen)) {
                    return Err(err("expected ')' after param"));
                }
                pos += 1; // consume RParen
            }
            Some(Token::Keyword(k)) if k == "result" => break, // handle results below
            _ => break,
        }
    }

    loop {
        if !matches!(tokens.get(pos), Some(Token::LParen)) {
            break;
        }
        match tokens.get(pos + 1) {
            Some(Token::Keyword(k)) if k == "result" => {
                pos += 2; // skip LParen + "result"
                while !matches!(tokens.get(pos), Some(Token::RParen) | None) {
                    let (vt, n) = parse_valtype(&tokens[pos..])?;
                    results.push(vt);
                    pos += n;
                }
                if !matches!(tokens.get(pos), Some(Token::RParen)) {
                    return Err(err("expected ')' after result"));
                }
                pos += 1;
            }
            _ => break,
        }
    }

    Ok((FuncType { params, results }, pos))
}

/// Parse limits: one required u32 and one optional u32.
pub fn parse_limits(tokens: &[Token]) -> Result<(Limits, usize), DecodeError> {
    let min = match tokens.first() {
        Some(Token::UnsignedInt(v)) => *v as u32,
        _ => return Err(err("expected unsigned integer for limits min")),
    };
    // Try a second integer for max.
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
    expect_kw(&tokens[n..], "funcref")?;
    Ok((
        TableType {
            element_type: ElemType::FuncRef,
            limits,
        },
        n + 1,
    ))
}

/// Parse a global type: either `valtype` (immutable) or `(mut valtype)` (mutable).
pub fn parse_globaltype(tokens: &[Token]) -> Result<(GlobalType, usize), DecodeError> {
    if matches!(tokens.first(), Some(Token::LParen)) {
        // mutable form: (mut valtype)
        expect_kw(&tokens[1..], "mut")?;
        let (vt, n) = parse_valtype(&tokens[2..])?;
        if !matches!(tokens.get(2 + n), Some(Token::RParen)) {
            return Err(err("expected ')' after mut valtype"));
        }
        Ok((
            GlobalType { value_type: vt, mutable_: true },
            3 + n, // LParen + "mut" + valtype + RParen
        ))
    } else {
        let (vt, n) = parse_valtype(tokens)?;
        Ok((GlobalType { value_type: vt, mutable_: false }, n))
    }
}
