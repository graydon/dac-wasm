use crate::error::DecodeError;
use crate::module::Module;
use crate::wat_lexer::{tokenize, Token};
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields::*;
use crate::wat_parse_module_aux::{
    dispatch_func, dispatch_global, dispatch_memory, dispatch_table,
};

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
        "func" => dispatch_func(tokens, pos, module, names)?,
        "table" => dispatch_table(tokens, pos, module, names)?,
        "memory" => dispatch_memory(tokens, pos, module, names)?,
        "global" => dispatch_global(tokens, pos, module, names)?,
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

fn expect_tok(
    tokens: &[Token], pos: &mut usize,
    pred: impl Fn(&Token) -> bool, label: &str,
) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(t) if pred(t) => { *pos += 1; Ok(()) }
        _ => Err(err(&format!("expected '{label}'"))),
    }
}
