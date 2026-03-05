use crate::decode_code::FunctionBody;
use crate::decode_export::ExportEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::{ExternalKind, FuncType};
use crate::wat_lexer::{tokenize, Token};
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

/// Parse a complete WAT text module into a Module struct.
pub fn parse_wat(input: &str) -> Result<Module, DecodeError> {
    let tokens = tokenize(input)?;
    let mut pos = 0usize;

    // Expect: ( module ...
    expect_tok(&tokens, &mut pos, |t| matches!(t, Token::LParen), "(")?;
    expect_tok(&tokens, &mut pos, |t| matches!(t, Token::Keyword(k) if k == "module"), "module")?;

    // optional module id
    if matches!(tokens.get(pos), Some(Token::Id(_))) {
        pos += 1;
    }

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

    // Parse module fields until closing RParen
    while pos < tokens.len() {
        match tokens.get(pos) {
            Some(Token::RParen) => break,
            Some(Token::LParen) => {
                pos += 1; // consume LParen
                match tokens.get(pos) {
                    Some(Token::Keyword(kw)) => {
                        let kw = kw.clone();
                        pos += 1; // consume keyword
                        dispatch_field(&kw, &tokens, &mut pos, &mut module, &mut names)?;
                        // consume closing RParen for this field
                        expect_tok(&tokens, &mut pos, |t| matches!(t, Token::RParen), ")")?;
                    }
                    _ => return Err(err("expected field keyword after '('")),
                }
            }
            _ => return Err(err("expected '(' or ')' in module body")),
        }
    }

    Ok(module)
}

fn dispatch_field(
    kw: &str, tokens: &[Token], pos: &mut usize, module: &mut Module, names: &mut NameContext,
) -> Result<(), DecodeError> {
    match kw {
        "type" => {
            let idx = module.types.len() as u32;
            if let Some(Token::Id(id)) = tokens.get(*pos) {
                names.bind(Namespace::Type, id, idx);
                *pos += 1;
            }
            let ft = parse_type_field(tokens, pos)?;
            module.types.push(ft);
        }
        "import" => {
            let entry = parse_import_field(tokens, pos)?;
            module.imports.push(entry);
        }
        "func" => {
            let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
                let id = id.clone();
                *pos += 1;
                Some(id)
            } else {
                None
            };
            let inline_exports = parse_inline_exports(tokens, pos)?;

            if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
                // Inline import: (func $name (import "mod" "name") typeuse)
                let func_idx = count_func_imports(&module.imports);
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Func, id, func_idx);
                }
                // Parse optional (type N) and inline param/result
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
                    module: imp_module,
                    field: imp_field,
                    kind: ImportKind::Function(tidx),
                });
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Function, index: func_idx });
                }
            } else {
                // Regular function definition
                let func_idx = count_func_imports(&module.imports) + module.functions.len() as u32;
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Func, id, func_idx);
                }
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
        }
        "table" => {
            let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
                let id = id.clone();
                *pos += 1;
                Some(id)
            } else {
                None
            };
            let inline_exports = parse_inline_exports(tokens, pos)?;

            if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
                let idx = count_table_imports(&module.imports);
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Table, id, idx);
                }
                let (tt, n) = parse_tabletype(&tokens[*pos..])?;
                *pos += n;
                module.imports.push(ImportEntry {
                    module: imp_module,
                    field: imp_field,
                    kind: ImportKind::Table(tt),
                });
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Table, index: idx });
                }
            } else {
                let idx = count_table_imports(&module.imports) + module.tables.len() as u32;
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Table, id, idx);
                }
                let (tt, n) = parse_tabletype(&tokens[*pos..])?;
                *pos += n;
                module.tables.push(tt);
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Table, index: idx });
                }
            }
        }
        "memory" => {
            let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
                let id = id.clone();
                *pos += 1;
                Some(id)
            } else {
                None
            };
            let inline_exports = parse_inline_exports(tokens, pos)?;

            if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
                let idx = count_memory_imports(&module.imports);
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Memory, id, idx);
                }
                let (mt, n) = parse_memtype(&tokens[*pos..])?;
                *pos += n;
                module.imports.push(ImportEntry {
                    module: imp_module,
                    field: imp_field,
                    kind: ImportKind::Memory(mt),
                });
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Memory, index: idx });
                }
            } else {
                let idx = count_memory_imports(&module.imports) + module.memories.len() as u32;
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Memory, id, idx);
                }
                let (mt, n) = parse_memtype(&tokens[*pos..])?;
                *pos += n;
                module.memories.push(mt);
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Memory, index: idx });
                }
            }
        }
        "global" => {
            let name_id = if let Some(Token::Id(id)) = tokens.get(*pos) {
                let id = id.clone();
                *pos += 1;
                Some(id)
            } else {
                None
            };
            let inline_exports = parse_inline_exports(tokens, pos)?;

            if let Some((imp_module, imp_field)) = try_parse_inline_import(tokens, pos) {
                let idx = count_global_imports(&module.imports);
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Global, id, idx);
                }
                let (gt, n) = parse_globaltype(&tokens[*pos..])?;
                *pos += n;
                module.imports.push(ImportEntry {
                    module: imp_module,
                    field: imp_field,
                    kind: ImportKind::Global(gt),
                });
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Global, index: idx });
                }
            } else {
                let idx = count_global_imports(&module.imports) + module.globals.len() as u32;
                if let Some(ref id) = name_id {
                    names.bind(Namespace::Global, id, idx);
                }
                let entry = parse_global_field(tokens, pos)?;
                module.globals.push(entry);
                for name in inline_exports {
                    module.exports.push(ExportEntry { name, kind: ExternalKind::Global, index: idx });
                }
            }
        }
        "export" => {
            let entry = parse_export_field(tokens, pos, names)?;
            module.exports.push(entry);
        }
        "start" => {
            let idx = match tokens.get(*pos) {
                Some(Token::UnsignedInt(v)) => { *pos += 1; *v as u32 }
                Some(Token::Id(id)) => {
                    let v = names.resolve(Namespace::Func, id)
                        .ok_or_else(|| err(&format!("unresolved name: {id}")))?;
                    *pos += 1; v
                }
                _ => return Err(err("expected start function index")),
            };
            module.start = Some(idx);
        }
        "elem" => {
            let seg = parse_elem_field(tokens, pos)?;
            module.elements.push(seg);
        }
        "data" => {
            let seg = parse_data_field(tokens, pos)?;
            module.data.push(seg);
        }
        _ => {
            // Skip unknown fields
            skip_to_rparen(tokens, pos);
        }
    }
    Ok(())
}

/// Try to parse an inline import abbreviation: `(import "mod" "name")`.
/// Returns `Some((module, field))` if found, `None` otherwise.
fn try_parse_inline_import(tokens: &[Token], pos: &mut usize) -> Option<(String, String)> {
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

fn count_func_imports(imports: &[ImportEntry]) -> u32 {
    imports.iter().filter(|i| matches!(i.kind, ImportKind::Function(_))).count() as u32
}

fn count_table_imports(imports: &[ImportEntry]) -> u32 {
    imports.iter().filter(|i| matches!(i.kind, ImportKind::Table(_))).count() as u32
}

fn count_memory_imports(imports: &[ImportEntry]) -> u32 {
    imports.iter().filter(|i| matches!(i.kind, ImportKind::Memory(_))).count() as u32
}

fn count_global_imports(imports: &[ImportEntry]) -> u32 {
    imports.iter().filter(|i| matches!(i.kind, ImportKind::Global(_))).count() as u32
}

/// Find or insert a FuncType, returning its index.
fn resolve_or_add_type(types: &mut Vec<FuncType>, ft: FuncType) -> u32 {
    for (i, existing) in types.iter().enumerate() {
        if *existing == ft {
            return i as u32;
        }
    }
    let idx = types.len() as u32;
    types.push(ft);
    idx
}

fn expect_tok(
    tokens: &[Token], pos: &mut usize,
    pred: impl Fn(&Token) -> bool, label: &str,
) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(t) if pred(t) => { *pos += 1; Ok(()) }
        _ => Err(err(&format!("expected '{label}'"))),
    }
}
