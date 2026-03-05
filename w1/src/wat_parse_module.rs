use crate::decode_code::FunctionBody;
use crate::decode_export::ExportEntry;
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
            let func_idx = module.functions.len() as u32;
            if let Some(Token::Id(id)) = tokens.get(*pos) {
                names.bind(Namespace::Func, id, func_idx);
                *pos += 1;
            }
            let inline_exports = parse_inline_exports(tokens, pos)?;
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
        "table" => {
            let idx = module.tables.len() as u32;
            if let Some(Token::Id(id)) = tokens.get(*pos) {
                names.bind(Namespace::Table, id, idx);
                *pos += 1;
            }
            let inline_exports = parse_inline_exports(tokens, pos)?;
            let (tt, n) = parse_tabletype(&tokens[*pos..])?;
            *pos += n;
            module.tables.push(tt);
            for name in inline_exports {
                module.exports.push(ExportEntry { name, kind: ExternalKind::Table, index: idx });
            }
        }
        "memory" => {
            let idx = module.memories.len() as u32;
            if let Some(Token::Id(id)) = tokens.get(*pos) {
                names.bind(Namespace::Memory, id, idx);
                *pos += 1;
            }
            let inline_exports = parse_inline_exports(tokens, pos)?;
            let (mt, n) = parse_memtype(&tokens[*pos..])?;
            *pos += n;
            module.memories.push(mt);
            for name in inline_exports {
                module.exports.push(ExportEntry { name, kind: ExternalKind::Memory, index: idx });
            }
        }
        "global" => {
            let idx = module.globals.len() as u32;
            if let Some(Token::Id(id)) = tokens.get(*pos) {
                names.bind(Namespace::Global, id, idx);
                *pos += 1;
            }
            let inline_exports = parse_inline_exports(tokens, pos)?;
            let entry = parse_global_field(tokens, pos)?;
            module.globals.push(entry);
            for name in inline_exports {
                module.exports.push(ExportEntry { name, kind: ExternalKind::Global, index: idx });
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
