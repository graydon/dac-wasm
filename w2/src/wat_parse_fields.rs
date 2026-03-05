//! WAT module field parsers — each field kind gets its own helper.
use crate::decode_code::{FunctionBody, LocalEntry};
use crate::decode_data::DataSegment;
use crate::decode_element::ElementSegment;
use crate::decode_export::ExportEntry;
use crate::decode_global::GlobalEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::decode_init_expr::InitExpr;
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::{ExternalKind, FuncType};
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

pub fn expect_rparen(tokens: &[Token], pos: usize) -> Result<usize, DecodeError> {
    if matches!(tokens.get(pos), Some(Token::RParen)) { Ok(pos + 1) } else { Err(err("expected ')'")) }
}
pub fn read_u32(tokens: &[Token], pos: usize) -> Result<(u32, usize), DecodeError> {
    match tokens.get(pos) {
        Some(Token::UnsignedInt(v)) => Ok((*v as u32, pos + 1)),
        _ => Err(err("expected unsigned integer")),
    }
}

fn read_string(tokens: &[Token], pos: usize) -> Result<(String, usize), DecodeError> {
    match tokens.get(pos) {
        Some(Token::Str(b)) => Ok((String::from_utf8(b.clone()).map_err(|_| err("bad utf8"))?, pos + 1)),
        _ => Err(err("expected string")),
    }
}

fn skip_id(tokens: &[Token], pos: usize) -> usize {
    if matches!(tokens.get(pos), Some(Token::Id(_))) { pos + 1 } else { pos }
}

fn is_lparen_kw(tokens: &[Token], pos: usize, kw: &str) -> bool {
    matches!((tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == kw)
}

pub fn find_or_create_type(ft: &FuncType, m: &mut Module) -> u32 {
    for (i, t) in m.types.iter().enumerate() { if t == ft { return i as u32; } }
    m.types.push(ft.clone());
    (m.types.len() - 1) as u32
}

fn read_init_value(tokens: &[Token], pos: usize) -> Result<(InitExpr, usize), DecodeError> {
    let kw = match tokens.get(pos) {
        Some(Token::Keyword(k)) => k.as_str(),
        _ => return Err(err("expected init expression keyword")),
    };
    let p = pos + 1;
    match (kw, tokens.get(p)) {
        ("i32.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::I32Const(*v as i32), p+1)),
        ("i32.const", Some(Token::SignedInt(v))) => Ok((InitExpr::I32Const(*v as i32), p+1)),
        ("i64.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::I64Const(*v as i64), p+1)),
        ("i64.const", Some(Token::SignedInt(v))) => Ok((InitExpr::I64Const(*v as i64), p+1)),
        ("f32.const", Some(Token::Float(v))) => Ok((InitExpr::F32Const(*v as f32), p+1)),
        ("f32.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::F32Const(*v as f32), p+1)),
        ("f64.const", Some(Token::Float(v))) => Ok((InitExpr::F64Const(*v), p+1)),
        ("f64.const", Some(Token::UnsignedInt(v))) => Ok((InitExpr::F64Const(*v as f64), p+1)),
        ("global.get", _) => { let (idx, n) = read_u32(tokens, p)?; Ok((InitExpr::GlobalGet(idx), n)) }
        _ => Err(err("invalid init expression")),
    }
}
pub fn parse_init_expr(tokens: &[Token]) -> Result<(InitExpr, usize), DecodeError> {
    let w = is_lparen_kw(tokens, 0, "offset");
    // Check for folded form: (i32.const 0) — LParen then keyword that is an init expr
    let folded = !w && matches!(tokens.first(), Some(Token::LParen))
        && matches!(tokens.get(1), Some(Token::Keyword(k))
            if k.ends_with(".const") || k == "global.get");
    let start = if w { 2 } else if folded { 1 } else { 0 };
    let (expr, mut p) = read_init_value(tokens, start)?;
    if w || folded { p = expect_rparen(tokens, p)?; }
    Ok((expr, p))
}
pub fn parse_type_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let mut pos = skip_id(tokens, 0);
    if !is_lparen_kw(tokens, pos, "func") { return Err(err("expected (func ...) inside type")); }
    pos += 2;
    let (ft, n) = parse_functype(&tokens[pos..])?;
    pos = expect_rparen(tokens, pos + n)?;
    m.types.push(ft);
    Ok(pos)
}
pub fn parse_import_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let (module_name, mut pos) = read_string(tokens, 0)?;
    let (field_name, p) = read_string(tokens, pos)?; pos = p;
    if !matches!(tokens.get(pos), Some(Token::LParen)) { return Err(err("expected '('")); }
    pos += 1;
    let kind_kw = match tokens.get(pos) {
        Some(Token::Keyword(k)) => { let k = k.clone(); pos += 1; k }
        _ => return Err(err("expected import kind")),
    };
    pos = skip_id(tokens, pos);
    let kind = match kind_kw.as_str() {
        "func" => {
            if is_lparen_kw(tokens, pos, "type") {
                pos += 2;
                let (idx, p) = read_u32(tokens, pos)?;
                pos = expect_rparen(tokens, p)?;
                ImportKind::Function(idx)
            } else if matches!(tokens.get(pos), Some(Token::LParen)) {
                let (ft, n) = parse_functype(&tokens[pos..])?; pos += n;
                ImportKind::Function(find_or_create_type(&ft, m))
            } else { ImportKind::Function(0) }
        }
        "table" => { let (tt, n) = parse_tabletype(&tokens[pos..])?; pos += n; ImportKind::Table(tt) }
        "memory" => { let (mt, n) = parse_memtype(&tokens[pos..])?; pos += n; ImportKind::Memory(mt) }
        "global" => { let (gt, n) = parse_globaltype(&tokens[pos..])?; pos += n; ImportKind::Global(gt) }
        _ => return Err(err("unknown import kind")),
    };
    pos = expect_rparen(tokens, pos)?;
    m.imports.push(ImportEntry { module: module_name, field: field_name, kind });
    Ok(pos)
}
pub fn parse_func_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let mut pos = skip_id(tokens, 0);
    names.clear_namespace(Namespace::Local);
    // Bind params as locals
    let mut local_idx: u32 = 0;
    let mut type_idx: Option<u32> = None;
    if is_lparen_kw(tokens, pos, "type") {
        pos += 2;
        let (idx, p) = resolve_or_read_u32(tokens, pos, Namespace::Type, names)?;
        pos = expect_rparen(tokens, p)?;
        type_idx = Some(idx);
    }
    // Parse params/results, binding named params as locals
    let save = pos;
    while is_lparen_kw(tokens, pos, "param") {
        pos += 2;
        if let Some(Token::Id(name)) = tokens.get(pos) {
            names.bind(Namespace::Local, name, local_idx);
            pos += 1;
        }
        while !matches!(tokens.get(pos), Some(Token::RParen)) {
            let (_vt, vn) = parse_valtype(&tokens[pos..])?;
            local_idx += 1;
            pos += vn;
        }
        pos += 1;
    }
    // Skip results (don't reset pos, functype parser needs all of them)
    // Re-parse for functype
    let (ft, n) = parse_functype(&tokens[save..])?; pos = save + n;
    let idx = type_idx.unwrap_or_else(|| find_or_create_type(&ft, m));
    let mut locals = Vec::new();
    while is_lparen_kw(tokens, pos, "local") {
        pos += 2;
        if let Some(Token::Id(name)) = tokens.get(pos) {
            names.bind(Namespace::Local, name, local_idx);
            pos += 1;
        }
        while !matches!(tokens.get(pos), Some(Token::RParen)) {
            let (vt, vn) = parse_valtype(&tokens[pos..])?;
            locals.push(LocalEntry { count: 1, value_type: vt });
            local_idx += 1;
            pos += vn;
        }
        pos += 1;
    }
    let (instrs, n) = crate::wat_parse_instr::parse_instructions(&tokens[pos..], names)?;
    pos += n;
    m.functions.push(idx);
    m.code.push(FunctionBody { locals, code: Vec::new(), parsed_instructions: Some(instrs) });
    Ok(pos)
}

fn resolve_or_read_u32(
    tokens: &[Token], pos: usize, ns: Namespace, names: &NameContext,
) -> Result<(u32, usize), DecodeError> {
    match tokens.get(pos) {
        Some(Token::Id(name)) => match names.resolve(ns, name) {
            Some(idx) => Ok((idx, pos + 1)),
            None => Err(err(&format!("unresolved name: {}", name))),
        },
        _ => read_u32(tokens, pos),
    }
}
pub fn parse_table_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let pos = skip_id(tokens, 0);
    let (tt, n) = parse_tabletype(&tokens[pos..])?;
    m.tables.push(tt);
    Ok(pos + n)
}
pub fn parse_memory_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let pos = skip_id(tokens, 0);
    let (mt, n) = parse_memtype(&tokens[pos..])?;
    m.memories.push(mt);
    Ok(pos + n)
}
pub fn parse_global_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let pos = skip_id(tokens, 0);
    let (gt, n) = parse_globaltype(&tokens[pos..])?;
    let (init, n2) = parse_init_expr(&tokens[pos + n..])?;
    m.globals.push(GlobalEntry { global_type: gt, init });
    Ok(pos + n + n2)
}
pub fn parse_export_field(tokens: &[Token], m: &mut Module, names: &NameContext) -> Result<usize, DecodeError> {
    let (name, mut pos) = read_string(tokens, 0)?;
    if !matches!(tokens.get(pos), Some(Token::LParen)) { return Err(err("expected '('")); }
    pos += 1;
    let (kind, ns) = match tokens.get(pos) {
        Some(Token::Keyword(k)) => { pos += 1; match k.as_str() {
            "func" => (ExternalKind::Function, Namespace::Func),
            "table" => (ExternalKind::Table, Namespace::Table),
            "memory" => (ExternalKind::Memory, Namespace::Memory),
            "global" => (ExternalKind::Global, Namespace::Global),
            _ => return Err(err("unknown export kind")),
        }}
        _ => return Err(err("expected export kind")),
    };
    let (index, p) = resolve_or_read_u32(tokens, pos, ns, names)?;
    pos = expect_rparen(tokens, p)?;
    m.exports.push(ExportEntry { name, kind, index });
    Ok(pos)
}
pub fn parse_start_field(tokens: &[Token], m: &mut Module, names: &NameContext) -> Result<usize, DecodeError> {
    let (idx, pos) = resolve_or_read_u32(tokens, 0, Namespace::Func, names)?;
    m.start = Some(idx);
    Ok(pos)
}
pub fn parse_elem_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let (table_index, mut pos) = read_u32(tokens, 0)?;
    let (offset, n) = parse_init_expr(&tokens[pos..])?; pos += n;
    let mut func_indices = Vec::new();
    while matches!(tokens.get(pos), Some(Token::UnsignedInt(_))) {
        let (idx, p) = read_u32(tokens, pos)?;
        func_indices.push(idx); pos = p;
    }
    m.elements.push(ElementSegment { table_index, offset, func_indices });
    Ok(pos)
}
pub fn parse_data_field(tokens: &[Token], m: &mut Module) -> Result<usize, DecodeError> {
    let (memory_index, mut pos) = read_u32(tokens, 0)?;
    let (offset, n) = parse_init_expr(&tokens[pos..])?; pos += n;
    let mut data = Vec::new();
    while let Some(Token::Str(b)) = tokens.get(pos) { data.extend_from_slice(b); pos += 1; }
    m.data.push(DataSegment { memory_index, offset, data });
    Ok(pos)
}
