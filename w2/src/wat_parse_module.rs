//! WAT module parser — converts WAT text into a Module struct.

use crate::error::DecodeError;
use crate::module::Module;
use crate::wat_lexer::{tokenize, Token};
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
                    "type" => parse_type_field(&tokens[pos..], &mut module)?,
                    "import" => parse_import_field(&tokens[pos..], &mut module)?,
                    "func" => parse_func_field(&tokens[pos..], &mut module)?,
                    "table" => parse_table_field(&tokens[pos..], &mut module)?,
                    "memory" => parse_memory_field(&tokens[pos..], &mut module)?,
                    "global" => parse_global_field(&tokens[pos..], &mut module)?,
                    "export" => parse_export_field(&tokens[pos..], &mut module)?,
                    "start" => parse_start_field(&tokens[pos..], &mut module)?,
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
