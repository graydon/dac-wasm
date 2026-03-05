use crate::decode_code::LocalEntry;
use crate::decode_data::DataSegment;
use crate::decode_element::ElementSegment;
use crate::decode_export::ExportEntry;
use crate::decode_global::GlobalEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::decode_init_expr::InitExpr;
use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::types::*;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

/// Parse an init expression from tokens: e.g. `i32.const 42` or `global.get 0`.
pub fn parse_init_expr(tokens: &[Token], pos: &mut usize) -> Result<InitExpr, DecodeError> {
    // Handle folded form: (i32.const 0)
    let mut closes = 0u32;
    if matches!(tokens.get(*pos), Some(Token::LParen)) {
        *pos += 1; closes += 1;
        // Also handle (offset (i32.const 0))
        if matches!(tokens.get(*pos), Some(Token::Keyword(k)) if k == "offset") {
            *pos += 1;
            if matches!(tokens.get(*pos), Some(Token::LParen)) { *pos += 1; closes += 1; }
        }
    }
    let result = match tokens.get(*pos) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "i32.const" => {
                *pos += 1;
                let v = parse_i32(tokens, pos)?;
                Ok(InitExpr::I32Const(v))
            }
            "i64.const" => {
                *pos += 1;
                let v = parse_i64(tokens, pos)?;
                Ok(InitExpr::I64Const(v))
            }
            "f32.const" => {
                *pos += 1;
                let v = parse_f32(tokens, pos)?;
                Ok(InitExpr::F32Const(v))
            }
            "f64.const" => {
                *pos += 1;
                let v = parse_f64(tokens, pos)?;
                Ok(InitExpr::F64Const(v))
            }
            "global.get" => {
                *pos += 1;
                let idx = parse_u32(tokens, pos)?;
                Ok(InitExpr::GlobalGet(idx))
            }
            _ => Err(err(&format!("unexpected init expr keyword: {k}"))),
        },
        _ => Err(err("expected init expression")),
    };
    let expr = result?;
    for _ in 0..closes {
        match tokens.get(*pos) {
            Some(Token::RParen) => { *pos += 1; }
            _ => return Err(err("expected ')' after init expr")),
        }
    }
    Ok(expr)
}

fn parse_u32(tokens: &[Token], pos: &mut usize) -> Result<u32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as u32) }
        _ => Err(err("expected u32")),
    }
}

fn parse_i32(tokens: &[Token], pos: &mut usize) -> Result<i32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as i32) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as i32) }
        _ => Err(err("expected i32")),
    }
}

fn parse_i64(tokens: &[Token], pos: &mut usize) -> Result<i64, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as i64) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as i64) }
        _ => Err(err("expected i64")),
    }
}

fn parse_f32(tokens: &[Token], pos: &mut usize) -> Result<f32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Float(v)) => { *pos += 1; Ok(*v as f32) }
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as f32) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as f32) }
        _ => Err(err("expected f32")),
    }
}

fn parse_f64(tokens: &[Token], pos: &mut usize) -> Result<f64, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Float(v)) => { *pos += 1; Ok(*v) }
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as f64) }
        Some(Token::SignedInt(v)) => { *pos += 1; Ok(*v as f64) }
        _ => Err(err("expected f64")),
    }
}

/// Skip tokens until matching RParen at the same nesting depth.
pub fn skip_to_rparen(tokens: &[Token], pos: &mut usize) {
    let mut depth = 0i32;
    while *pos < tokens.len() {
        match &tokens[*pos] {
            Token::LParen => { depth += 1; *pos += 1; }
            Token::RParen if depth <= 0 => return,
            Token::RParen => { depth -= 1; *pos += 1; }
            _ => { *pos += 1; }
        }
    }
}

/// Parse `(type (func ...))` field. Returns FuncType.
pub fn parse_type_field(tokens: &[Token], pos: &mut usize) -> Result<FuncType, DecodeError> {
    // expect LParen "func"
    expect_lparen(tokens, pos)?;
    expect_kw(tokens, pos, "func")?;
    let (ft, n) = parse_functype(&tokens[*pos..])?;
    *pos += n;
    expect_rparen(tokens, pos)?; // close func
    Ok(ft)
}

/// Parse `(import "mod" "name" (desc))` field.
pub fn parse_import_field(
    tokens: &[Token], pos: &mut usize,
) -> Result<ImportEntry, DecodeError> {
    let module = expect_string(tokens, pos)?;
    let field = expect_string(tokens, pos)?;
    expect_lparen(tokens, pos)?;
    let kind = match tokens.get(*pos) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "func" => {
                *pos += 1;
                if matches!(tokens.get(*pos), Some(Token::Id(_))) { *pos += 1; }
                // optional (type N)
                let idx = parse_typeuse_index(tokens, pos)?;
                ImportKind::Function(idx)
            }
            "table" => { *pos += 1; let (t, n) = parse_tabletype(&tokens[*pos..])?; *pos += n; ImportKind::Table(t) }
            "memory" => { *pos += 1; let (m, n) = parse_memtype(&tokens[*pos..])?; *pos += n; ImportKind::Memory(m) }
            "global" => { *pos += 1; let (g, n) = parse_globaltype(&tokens[*pos..])?; *pos += n; ImportKind::Global(g) }
            o => return Err(err(&format!("unknown import desc: {o}"))),
        },
        _ => return Err(err("expected import descriptor keyword")),
    };
    expect_rparen(tokens, pos)?;
    Ok(ImportEntry { module, field, kind })
}

/// Parse (type N) inline, returning type index. Returns 0 if absent.
fn parse_typeuse_index(tokens: &[Token], pos: &mut usize) -> Result<u32, DecodeError> {
    if matches!((tokens.get(*pos), tokens.get(*pos + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type") {
        *pos += 2;
        let idx = parse_u32(tokens, pos)?;
        expect_rparen(tokens, pos)?;
        Ok(idx)
    } else {
        Ok(0)
    }
}

/// Parse inline `(export "name")` abbreviations. Returns the export names found.
pub fn parse_inline_exports(tokens: &[Token], pos: &mut usize) -> Result<Vec<String>, DecodeError> {
    let mut names = Vec::new();
    while matches!(
        (tokens.get(*pos), tokens.get(*pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "export"
    ) {
        *pos += 2; // consume LParen + "export"
        let name = expect_string(tokens, pos)?;
        expect_rparen(tokens, pos)?;
        names.push(name);
    }
    Ok(names)
}

/// Parse a func field body. Returns (type_idx_or_None, inline FuncType, locals, instructions).
/// Caller must consume the optional $id before calling this.
pub fn parse_func_field(
    tokens: &[Token], pos: &mut usize, names: &mut NameContext,
) -> Result<(Option<u32>, FuncType, Vec<LocalEntry>, Vec<Instruction>), DecodeError> {
    let mut type_idx = None;
    if matches!((tokens.get(*pos), tokens.get(*pos + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type") {
        *pos += 2;
        type_idx = Some(resolve_u32_or_name(tokens, pos, names, Namespace::Type)?);
        expect_rparen(tokens, pos)?;
    }
    let (ft, n) = parse_functype(&tokens[*pos..])?;
    *pos += n;
    // Bind parameter names as locals
    let mut local_idx = 0u32;
    {
        let mut scan = *pos - n;
        while scan < *pos {
            if matches!((tokens.get(scan), tokens.get(scan + 1)),
                        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "param") {
                scan += 2;
                if let Some(Token::Id(id)) = tokens.get(scan) {
                    names.bind(Namespace::Local, id, local_idx);
                    scan += 1;
                }
                while let Ok((_vt, vn)) = parse_valtype(&tokens[scan..]) {
                    local_idx += 1;
                    scan += vn;
                }
                if matches!(tokens.get(scan), Some(Token::RParen)) { scan += 1; }
            } else {
                scan += 1;
            }
        }
    }
    let mut locals = Vec::new();
    while matches!((tokens.get(*pos), tokens.get(*pos + 1)),
                   (Some(Token::LParen), Some(Token::Keyword(k))) if k == "local") {
        *pos += 2;
        if let Some(Token::Id(id)) = tokens.get(*pos) {
            names.bind(Namespace::Local, id, local_idx);
            *pos += 1;
        }
        while let Ok((vt, vn)) = parse_valtype(&tokens[*pos..]) {
            locals.push(LocalEntry { count: 1, value_type: vt });
            local_idx += 1;
            *pos += vn;
        }
        expect_rparen(tokens, pos)?;
    }
    // Parse remaining instructions in the body
    let (instructions, consumed) = crate::wat_parse_instr::parse_instructions(&tokens[*pos..], names)?;
    *pos += consumed;
    Ok((type_idx, ft, locals, instructions))
}

fn resolve_u32_or_name(
    tokens: &[Token], pos: &mut usize, names: &NameContext, ns: Namespace,
) -> Result<u32, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::UnsignedInt(v)) => { *pos += 1; Ok(*v as u32) }
        Some(Token::Id(id)) => {
            let idx = names.resolve(ns, id)
                .ok_or_else(|| err(&format!("unresolved name: {id}")))?;
            *pos += 1;
            Ok(idx)
        }
        _ => Err(err("expected u32 or $name")),
    }
}

/// Parse export field: "name" (desc idx)
pub fn parse_export_field(tokens: &[Token], pos: &mut usize, names: &NameContext) -> Result<ExportEntry, DecodeError> {
    let name = expect_string(tokens, pos)?;
    expect_lparen(tokens, pos)?;
    let (kind, ns) = match tokens.get(*pos) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "func" => (ExternalKind::Function, Namespace::Func),
            "table" => (ExternalKind::Table, Namespace::Table),
            "memory" => (ExternalKind::Memory, Namespace::Memory),
            "global" => (ExternalKind::Global, Namespace::Global),
            o => return Err(err(&format!("unknown export kind: {o}"))),
        },
        _ => return Err(err("expected export kind")),
    };
    *pos += 1;
    let index = resolve_u32_or_name(tokens, pos, names, ns)?;
    expect_rparen(tokens, pos)?;
    Ok(ExportEntry { name, kind, index })
}

/// Parse global field: globaltype init_expr
pub fn parse_global_field(tokens: &[Token], pos: &mut usize) -> Result<GlobalEntry, DecodeError> {
    let (gt, n) = parse_globaltype(&tokens[*pos..])?;
    *pos += n;
    let init = parse_init_expr(tokens, pos)?;
    Ok(GlobalEntry { global_type: gt, init })
}

/// Parse elem field: table_idx (offset expr) idx*
pub fn parse_elem_field(tokens: &[Token], pos: &mut usize) -> Result<ElementSegment, DecodeError> {
    let table_index = parse_u32(tokens, pos)?;
    expect_lparen(tokens, pos)?;
    expect_kw(tokens, pos, "offset")?;
    let offset = parse_init_expr(tokens, pos)?;
    expect_rparen(tokens, pos)?;
    let mut func_indices = Vec::new();
    while matches!(tokens.get(*pos), Some(Token::UnsignedInt(_))) {
        func_indices.push(parse_u32(tokens, pos)?);
    }
    Ok(ElementSegment { table_index, offset, func_indices })
}

/// Parse data field: mem_idx (offset expr) "bytes"
pub fn parse_data_field(tokens: &[Token], pos: &mut usize) -> Result<DataSegment, DecodeError> {
    let memory_index = parse_u32(tokens, pos)?;
    expect_lparen(tokens, pos)?;
    expect_kw(tokens, pos, "offset")?;
    let offset = parse_init_expr(tokens, pos)?;
    expect_rparen(tokens, pos)?;
    let data = expect_bytes(tokens, pos)?;
    Ok(DataSegment { memory_index, offset, data })
}

// --- helpers ---

fn expect_lparen(tokens: &[Token], pos: &mut usize) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::LParen) => { *pos += 1; Ok(()) }
        _ => Err(err("expected '('")),
    }
}

fn expect_rparen(tokens: &[Token], pos: &mut usize) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::RParen) => { *pos += 1; Ok(()) }
        _ => Err(err("expected ')'")),
    }
}

fn expect_kw(tokens: &[Token], pos: &mut usize, kw: &str) -> Result<(), DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Keyword(k)) if k == kw => { *pos += 1; Ok(()) }
        _ => Err(err(&format!("expected keyword '{kw}'"))),
    }
}

fn expect_string(tokens: &[Token], pos: &mut usize) -> Result<String, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Str(bytes)) => {
            *pos += 1;
            String::from_utf8(bytes.clone()).map_err(|_| DecodeError::InvalidUtf8)
        }
        _ => Err(err("expected string")),
    }
}

fn expect_bytes(tokens: &[Token], pos: &mut usize) -> Result<Vec<u8>, DecodeError> {
    match tokens.get(*pos) {
        Some(Token::Str(bytes)) => { *pos += 1; Ok(bytes.clone()) }
        _ => Err(err("expected byte string")),
    }
}
