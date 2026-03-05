//! Auxiliary WAT field parsers: init-expr, export, start, elem, data.

use crate::decode_data::DataSegment;
use crate::decode_element::ElementSegment;
use crate::decode_export::ExportEntry;
use crate::decode_init_expr::InitExpr;
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::ExternalKind;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::{expect_rparen, read_u32};

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

fn read_string(tokens: &[Token], pos: usize) -> Result<(String, usize), DecodeError> {
    match tokens.get(pos) {
        Some(Token::Str(b)) => {
            Ok((String::from_utf8(b.clone()).map_err(|_| err("bad utf8"))?, pos + 1))
        }
        _ => Err(err("expected string")),
    }
}

fn is_lparen_kw(tokens: &[Token], pos: usize, kw: &str) -> bool {
    matches!(
        (tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == kw
    )
}

pub fn resolve_or_read_u32(
    tokens: &[Token],
    pos: usize,
    ns: Namespace,
    names: &NameContext,
) -> Result<(u32, usize), DecodeError> {
    match tokens.get(pos) {
        Some(Token::Id(name)) => match names.resolve(ns, name) {
            Some(idx) => Ok((idx, pos + 1)),
            None => Err(err(&format!("unresolved name: {}", name))),
        },
        _ => read_u32(tokens, pos),
    }
}

fn read_init_value(tokens: &[Token], pos: usize) -> Result<(InitExpr, usize), DecodeError> {
    let kw = match tokens.get(pos) {
        Some(Token::Keyword(k)) => k.as_str(),
        _ => return Err(err("expected init expression keyword")),
    };
    let p = pos + 1;
    match (kw, tokens.get(p)) {
        ("i32.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::I32Const(*v as i32), p + 1)),
        ("i32.const", Some(Token::SignedInt(v))) => Ok((InitExpr::I32Const(*v as i32), p + 1)),
        ("i64.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::I64Const(*v as i64), p + 1)),
        ("i64.const", Some(Token::SignedInt(v))) => Ok((InitExpr::I64Const(*v as i64), p + 1)),
        ("f32.const", Some(Token::Float(v))) => Ok((InitExpr::F32Const(*v as f32), p + 1)),
        ("f32.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::F32Const(*v as f32), p + 1)),
        ("f64.const", Some(Token::Float(v))) => Ok((InitExpr::F64Const(*v), p + 1)),
        ("f64.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::F64Const(*v as f64), p + 1)),
        ("global.get", _) => {
            let (idx, n) = read_u32(tokens, p)?;
            Ok((InitExpr::GlobalGet(idx), n))
        }
        _ => Err(err("invalid init expression")),
    }
}

pub fn parse_init_expr(tokens: &[Token]) -> Result<(InitExpr, usize), DecodeError> {
    let w = is_lparen_kw(tokens, 0, "offset");
    let folded = !w
        && matches!(tokens.first(), Some(Token::LParen))
        && matches!(tokens.get(1), Some(Token::Keyword(k))
            if k.ends_with(".const") || k == "global.get");
    let mut start = if w { 2 } else if folded { 1 } else { 0 };
    let mut inner_folded = false;
    if w && matches!(tokens.get(start), Some(Token::LParen)) {
        start += 1;
        inner_folded = true;
    }
    let (expr, mut p) = read_init_value(tokens, start)?;
    if inner_folded {
        p = expect_rparen(tokens, p)?;
    }
    if w || folded {
        p = expect_rparen(tokens, p)?;
    }
    Ok((expr, p))
}

pub fn parse_export_field(
    tokens: &[Token],
    m: &mut Module,
    names: &NameContext,
) -> Result<usize, DecodeError> {
    let (name, mut pos) = read_string(tokens, 0)?;
    if !matches!(tokens.get(pos), Some(Token::LParen)) {
        return Err(err("expected '('"));
    }
    pos += 1;
    let (kind, ns) = match tokens.get(pos) {
        Some(Token::Keyword(k)) => {
            pos += 1;
            match k.as_str() {
                "func" => (ExternalKind::Function, Namespace::Func),
                "table" => (ExternalKind::Table, Namespace::Table),
                "memory" => (ExternalKind::Memory, Namespace::Memory),
                "global" => (ExternalKind::Global, Namespace::Global),
                _ => return Err(err("unknown export kind")),
            }
        }
        _ => return Err(err("expected export kind")),
    };
    let (index, p) = resolve_or_read_u32(tokens, pos, ns, names)?;
    pos = expect_rparen(tokens, p)?;
    m.exports.push(ExportEntry { name, kind, index });
    Ok(pos)
}

pub fn parse_start_field(
    tokens: &[Token],
    m: &mut Module,
    names: &NameContext,
) -> Result<usize, DecodeError> {
    let (idx, pos) = resolve_or_read_u32(tokens, 0, Namespace::Func, names)?;
    m.start = Some(idx);
    Ok(pos)
}

pub fn parse_elem_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let (table_index, mut pos) = read_u32(tokens, 0)?;
    let (offset, n) = parse_init_expr(&tokens[pos..])?;
    pos += n;
    let mut func_indices = Vec::new();
    while matches!(tokens.get(pos), Some(Token::UnsignedInt(_))) {
        let (idx, p) = read_u32(tokens, pos)?;
        func_indices.push(idx);
        pos = p;
    }
    m.elements.push(ElementSegment { table_index, offset, func_indices });
    Ok(pos)
}

pub fn parse_data_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let (memory_index, mut pos) = read_u32(tokens, 0)?;
    let (offset, n) = parse_init_expr(&tokens[pos..])?;
    pos += n;
    let mut data = Vec::new();
    while let Some(Token::Str(b)) = tokens.get(pos) {
        data.extend_from_slice(b);
        pos += 1;
    }
    m.data.push(DataSegment { memory_index, offset, data });
    Ok(pos)
}
