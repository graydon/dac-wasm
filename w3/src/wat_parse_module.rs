use crate::decode_export::ExportEntry;
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::ExternalKind;
use crate::wat_lexer::{tokenize, Token};
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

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
                let idx = module.functions.len() as u32;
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
            "table" => {
                let idx = module.tables.len() as u32;
                if let Some(Token::Id(name)) = tok.get(p) {
                    names.bind(Namespace::Tables, name.clone(), idx);
                }
                let (t, exports) = parse_table_field(&tok, &mut p)?;
                module.tables.push(t);
                for ename in exports {
                    module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Table, index: idx });
                }
            }
            "memory" => {
                let idx = module.memories.len() as u32;
                if let Some(Token::Id(name)) = tok.get(p) {
                    names.bind(Namespace::Memories, name.clone(), idx);
                }
                let (m, exports) = parse_memory_field(&tok, &mut p)?;
                module.memories.push(m);
                for ename in exports {
                    module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Memory, index: idx });
                }
            }
            "global" => {
                let idx = module.globals.len() as u32;
                if let Some(Token::Id(name)) = tok.get(p) {
                    names.bind(Namespace::Globals, name.clone(), idx);
                }
                let (g, exports) = parse_global_field(&tok, &mut p)?;
                module.globals.push(g);
                for ename in exports {
                    module.exports.push(ExportEntry { name: ename, kind: ExternalKind::Global, index: idx });
                }
            }
            "export" => module.exports.push(parse_export_field(&tok, &mut p)?),
            "start" => module.start = Some(parse_start_field(&tok, &mut p)?),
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
