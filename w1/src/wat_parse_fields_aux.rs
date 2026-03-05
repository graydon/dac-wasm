/// Auxiliary helpers for WAT field parsing — primitive parsers, expect helpers,
/// init expressions, and inline export parsing.

use crate::decode_init_expr::InitExpr;
use crate::error::DecodeError;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};

pub(crate) fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}
pub(crate) fn parse_u32(tokens: &[Token], pos: &mut usize) -> Result<u32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as u32) }
        _ => Err(err("expected u32")),
    }
}

pub(crate) fn parse_i32(tokens: &[Token], pos: &mut usize) -> Result<i32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as i32) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as i32) }
        _ => Err(err("expected i32")),
    }
}

pub(crate) fn parse_i64(tokens: &[Token], pos: &mut usize) -> Result<i64, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as i64) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as i64) }
        _ => Err(err("expected i64")),
    }
}

pub(crate) fn parse_f32(tokens: &[Token], pos: &mut usize) -> Result<f32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Float(v)) => { *pos += 1; Ok(*v as f32) }
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as f32) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as f32) }
        _ => Err(err("expected f32")),
    }
}

pub(crate) fn parse_f64(tokens: &[Token], pos: &mut usize) -> Result<f64, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Float(v)) => { *pos += 1; Ok(*v) }
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as f64) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as f64) }
        _ => Err(err("expected f64")),
    }
}

/// Skip tokens until matching RParen at the same nesting depth.
pub fn skip_to_rparen(tokens: &[Token], pos: &mut usize) {
    let mut depth = 0i32;
    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::LParen => { depth += 1; *pos += 1; }
            Token::RParen if depth <= 0 => return,
            Token::RParen => { depth -= 1; *pos += 1; }
            _ => { *pos += 1; }
        }
    }
}

/// Parse an init expression from tokens: e.g. `i32.const 42` or `global.get 0`.
pub fn parse_init_expr(tokens: &[Token], pos: &mut usize) -> Result<InitExpr, DecodeError> {
    // Handle folded form: (i32.const 0)
    let mut closes = 0u32;
    if matches!(tokens.get(*pos), Some(Token::LParen)) {
        *pos += 1; closes += 1;
        // Also handle (offset (i32.const 0))
        if matches!(tokens.get(*pos), Some(Token::Keyword(k)) if k == "offset") {
            *pos += 1;
            if matches!(tokens.get(*pos), Some(Token::LParen)) { *pos += 1; closes += 1; }
        }
    }
    let result = match tokens.get(*pos) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "i32.const" => {
                *pos += 1;
                let v = parse_i32(tokens, pos)?;
                Ok(InitExpr::I32Const(v))
            }
            "i64.const" => {
                *pos += 1;
                let v = parse_i64(tokens, pos)?;
                Ok(InitExpr::I64Const(v))
            }
            "f32.const" => {
                *pos += 1;
                let v = parse_f32(tokens, pos)?;
                Ok(InitExpr::F32Const(v))
            }
            "f64.const" => {
                *pos += 1;
                let v = parse_f64(tokens, pos)?;
                Ok(InitExpr::F64Const(v))
            }
            "global.get" => {
                *pos += 1;
                let idx = parse_u32(tokens, pos)?;
                Ok(InitExpr::GlobalGet(idx))
            }
            _ => Err(err(&format!("unexpected init expr keyword: {k}"))),
        },
        _ => Err(err("expected init expression")),
    };
    let expr = result?;
    for _ in 0..closes {
        match tokens.get(*pos) {
            Some(Token::RParen) => { *pos += 1; }
            _ => return Err(err("expected ')' after init expr")),
        }
    }
    Ok(expr)
}

/// Parse inline `(export "name")` abbreviations. Returns the export names found.
pub fn parse_inline_exports(tokens: &[Token], pos: &mut usize) -> Result<Vec<String>, DecodeError> {
    let mut names = Vec::new();
    while matches!(
        (tokens.get(*pos), tokens.get(*pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "export"
    ) {
        *pos += 2; // consume LParen + "export"
        let name = expect_string(tokens, pos)?;
        expect_rparen(tokens, pos)?;
        names.push(name);
    }
    Ok(names)
}

/// Parse (type N) inline, returning type index. Returns 0 if absent.
pub(crate) fn parse_typeuse_index(tokens: &[Token], pos: &mut usize) -> Result<u32, DecodeError> {
    if matches!((tokens.get(*pos), tokens.get(*pos + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type") {
        *pos += 2;
        let idx = parse_u32(tokens, pos)?;
        expect_rparen(tokens, pos)?;
        Ok(idx)
    } else {
        Ok(0)
    }
}

pub(crate) fn resolve_u32_or_name(
    tokens: &[Token], pos: &mut usize, names: &NameContext, ns: Namespace,
) -> Result<u32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as u32) }
        Some(Token::Id(id)) => {
            let idx = names.resolve(ns, id)
                .ok_or_else(|| err(&format!("unresolved name: {id}")))?;
            *pos += 1;
            Ok(idx)
        }
        _ => Err(err("expected u32 or $name")),
    }
}

// --- expect helpers ---

pub(crate) fn expect_lparen(tokens: &[Token], pos: &mut usize) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::LParen) => { *pos += 1; Ok(()) }
        _ => Err(err("expected '('")),
    }
}

pub(crate) fn expect_rparen(tokens: &[Token], pos: &mut usize) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::RParen) => { *pos += 1; Ok(()) }
        _ => Err(err("expected ')'")),
    }
}

pub(crate) fn expect_kw(tokens: &[Token], pos: &mut usize, kw: &str) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Keyword(k)) if k == kw => { *pos += 1; Ok(()) }
        _ => Err(err(&format!("expected keyword '{kw}'"))),
    }
}

pub(crate) fn expect_string(tokens: &[Token], pos: &mut usize) -> Result<String, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Str(bytes)) => {
            *pos += 1;
            String::from_utf8(bytes.clone()).map_err(|_| DecodeError::InvalidUtf8)
        }
        _ => Err(err("expected string")),
    }
}

pub(crate) fn expect_bytes(tokens: &[Token], pos: &mut usize) -> Result<Vec<u8>, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Str(bytes)) => { *pos += 1; Ok(bytes.clone()) }
        _ => Err(err("expected byte string")),
    }
}
