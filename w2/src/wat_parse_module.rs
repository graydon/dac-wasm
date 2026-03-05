//! WAT module parser — converts WAT text into a Module struct.

use crate::error::DecodeError;
use crate::module::Module;
use crate::wat_lexer::{tokenize, Token};
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

/// Parse a complete WAT module string into a `Module`.
///
/// Expects the form `(module <field>*)`.
pub fn parse_wat(input: &str) -> Result<Module, DecodeError> {
    let tokens = tokenize(input)?;
    let mut pos = 0;

    // Expect `(module`
    match (tokens.get(pos), tokens.get(pos + 1)) {
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "module" => pos += 2,
        _ => return Err(err("expected (module ...)")),
    }
    // Optional module id ($name)
    if matches!(tokens.get(pos), Some(Token::Id(_))) {
        pos += 1;
    }

    let mut names = NameContext::new();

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

    // Parse module fields
    while pos < tokens.len() {
        match tokens.get(pos) {
            Some(Token::RParen) => {
                // End of module
                break;
            }
            Some(Token::LParen) => {
                pos += 1;
                let kw = match tokens.get(pos) {
                    Some(Token::Keyword(k)) => { let k = k.clone(); pos += 1; k }
                    _ => return Err(err("expected field keyword after '('")),
                };
                let consumed = match kw.as_str() {
                    "type" => {
                        let idx = module.types.len() as u32;
                        if let Some(Token::Id(name)) = tokens.get(pos) {
                            names.bind(Namespace::Type, name, idx);
                        }
                        parse_type_field(&tokens[pos..], &mut module)?
                    }
                    "func" => {
                        let idx = module.functions.len() as u32;
                        if let Some(Token::Id(name)) = tokens.get(pos) {
                            names.bind(Namespace::Func, name, idx);
                        }
                        parse_func_field(&tokens[pos..], &mut module, &mut names)?
                    }
                    "table" => {
                        let idx = module.tables.len() as u32;
                        if let Some(Token::Id(name)) = tokens.get(pos) {
                            names.bind(Namespace::Table, name, idx);
                        }
                        parse_table_field(&tokens[pos..], &mut module)?
                    }
                    "memory" => {
                        let idx = module.memories.len() as u32;
                        if let Some(Token::Id(name)) = tokens.get(pos) {
                            names.bind(Namespace::Memory, name, idx);
                        }
                        parse_memory_field(&tokens[pos..], &mut module)?
                    }
                    "global" => {
                        let idx = module.globals.len() as u32;
                        if let Some(Token::Id(name)) = tokens.get(pos) {
                            names.bind(Namespace::Global, name, idx);
                        }
                        parse_global_field(&tokens[pos..], &mut module)?
                    }
                    "import" => parse_import_field(&tokens[pos..], &mut module)?,
                    "export" => parse_export_field(&tokens[pos..], &mut module, &names)?,
                    "start" => parse_start_field(&tokens[pos..], &mut module, &names)?,
                    "elem" => parse_elem_field(&tokens[pos..], &mut module)?,
                    "data" => parse_data_field(&tokens[pos..], &mut module)?,
                    _ => return Err(err(&format!("unknown module field: {}", kw))),
                };
                pos += consumed;
                // Expect closing RParen for this field
                match tokens.get(pos) {
                    Some(Token::RParen) => pos += 1,
                    _ => return Err(err("expected ')' closing module field")),
                }
            }
            _ => return Err(err("unexpected token in module")),
        }
    }

    Ok(module)
}
