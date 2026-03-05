/// Auxiliary WAT module-parsing helpers for func / table / memory / global fields.

use crate::decode_code::FunctionBody;
use crate::decode_export::ExportEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::{ExternalKind, FuncType};
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;
use crate::wat_parse_types::*;

/// Try to parse an inline import abbreviation: `(import "mod" "name")`.
pub(crate) fn try_parse_inline_import(tokens: &[Token], pos: &mut usize) -> Option<(String, String)> {
    if matches!(
        (tokens.get(*pos), tokens.get(*pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "import"
    ) {
        let saved = *pos;
        *pos += 2; // consume LParen + "import"
        if let (Some(Token::Str(mod_bytes)), Some(Token::Str(field_bytes))) =
            (tokens.get(*pos), tokens.get(*pos + 1))
        {
            if let (Ok(module), Ok(field)) = (
                String::from_utf8(mod_bytes.clone()),
                String::from_utf8(field_bytes.clone()),
            ) {
                *pos += 2;
                if matches!(tokens.get(*pos), Some(Token::RParen)) {
                    *pos += 1;
                    return Some((module, field));
                }
            }
        }
        *pos = saved;
        None
    } else {
        None
    }
}

pub(crate) fn count_func_imports(im: &[ImportEntry]) -> u32 { im.iter().filter(|i| matches!(i.kind, ImportKind::Function(_))).count() as u32 }
pub(crate) fn count_table_imports(im: &[ImportEntry]) -> u32 { im.iter().filter(|i| matches!(i.kind, ImportKind::Table(_))).count() as u32 }
pub(crate) fn count_memory_imports(im: &[ImportEntry]) -> u32 { im.iter().filter(|i| matches!(i.kind, ImportKind::Memory(_))).count() as u32 }
pub(crate) fn count_global_imports(im: &[ImportEntry]) -> u32 { im.iter().filter(|i| matches!(i.kind, ImportKind::Global(_))).count() as u32 }

pub(crate) fn resolve_or_add_type(types: &mut Vec<FuncType>, ft: FuncType) -> u32 {
    for (i, existing) in types.iter().enumerate() {
        if *existing == ft { return i as u32; }
    }
    let idx = types.len() as u32;
    types.push(ft);
    idx
}

pub(crate) fn dispatch_func(
    tokens: &[Token], pos: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
        let id = id.clone(); *pos += 1; Some(id)
    } else { None };
    let inline_exports = parse_inline_exports(tokens, pos)?;
    if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
        let func_idx = count_func_imports(&module.imports);
        if let Some(ref id) = name_id { names.bind(Namespace::Func, id, func_idx); }
        let mut type_idx: Option<u32> = None;
        if matches!((tokens.get(*pos), tokens.get(*pos + 1)),
                    (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type") {
            *pos += 2;
            type_idx = Some(crate::wat_parse_fields_aux::resolve_u32_or_name(tokens, pos, names, Namespace::Type)?);
            crate::wat_parse_fields_aux::expect_rparen(tokens, pos)?;
        }
        let (ft, n) = parse_functype(&tokens[*pos..])?;
        *pos += n;
        let tidx = match type_idx {
            Some(i) => i,
            None => resolve_or_add_type(&mut module.types, ft),
        };
        module.imports.push(ImportEntry {
            module: imp_module, field: imp_field, kind: ImportKind::Function(tidx),
        });
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Function, index: func_idx });
        }
    } else {
        let func_idx = count_func_imports(&module.imports) + module.functions.len() as u32;
        if let Some(ref id) = name_id { names.bind(Namespace::Func, id, func_idx); }
        names.clear_locals();
        let (type_idx, inline_ft, locals, instructions) = parse_func_field(tokens, pos, names)?;
        let tidx = match type_idx {
            Some(i) => i,
            None => resolve_or_add_type(&mut module.types, inline_ft),
        };
        module.functions.push(tidx);
        module.code.push(FunctionBody { locals, code: vec![], parsed_instructions: Some(instructions) });
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Function, index: func_idx });
        }
    }
    Ok(())
}

pub(crate) fn dispatch_table(
    tokens: &[Token], pos: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
        let id = id.clone(); *pos += 1; Some(id)
    } else { None };
    let inline_exports = parse_inline_exports(tokens, pos)?;
    if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
        let idx = count_table_imports(&module.imports);
        if let Some(ref id) = name_id { names.bind(Namespace::Table, id, idx); }
        let (tt, n) = parse_tabletype(&tokens[*pos..])?;
        *pos += n;
        module.imports.push(ImportEntry {
            module: imp_module, field: imp_field, kind: ImportKind::Table(tt),
        });
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Table, index: idx });
        }
    } else {
        let idx = count_table_imports(&module.imports) + module.tables.len() as u32;
        if let Some(ref id) = name_id { names.bind(Namespace::Table, id, idx); }
        let (tt, n) = parse_tabletype(&tokens[*pos..])?;
        *pos += n;
        module.tables.push(tt);
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Table, index: idx });
        }
    }
    Ok(())
}

pub(crate) fn dispatch_memory(
    tokens: &[Token], pos: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
        let id = id.clone(); *pos += 1; Some(id)
    } else { None };
    let inline_exports = parse_inline_exports(tokens, pos)?;
    if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
        let idx = count_memory_imports(&module.imports);
        if let Some(ref id) = name_id { names.bind(Namespace::Memory, id, idx); }
        let (mt, n) = parse_memtype(&tokens[*pos..])?;
        *pos += n;
        module.imports.push(ImportEntry {
            module: imp_module, field: imp_field, kind: ImportKind::Memory(mt),
        });
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Memory, index: idx });
        }
    } else {
        let idx = count_memory_imports(&module.imports) + module.memories.len() as u32;
        if let Some(ref id) = name_id { names.bind(Namespace::Memory, id, idx); }
        let (mt, n) = parse_memtype(&tokens[*pos..])?;
        *pos += n;
        module.memories.push(mt);
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Memory, index: idx });
        }
    }
    Ok(())
}

pub(crate) fn dispatch_global(
    tokens: &[Token], pos: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
        let id = id.clone(); *pos += 1; Some(id)
    } else { None };
    let inline_exports = parse_inline_exports(tokens, pos)?;
    if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
        let idx = count_global_imports(&module.imports);
        if let Some(ref id) = name_id { names.bind(Namespace::Global, id, idx); }
        let (gt, n) = parse_globaltype(&tokens[*pos..])?;
        *pos += n;
        module.imports.push(ImportEntry {
            module: imp_module, field: imp_field, kind: ImportKind::Global(gt),
        });
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Global, index: idx });
        }
    } else {
        let idx = count_global_imports(&module.imports) + module.globals.len() as u32;
        if let Some(ref id) = name_id { names.bind(Namespace::Global, id, idx); }
        let entry = parse_global_field(tokens, pos)?;
        module.globals.push(entry);
        for name in inline_exports {
            module.exports.push(ExportEntry { name, kind: ExternalKind::Global, index: idx });
        }
    }
    Ok(())
}
