//! Extended WAT field parsers — table, memory, and global fields.

use crate::decode_global::GlobalEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::expect_rparen;
use crate::wat_parse_fields_aux::parse_init_expr;
use crate::wat_parse_inline_export::{parse_inline_exports, push_inline_exports};
use crate::wat_parse_types::*;

use crate::wat_parse_fields::{
    count_global_imports, count_memory_imports, count_table_imports,
    is_lparen_kw, read_string, skip_id,
};

pub fn parse_table_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (tt, n) = parse_tabletype(&tokens[pos..])?;
        pos += n;

        let tbl_idx = count_table_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Table, name, tbl_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Table(tt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Table, tbl_idx);
        return Ok(pos);
    }

    let tbl_idx = count_table_imports(m) + m.tables.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Table, name, tbl_idx);
    }
    let (tt, n) = parse_tabletype(&tokens[pos..])?;
    m.tables.push(tt);
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Table, tbl_idx);
    Ok(pos + n)
}

pub fn parse_memory_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (mt, n) = parse_memtype(&tokens[pos..])?;
        pos += n;

        let mem_idx = count_memory_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Memory, name, mem_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Memory(mt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Memory, mem_idx);
        return Ok(pos);
    }

    let mem_idx = count_memory_imports(m) + m.memories.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Memory, name, mem_idx);
    }
    let (mt, n) = parse_memtype(&tokens[pos..])?;
    m.memories.push(mt);
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Memory, mem_idx);
    Ok(pos + n)
}

pub fn parse_global_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (gt, n) = parse_globaltype(&tokens[pos..])?;
        pos += n;

        let glb_idx = count_global_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Global, name, glb_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Global(gt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Global, glb_idx);
        return Ok(pos);
    }

    let glb_idx = count_global_imports(m) + m.globals.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Global, name, glb_idx);
    }
    let (gt, n) = parse_globaltype(&tokens[pos..])?;
    let (init, n2) = parse_init_expr(&tokens[pos + n..])?;
    m.globals.push(GlobalEntry { global_type: gt, init });
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Global, glb_idx);
    Ok(pos + n + n2)
}
