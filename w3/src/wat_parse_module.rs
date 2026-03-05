use crate::decode_export::ExportEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::ExternalKind;
use crate::wat_lexer::{tokenize, Token};
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

/// Count how many imports of a given external kind exist.
fn count_imports(imports: &[ImportEntry], kind: ExternalKind) -> u32 {
    imports.iter().filter(|i| match (&i.kind, kind) {
        (ImportKind::Function(_), ExternalKind::Function) => true,
        (ImportKind::Table(_), ExternalKind::Table) => true,
        (ImportKind::Memory(_), ExternalKind::Memory) => true,
        (ImportKind::Global(_), ExternalKind::Global) => true,
        _ => false,
    }).count() as u32
}

/// Parse a WAT text module string into a Module struct.
pub fn parse_wat(input: &str) -> Result<Module, DecodeError> {
    let tok = tokenize(input)?;
    let mut p = 0usize;

    // Expect (module ...)
    match (tok.get(p), tok.get(p + 1)) {
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "module" => p += 2,
        _ => return Err(err("expected (module ...)")),
    }
    // Optional module $id
    if matches!(tok.get(p), Some(Token::Id(_))) { p += 1; }

    let mut module = Module {
        types: Vec::new(),
        imports: Vec::new(),
        functions: Vec::new(),
        tables: Vec::new(),
        memories: Vec::new(),
        globals: Vec::new(),
        exports: Vec::new(),
        start: None,
        elements: Vec::new(),
        code: Vec::new(),
        data: Vec::new(),
    };

    let mut names = NameContext::new();

    // Dispatch each module field by its opening keyword.
    while matches!(tok.get(p), Some(Token::LParen)) {
        p += 1; // consume LParen
        let kw = match tok.get(p) {
            Some(Token::Keyword(k)) => { let s = k.clone(); p += 1; s }
            _ => return Err(err("expected field keyword")),
        };
        match kw.as_str() {
            "type" => {
                let idx = module.types.len() as u32;
                if let Some(Token::Id(name)) = tok.get(p) {
                    names.bind(Namespace::Types, name.clone(), idx);
                }
                module.types.push(parse_type_field(&tok, &mut p)?);
            }
            "import" => module.imports.push(parse_import_field(&tok, &mut p)?),
            "func" => {
                // Save position after "func" keyword to handle inline import
                let saved = p;
                skip_id(&tok, &mut p);
                let inline_exports = collect_inline_exports(&tok, &mut p)?;
                if let Some((mod_name, field_name)) = consume_inline_import(&tok, &mut p)? {
                    // Inline import: (func $name (export "e")* (import "mod" "name") typeuse)
                    let func_import_idx = count_imports(&module.imports, ExternalKind::Function);
                    // Bind the $name if present
                    if let Some(Token::Id(name)) = tok.get(saved) {
                        names.bind(Namespace::Funcs, name.clone(), func_import_idx);
                    }
                    // Parse typeuse to get the type index
                    let type_idx = if matches!((tok.get(p), tok.get(p + 1)),
                        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
                    {
                        p += 2;
                        let i = match tok.get(p) {
                            Some(Token::Id(name)) => {
                                let idx = names.resolve(Namespace::Types, name)
                                    .ok_or_else(|| err(&format!("unresolved type {}", name)))?;
                                p += 1; idx
                            }
                            _ => read_u32(&tok, &mut p)?,
                        };
                        expect_rp(&tok, &mut p)?;
                        // Also consume any inline (param)/(result) after (type ...)
                        let (_ft, n) = parse_functype(&tok[p..])?;
                        p += n;
                        i
                    } else {
                        let (ft, n) = parse_functype(&tok[p..])?;
                        p += n;
                        let pos = module.types.iter().position(|t| *t == ft);
                        match pos {
                            Some(i) => i as u32,
                            None => { module.types.push(ft); (module.types.len() - 1) as u32 }
                        }
                    };
                    expect_rp(&tok, &mut p)?; // close (func
                    module.imports.push(ImportEntry {
                        module: mod_name.clone(),
                        field: field_name.clone(),
                        kind: ImportKind::Function(type_idx),
                    });
                    for ename in inline_exports {
                        module.exports.push(ExportEntry {
                            name: ename,
                            kind: ExternalKind::Function,
                            index: func_import_idx,
                        });
                    }
                } else {
                    // Not an inline import — restore position and parse normally
                    p = saved;
                    let num_func_imports = count_imports(&module.imports, ExternalKind::Function);
                    let idx = num_func_imports + module.functions.len() as u32;
                    if let Some(Token::Id(name)) = tok.get(p) {
                        names.bind(Namespace::Funcs, name.clone(), idx);
                    }
                    let (ti, body, exports) = parse_func_field(&tok, &mut p, &mut module.types, &mut names)?;
                    module.functions.push(ti);
                    module.code.push(body);
                    for ename in exports {
                        module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Function, index: idx });
                    }
                }
            }
            "table" => {
                // Save position after "table" keyword to handle inline import
                let saved = p;
                skip_id(&tok, &mut p);
                let inline_exports = collect_inline_exports(&tok, &mut p)?;
                if let Some((mod_name, field_name)) = consume_inline_import(&tok, &mut p)? {
                    // Inline import: (table $name (export "e")* (import "mod" "name") tabletype)
                    let table_import_idx = count_imports(&module.imports, ExternalKind::Table);
                    if let Some(Token::Id(name)) = tok.get(saved) {
                        names.bind(Namespace::Tables, name.clone(), table_import_idx);
                    }
                    let (t, n) = parse_tabletype(&tok[p..])?;
                    p += n;
                    expect_rp(&tok, &mut p)?; // close (table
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
                    p = saved;
                    let num_table_imports = count_imports(&module.imports, ExternalKind::Table);
                    let idx = num_table_imports + module.tables.len() as u32;
                    if let Some(Token::Id(name)) = tok.get(p) {
                        names.bind(Namespace::Tables, name.clone(), idx);
                    }
                    let (t, exports) = parse_table_field(&tok, &mut p)?;
                    module.tables.push(t);
                    for ename in exports {
                        module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Table, index: idx });
                    }
                }
            }
            "memory" => {
                // Save position after "memory" keyword to handle inline import
                let saved = p;
                skip_id(&tok, &mut p);
                let inline_exports = collect_inline_exports(&tok, &mut p)?;
                if let Some((mod_name, field_name)) = consume_inline_import(&tok, &mut p)? {
                    // Inline import: (memory $name (export "e")* (import "mod" "name") memtype)
                    let mem_import_idx = count_imports(&module.imports, ExternalKind::Memory);
                    if let Some(Token::Id(name)) = tok.get(saved) {
                        names.bind(Namespace::Memories, name.clone(), mem_import_idx);
                    }
                    let (m, n) = parse_memtype(&tok[p..])?;
                    p += n;
                    expect_rp(&tok, &mut p)?; // close (memory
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
                    p = saved;
                    let num_mem_imports = count_imports(&module.imports, ExternalKind::Memory);
                    let idx = num_mem_imports + module.memories.len() as u32;
                    if let Some(Token::Id(name)) = tok.get(p) {
                        names.bind(Namespace::Memories, name.clone(), idx);
                    }
                    let (m, exports) = parse_memory_field(&tok, &mut p)?;
                    module.memories.push(m);
                    for ename in exports {
                        module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Memory, index: idx });
                    }
                }
            }
            "global" => {
                // Save position after "global" keyword to handle inline import
                let saved = p;
                skip_id(&tok, &mut p);
                let inline_exports = collect_inline_exports(&tok, &mut p)?;
                if let Some((mod_name, field_name)) = consume_inline_import(&tok, &mut p)? {
                    // Inline import: (global $name (export "e")* (import "mod" "name") globaltype)
                    let global_import_idx = count_imports(&module.imports, ExternalKind::Global);
                    if let Some(Token::Id(name)) = tok.get(saved) {
                        names.bind(Namespace::Globals, name.clone(), global_import_idx);
                    }
                    let (gt, n) = parse_globaltype(&tok[p..])?;
                    p += n;
                    expect_rp(&tok, &mut p)?; // close (global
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
                    p = saved;
                    let num_global_imports = count_imports(&module.imports, ExternalKind::Global);
                    let idx = num_global_imports + module.globals.len() as u32;
                    if let Some(Token::Id(name)) = tok.get(p) {
                        names.bind(Namespace::Globals, name.clone(), idx);
                    }
                    let (g, exports) = parse_global_field(&tok, &mut p)?;
                    module.globals.push(g);
                    for ename in exports {
                        module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Global, index: idx });
                    }
                }
            }
            "export" => module.exports.push(parse_export_field(&tok, &mut p, &names)?),
            "start" => module.start = Some(parse_start_field(&tok, &mut p, &names)?),
            "elem" => module.elements.push(parse_elem_field(&tok, &mut p)?),
            "data" => module.data.push(parse_data_field(&tok, &mut p)?),
            _ => advance_past_rp(&tok, &mut p), // skip unknown fields
        }
    }

    // Expect closing RParen for the module.
    match tok.get(p) {
        Some(Token::RParen) => Ok(module),
        _ => Err(err("expected closing ')' for module")),
    }
}
