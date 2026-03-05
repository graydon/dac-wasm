use crate::decode_code::{FunctionBody, LocalEntry};
use crate::decode_data::DataSegment;
use crate::decode_element::ElementSegment;
use crate::decode_export::ExportEntry;
use crate::decode_global::GlobalEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::decode_init_expr::InitExpr;
use crate::error::DecodeError;
use crate::types::*;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_types::*;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

pub fn read_u32(tok: &[Token], p: &mut usize) -> Result<u32, DecodeError> {
    match tok.get(*p) {
        Some(Token::UnsignedInt(v)) => { *p += 1; Ok(*v as u32) }
        _ => Err(err("expected u32")),
    }
}

pub fn read_str(tok: &[Token], p: &mut usize) -> Result<String, DecodeError> {
    match tok.get(*p) {
        Some(Token::Str(b)) => {
            *p += 1;
            String::from_utf8(b.clone()).map_err(|_| err("bad utf8"))
        }
        _ => Err(err("expected string")),
    }
}

pub fn expect_rp(tok: &[Token], p: &mut usize) -> Result<(), DecodeError> {
    match tok.get(*p) {
        Some(Token::RParen) => { *p += 1; Ok(()) }
        _ => Err(err("expected ')'")),
    }
}

fn skip_id(tok: &[Token], p: &mut usize) {
    if matches!(tok.get(*p), Some(Token::Id(_))) { *p += 1; }
}

/// Collect inline `(export "name")` abbreviations, returning the export names.
pub fn collect_inline_exports(tok: &[Token], p: &mut usize) -> Result<Vec<String>, DecodeError> {
    let mut out = Vec::new();
    while matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "export")
    {
        *p += 2;
        out.push(read_str(tok, p)?);
        expect_rp(tok, p)?;
    }
    Ok(out)
}

/// Advance past the closing RParen whose matching LParen was already consumed.
pub fn advance_past_rp(tok: &[Token], p: &mut usize) {
    let mut d = 0u32;
    while *p < tok.len() {
        match &tok[*p] {
            Token::LParen => { d += 1; *p += 1; }
            Token::RParen if d > 0 => { d -= 1; *p += 1; }
            Token::RParen => { *p += 1; return; }
            _ => { *p += 1; }
        }
    }
}

fn read_signed(tok: &[Token], p: &mut usize) -> Result<i64, DecodeError> {
    match tok.get(*p) {
        Some(Token::UnsignedInt(n)) => { *p += 1; Ok(*n as i64) }
        Some(Token::SignedInt(n)) => { *p += 1; Ok(*n) }
        _ => Err(err("expected integer")),
    }
}

fn read_float(tok: &[Token], p: &mut usize) -> Result<f64, DecodeError> {
    match tok.get(*p) {
        Some(Token::Float(f)) => { *p += 1; Ok(*f) }
        Some(Token::UnsignedInt(n)) => { *p += 1; Ok(*n as f64) }
        Some(Token::SignedInt(n)) => { *p += 1; Ok(*n as f64) }
        _ => Err(err("expected number")),
    }
}

/// Parse an init expression with optional `(offset ...)` or `(instr ...)` wrapper.
pub fn parse_init_expr(tok: &[Token], p: &mut usize) -> Result<InitExpr, DecodeError> {
    let mut closes = 0u32;
    if matches!(tok.get(*p), Some(Token::LParen)) {
        *p += 1; closes += 1;
        if matches!(tok.get(*p), Some(Token::Keyword(k)) if k == "offset") {
            *p += 1;
            if matches!(tok.get(*p), Some(Token::LParen)) { *p += 1; closes += 1; }
        }
    }
    let kw = match tok.get(*p) {
        Some(Token::Keyword(k)) => { let s = k.clone(); *p += 1; s }
        _ => return Err(err("expected init expr keyword")),
    };
    let expr = match kw.as_str() {
        "i32.const" => InitExpr::I32Const(read_signed(tok, p)? as i32),
        "i64.const" => InitExpr::I64Const(read_signed(tok, p)?),
        "f32.const" => InitExpr::F32Const(read_float(tok, p)? as f32),
        "f64.const" => InitExpr::F64Const(read_float(tok, p)?),
        "global.get" => InitExpr::GlobalGet(read_u32(tok, p)?),
        _ => return Err(err(&format!("bad init expr '{kw}'"))),
    };
    for _ in 0..closes { expect_rp(tok, p)?; }
    Ok(expr)
}

/// `(type (func (param ...) (result ...)))`  — pos is right after "type" keyword.
pub fn parse_type_field(tok: &[Token], p: &mut usize) -> Result<FuncType, DecodeError> {
    skip_id(tok, p);
    match (tok.get(*p), tok.get(*p + 1)) {
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "func" => *p += 2,
        _ => return Err(err("expected (func) in type")),
    }
    let (ft, n) = parse_functype(&tok[*p..])?;
    *p += n;
    expect_rp(tok, p)?; // close (func
    expect_rp(tok, p)?; // close (type
    Ok(ft)
}

/// `(import "mod" "name" (func/table/memory/global ...))`
pub fn parse_import_field(tok: &[Token], p: &mut usize) -> Result<ImportEntry, DecodeError> {
    let module = read_str(tok, p)?;
    let field = read_str(tok, p)?;
    match tok.get(*p) { Some(Token::LParen) => *p += 1, _ => return Err(err("expected '('")) }
    let kw = match tok.get(*p) {
        Some(Token::Keyword(k)) => { let s = k.clone(); *p += 1; s }
        _ => return Err(err("expected import kind")),
    };
    let kind = match kw.as_str() {
        "func" => {
            skip_id(tok, p);
            if matches!((tok.get(*p), tok.get(*p + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
            {
                *p += 2; let i = read_u32(tok, p)?; expect_rp(tok, p)?;
                ImportKind::Function(i)
            } else { ImportKind::Function(read_u32(tok, p)?) }
        }
        "table" => {
            skip_id(tok, p);
            let (t, n) = parse_tabletype(&tok[*p..])?; *p += n; ImportKind::Table(t)
        }
        "memory" => {
            skip_id(tok, p);
            let (m, n) = parse_memtype(&tok[*p..])?; *p += n; ImportKind::Memory(m)
        }
        "global" => {
            skip_id(tok, p);
            let (g, n) = parse_globaltype(&tok[*p..])?; *p += n; ImportKind::Global(g)
        }
        _ => return Err(err("unknown import kind")),
    };
    expect_rp(tok, p)?; // close descriptor
    expect_rp(tok, p)?; // close import
    Ok(ImportEntry { module, field, kind })
}

/// `(func ...)` → (type_index, FunctionBody, inline_export_names).
pub fn parse_func_field(
    tok: &[Token], p: &mut usize, types: &mut Vec<FuncType>, names: &mut NameContext,
) -> Result<(u32, FunctionBody, Vec<String>), DecodeError> {
    skip_id(tok, p);
    names.clear_locals();
    let inline_exports = collect_inline_exports(tok, p)?;
    // Skip inline (import ...) wrappers if present
    while matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "import")
    { *p += 1; advance_past_rp(tok, p); }
    // Pre-scan for param names (before parse_functype consumes them)
    let mut local_idx = 0u32;
    {
        let mut scan = *p;
        while matches!((tok.get(scan), tok.get(scan + 1)),
            (Some(Token::LParen), Some(Token::Keyword(k))) if k == "param")
        {
            scan += 2;
            if let Some(Token::Id(name)) = tok.get(scan) {
                names.bind(Namespace::Locals, name.clone(), local_idx);
                scan += 1;
            }
            while !matches!(tok.get(scan), Some(Token::RParen) | None) {
                local_idx += 1;
                scan += 1;
            }
            if matches!(tok.get(scan), Some(Token::RParen)) { scan += 1; }
        }
    }
    // Explicit (type N/$name) or inline (param)/(result)
    let type_idx = if matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
    {
        *p += 2;
        let i = match tok.get(*p) {
            Some(Token::Id(name)) => {
                let idx = names.resolve(Namespace::Types, name)
                    .ok_or_else(|| err(&format!("unresolved type {}", name)))?;
                *p += 1; idx
            }
            _ => read_u32(tok, p)?,
        };
        expect_rp(tok, p)?; i
    } else {
        let (ft, n) = parse_functype(&tok[*p..])?;
        *p += n;
        let pos = types.iter().position(|t| *t == ft);
        match pos {
            Some(i) => i as u32,
            None => { types.push(ft); (types.len() - 1) as u32 }
        }
    };
    // If no inline params (e.g., explicit type), get param count from type
    if local_idx == 0 {
        if let Some(ft) = types.get(type_idx as usize) {
            local_idx = ft.params.len() as u32;
        }
    }
    // (local ...) declarations
    let mut locals = Vec::new();
    while matches!((tok.get(*p), tok.get(*p + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "local")
    {
        *p += 2;
        if let Some(Token::Id(name)) = tok.get(*p) {
            names.bind(Namespace::Locals, name.clone(), local_idx);
            *p += 1;
        }
        while !matches!(tok.get(*p), Some(Token::RParen) | None) {
            let (vt, n) = parse_valtype(&tok[*p..])?;
            locals.push(LocalEntry { count: 1, value_type: vt });
            local_idx += 1;
            *p += n;
        }
        expect_rp(tok, p)?;
    }
    // Parse instruction tokens before closing RParen
    let (instrs, consumed) = crate::wat_parse_instr::parse_instructions(&tok[*p..], names)?;
    *p += consumed;
    // Consume closing RParen of (func ...)
    expect_rp(tok, p)?;
    Ok((type_idx, FunctionBody { locals, code: Vec::new(), parsed_instructions: Some(instrs) }, inline_exports))
}

pub fn parse_table_field(tok: &[Token], p: &mut usize) -> Result<(TableType, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (t, n) = parse_tabletype(&tok[*p..])?; *p += n;
    expect_rp(tok, p)?; Ok((t, inline_exports))
}

pub fn parse_memory_field(tok: &[Token], p: &mut usize) -> Result<(MemoryType, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (m, n) = parse_memtype(&tok[*p..])?; *p += n;
    expect_rp(tok, p)?; Ok((m, inline_exports))
}

pub fn parse_global_field(tok: &[Token], p: &mut usize) -> Result<(GlobalEntry, Vec<String>), DecodeError> {
    skip_id(tok, p);
    let inline_exports = collect_inline_exports(tok, p)?;
    let (gt, n) = parse_globaltype(&tok[*p..])?; *p += n;
    let init = parse_init_expr(tok, p)?;
    expect_rp(tok, p)?;
    Ok((GlobalEntry { global_type: gt, init }, inline_exports))
}

pub fn parse_export_field(tok: &[Token], p: &mut usize) -> Result<ExportEntry, DecodeError> {
    let name = read_str(tok, p)?;
    match tok.get(*p) { Some(Token::LParen) => *p += 1, _ => return Err(err("expected '('")) }
    let kind = match tok.get(*p) {
        Some(Token::Keyword(k)) => match k.as_str() {
            "func" => { *p += 1; ExternalKind::Function }
            "table" => { *p += 1; ExternalKind::Table }
            "memory" => { *p += 1; ExternalKind::Memory }
            "global" => { *p += 1; ExternalKind::Global }
            _ => return Err(err("bad export kind")),
        },
        _ => return Err(err("expected export kind")),
    };
    let index = read_u32(tok, p)?;
    expect_rp(tok, p)?; // close descriptor
    expect_rp(tok, p)?; // close export
    Ok(ExportEntry { name, kind, index })
}

pub fn parse_start_field(tok: &[Token], p: &mut usize) -> Result<u32, DecodeError> {
    let idx = read_u32(tok, p)?; expect_rp(tok, p)?; Ok(idx)
}

pub fn parse_elem_field(tok: &[Token], p: &mut usize) -> Result<ElementSegment, DecodeError> {
    let table_index = read_u32(tok, p)?;
    let offset = parse_init_expr(tok, p)?;
    let mut func_indices = Vec::new();
    while matches!(tok.get(*p), Some(Token::UnsignedInt(_))) {
        func_indices.push(read_u32(tok, p)?);
    }
    expect_rp(tok, p)?;
    Ok(ElementSegment { table_index, offset, func_indices })
}

pub fn parse_data_field(tok: &[Token], p: &mut usize) -> Result<DataSegment, DecodeError> {
    let memory_index = read_u32(tok, p)?;
    let offset = parse_init_expr(tok, p)?;
    let data = match tok.get(*p) {
        Some(Token::Str(b)) => { *p += 1; b.clone() }
        _ => Vec::new(),
    };
    expect_rp(tok, p)?;
    Ok(DataSegment { memory_index, offset, data })
}
