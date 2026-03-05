use crate::decode_data::DataSegment;
use crate::decode_element::ElementSegment;
use crate::decode_export::ExportEntry;
use crate::decode_global::GlobalEntry;
use crate::error::DecodeError;
use crate::types::*;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

// Re-export functions moved to the auxiliary module.
pub use crate::wat_parse_fields_aux::{
    advance_past_rp, parse_init_expr, parse_import_field, parse_func_field,
};

/// Try to consume an inline `(import "mod" "name")` abbreviation.
/// Returns Some((module_name, field_name)) if found and consumed, None otherwise.
pub fn consume_inline_import(tok: &[Token], p: &mut usize) -> Result<Option<(String, String)>, DecodeError> {
    if matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "import")
    {
        *p += 2; // consume LParen + "import"
        let module = read_str(tok, p)?;
        let field = read_str(tok, p)?;
        expect_rp(tok, p)?; // consume closing RParen of (import ...)
        Ok(Some((module, field)))
    } else {
        Ok(None)
    }
}

pub fn read_u32(tok: &[Token], p: &mut usize) -> Result<u32, DecodeError> {
    match tok.get(*p) {
        Some(Token::UnsignedInt(v)) => { *p += 1; Ok(*v as u32) }
        _ => Err(err("expected u32")),
    }
}

fn resolve_or_read_u32(tok: &[Token], p: &mut usize, ns: Namespace, names: &NameContext) -> Result<u32, DecodeError> {
    match tok.get(*p) {
        Some(Token::Id(name)) => {
            match names.resolve(ns, name) {
                Some(idx) => { *p += 1; Ok(idx) }
                None => Err(err(&format!("unresolved name: {}", name)))
            }
        }
        _ => read_u32(tok, p)
    }
}

pub fn read_str(tok: &[Token], p: &mut usize) -> Result<String, DecodeError> {
    match tok.get(*p) {
        Some(Token::Str(b)) => {
            *p += 1;
            String::from_utf8(b.clone()).map_err(|_| err("bad utf8"))
        }
        _ => Err(err("expected string")),
    }
}

pub fn expect_rp(tok: &[Token], p: &mut usize) -> Result<(), DecodeError> {
    match tok.get(*p) {
        Some(Token::RParen) => { *p += 1; Ok(()) }
        _ => Err(err("expected ')'")),
    }
}

pub fn skip_id(tok: &[Token], p: &mut usize) {
    if matches!(tok.get(*p), Some(Token::Id(_))) { *p += 1; }
}

/// Collect inline `(export "name")` abbreviations, returning the export names.
pub fn collect_inline_exports(tok: &[Token], p: &mut usize) -> Result<Vec<String>, DecodeError> {
    let mut out = Vec::new();
    while matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "export")
    {
        *p += 2;
        out.push(read_str(tok, p)?);
        expect_rp(tok, p)?;
    }
    Ok(out)
}

/// `(type (func (param ...) (result ...)))`  — pos is right after "type" keyword.
pub fn parse_type_field(tok: &[Token], p: &mut usize) -> Result<FuncType, DecodeError> {
    skip_id(tok, p);
    match (tok.get(*p), tok.get(*p + 1)) {
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "func" => *p += 2,
        _ => return Err(err("expected (func) in type")),
    }
    let (ft, n) = parse_functype(&tok[*p..])?;
    *p += n;
    expect_rp(tok, p)?; // close (func
    expect_rp(tok, p)?; // close (type
    Ok(ft)
}

pub fn parse_table_field(tok: &[Token], p: &mut usize) -> Result<(TableType, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (t, n) = parse_tabletype(&tok[*p..])?; *p += n;
    expect_rp(tok, p)?; Ok((t, inline_exports))
}

pub fn parse_memory_field(tok: &[Token], p: &mut usize) -> Result<(MemoryType, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (m, n) = parse_memtype(&tok[*p..])?; *p += n;
    expect_rp(tok, p)?; Ok((m, inline_exports))
}

pub fn parse_global_field(tok: &[Token], p: &mut usize) -> Result<(GlobalEntry, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (gt, n) = parse_globaltype(&tok[*p..])?; *p += n;
    let init = parse_init_expr(tok, p)?;
    expect_rp(tok, p)?;
    Ok((GlobalEntry { global_type: gt, init }, inline_exports))
}

pub fn parse_export_field(tok: &[Token], p: &mut usize, names: &NameContext) -> Result<ExportEntry, DecodeError> {
    let name = read_str(tok, p)?;
    match tok.get(*p) { Some(Token::LParen) => *p += 1, _ => return Err(err("expected '('")) }
    let (kind, ns) = match tok.get(*p) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "func" => { *p += 1; (ExternalKind::Function, Namespace::Funcs) }
            "table" => { *p += 1; (ExternalKind::Table, Namespace::Tables) }
            "memory" => { *p += 1; (ExternalKind::Memory, Namespace::Memories) }
            "global" => { *p += 1; (ExternalKind::Global, Namespace::Globals) }
            _ => return Err(err("bad export kind")),
        },
        _ => return Err(err("expected export kind")),
    };
    let index = resolve_or_read_u32(tok, p, ns, names)?;
    expect_rp(tok, p)?; // close descriptor
    expect_rp(tok, p)?; // close export
    Ok(ExportEntry { name, kind, index })
}

pub fn parse_start_field(tok: &[Token], p: &mut usize, names: &NameContext) -> Result<u32, DecodeError> {
    let idx = resolve_or_read_u32(tok, p, Namespace::Funcs, names)?; expect_rp(tok, p)?; Ok(idx)
}

pub fn parse_elem_field(tok: &[Token], p: &mut usize) -> Result<ElementSegment, DecodeError> {
    let table_index = read_u32(tok, p)?;
    let offset = parse_init_expr(tok, p)?;
    let mut func_indices = Vec::new();
    while matches!(tok.get(*p), Some(Token::UnsignedInt(_))) {
        func_indices.push(read_u32(tok, p)?);
    }
    expect_rp(tok, p)?;
    Ok(ElementSegment { table_index, offset, func_indices })
}

pub fn parse_data_field(tok: &[Token], p: &mut usize) -> Result<DataSegment, DecodeError> {
    let memory_index = read_u32(tok, p)?;
    let offset = parse_init_expr(tok, p)?;
    let data = match tok.get(*p) {
        Some(Token::Str(b)) => { *p += 1; b.clone() }
        _ => Vec::new(),
    };
    expect_rp(tok, p)?;
    Ok(DataSegment { memory_index, offset, data })
}
