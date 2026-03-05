/// Auxiliary helpers for WAT module parsing: field handlers for table, memory, global.

use crate::decode_export::ExportEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::ExternalKind;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;
use crate::wat_parse_types::*;

pub(crate) fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

/// Count how many imports of a given external kind exist.
pub(crate) fn count_imports(imports: &[ImportEntry], kind: ExternalKind) -> u32 {
    imports.iter().filter(|i| match (&i.kind, kind) {
        (ImportKind::Function(_), ExternalKind::Function) => true,
        (ImportKind::Table(_), ExternalKind::Table) => true,
        (ImportKind::Memory(_), ExternalKind::Memory) => true,
        (ImportKind::Global(_), ExternalKind::Global) => true,
        _ => false,
    }).count() as u32
}

/// Handle a `(table ...)` field, including inline imports/exports.
pub(crate) fn handle_table_field(
    tok: &[Token], p: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let saved = *p;
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    if let Some((mod_name, field_name)) = consume_inline_import(tok, p)? {
        let table_import_idx = count_imports(&module.imports, ExternalKind::Table);
        if let Some(Token::Id(name)) = tok.get(saved) {
            names.bind(Namespace::Tables, name.clone(), table_import_idx);
        }
        let (t, n) = parse_tabletype(&tok[*p..])?;
        *p += n;
        expect_rp(tok, p)?;
        module.imports.push(ImportEntry {
            module: mod_name,
            field: field_name,
            kind: ImportKind::Table(t),
        });
        for ename in inline_exports {
            module.exports.push(ExportEntry {
                name: ename,
                kind: ExternalKind::Table,
                index: table_import_idx,
            });
        }
    } else {
        *p = saved;
        let num_table_imports = count_imports(&module.imports, ExternalKind::Table);
        let idx = num_table_imports + module.tables.len() as u32;
        if let Some(Token::Id(name)) = tok.get(*p) {
            names.bind(Namespace::Tables, name.clone(), idx);
        }
        let (t, exports) = parse_table_field(tok, p)?;
        module.tables.push(t);
        for ename in exports {
            module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Table, index: idx });
        }
    }
    Ok(())
}

/// Handle a `(memory ...)` field, including inline imports/exports.
pub(crate) fn handle_memory_field(
    tok: &[Token], p: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let saved = *p;
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    if let Some((mod_name, field_name)) = consume_inline_import(tok, p)? {
        let mem_import_idx = count_imports(&module.imports, ExternalKind::Memory);
        if let Some(Token::Id(name)) = tok.get(saved) {
            names.bind(Namespace::Memories, name.clone(), mem_import_idx);
        }
        let (m, n) = parse_memtype(&tok[*p..])?;
        *p += n;
        expect_rp(tok, p)?;
        module.imports.push(ImportEntry {
            module: mod_name,
            field: field_name,
            kind: ImportKind::Memory(m),
        });
        for ename in inline_exports {
            module.exports.push(ExportEntry {
                name: ename,
                kind: ExternalKind::Memory,
                index: mem_import_idx,
            });
        }
    } else {
        *p = saved;
        let num_mem_imports = count_imports(&module.imports, ExternalKind::Memory);
        let idx = num_mem_imports + module.memories.len() as u32;
        if let Some(Token::Id(name)) = tok.get(*p) {
            names.bind(Namespace::Memories, name.clone(), idx);
        }
        let (m, exports) = parse_memory_field(tok, p)?;
        module.memories.push(m);
        for ename in exports {
            module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Memory, index: idx });
        }
    }
    Ok(())
}

/// Handle a `(global ...)` field, including inline imports/exports.
pub(crate) fn handle_global_field(
    tok: &[Token], p: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    let saved = *p;
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    if let Some((mod_name, field_name)) = consume_inline_import(tok, p)? {
        let global_import_idx = count_imports(&module.imports, ExternalKind::Global);
        if let Some(Token::Id(name)) = tok.get(saved) {
            names.bind(Namespace::Globals, name.clone(), global_import_idx);
        }
        let (gt, n) = parse_globaltype(&tok[*p..])?;
        *p += n;
        expect_rp(tok, p)?;
        module.imports.push(ImportEntry {
            module: mod_name,
            field: field_name,
            kind: ImportKind::Global(gt),
        });
        for ename in inline_exports {
            module.exports.push(ExportEntry {
                name: ename,
                kind: ExternalKind::Global,
                index: global_import_idx,
            });
        }
    } else {
        *p = saved;
        let num_global_imports = count_imports(&module.imports, ExternalKind::Global);
        let idx = num_global_imports + module.globals.len() as u32;
        if let Some(Token::Id(name)) = tok.get(*p) {
            names.bind(Namespace::Globals, name.clone(), idx);
        }
        let (g, exports) = parse_global_field(tok, p)?;
        module.globals.push(g);
        for ename in exports {
            module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Global, index: idx });
        }
    }
    Ok(())
}
