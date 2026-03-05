//! WAT module field parsers — each field kind gets its own helper.
use crate::decode_code::{FunctionBody, LocalEntry};
use crate::decode_global::GlobalEntry;
use crate::decode_import::{ImportEntry, ImportKind};
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::FuncType;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_fields_aux::{parse_init_expr, resolve_or_read_u32};
use crate::wat_parse_inline_export::{parse_inline_exports, push_inline_exports};
use crate::wat_parse_types::*;

// Re-export auxiliary parsers so module parser can use `wat_parse_fields::*`.
pub use crate::wat_parse_fields_aux::{
    parse_data_field, parse_elem_field, parse_export_field, parse_start_field,
};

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

fn count_func_imports(m: &Module) -> u32 {
    m.imports.iter().filter(|i| matches!(i.kind, ImportKind::Function(_))).count() as u32
}
fn count_table_imports(m: &Module) -> u32 {
    m.imports.iter().filter(|i| matches!(i.kind, ImportKind::Table(_))).count() as u32
}
fn count_memory_imports(m: &Module) -> u32 {
    m.imports.iter().filter(|i| matches!(i.kind, ImportKind::Memory(_))).count() as u32
}
fn count_global_imports(m: &Module) -> u32 {
    m.imports.iter().filter(|i| matches!(i.kind, ImportKind::Global(_))).count() as u32
}

pub fn find_or_create_type(ft: &FuncType, m: &mut Module) -> u32 {
    for (i, t) in m.types.iter().enumerate() { if t == ft { return i as u32; } }
    m.types.push(ft.clone());
    (m.types.len() - 1) as u32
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
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let mut pos = skip_id(tokens, 0);
    let (inline_exports, new_pos) = parse_inline_exports(tokens, pos)?;
    pos = new_pos;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let mut type_idx: Option<u32> = None;
        if is_lparen_kw(tokens, pos, "type") {
            pos += 2;
            let (idx, p) = resolve_or_read_u32(tokens, pos, Namespace::Type, names)?;
            pos = expect_rparen(tokens, p)?;
            type_idx = Some(idx);
        }
        let (ft, n) = parse_functype(&tokens[pos..])?;
        pos += n;
        let idx = type_idx.unwrap_or_else(|| find_or_create_type(&ft, m));

        let func_idx = count_func_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Func, name, func_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Function(idx) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Function, func_idx);
        return Ok(pos);
    }

    // Regular (local) function
    let func_idx = count_func_imports(m) + m.functions.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Func, name, func_idx);
    }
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
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Function, func_idx);
    Ok(pos)
}

pub fn parse_table_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (tt, n) = parse_tabletype(&tokens[pos..])?;
        pos += n;

        let tbl_idx = count_table_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Table, name, tbl_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Table(tt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Table, tbl_idx);
        return Ok(pos);
    }

    let tbl_idx = count_table_imports(m) + m.tables.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Table, name, tbl_idx);
    }
    let (tt, n) = parse_tabletype(&tokens[pos..])?;
    m.tables.push(tt);
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Table, tbl_idx);
    Ok(pos + n)
}
pub fn parse_memory_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (mt, n) = parse_memtype(&tokens[pos..])?;
        pos += n;

        let mem_idx = count_memory_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Memory, name, mem_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Memory(mt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Memory, mem_idx);
        return Ok(pos);
    }

    let mem_idx = count_memory_imports(m) + m.memories.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Memory, name, mem_idx);
    }
    let (mt, n) = parse_memtype(&tokens[pos..])?;
    m.memories.push(mt);
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Memory, mem_idx);
    Ok(pos + n)
}
pub fn parse_global_field(tokens: &[Token], m: &mut Module, names: &mut NameContext) -> Result<usize, DecodeError> {
    let opt_name = match tokens.get(0) {
        Some(Token::Id(n)) => Some(n.clone()),
        _ => None,
    };
    let pos = skip_id(tokens, 0);
    let (inline_exports, mut pos) = parse_inline_exports(tokens, pos)?;

    // Check for inline import
    if is_lparen_kw(tokens, pos, "import") {
        pos += 2;
        let (mod_name, p) = read_string(tokens, pos)?; pos = p;
        let (field_name, p) = read_string(tokens, pos)?; pos = p;
        pos = expect_rparen(tokens, pos)?;

        let (gt, n) = parse_globaltype(&tokens[pos..])?;
        pos += n;

        let glb_idx = count_global_imports(m);
        if let Some(name) = &opt_name {
            names.bind(Namespace::Global, name, glb_idx);
        }
        m.imports.push(ImportEntry { module: mod_name, field: field_name, kind: ImportKind::Global(gt) });
        push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Global, glb_idx);
        return Ok(pos);
    }

    let glb_idx = count_global_imports(m) + m.globals.len() as u32;
    if let Some(name) = &opt_name {
        names.bind(Namespace::Global, name, glb_idx);
    }
    let (gt, n) = parse_globaltype(&tokens[pos..])?;
    let (init, n2) = parse_init_expr(&tokens[pos + n..])?;
    m.globals.push(GlobalEntry { global_type: gt, init });
    push_inline_exports(m, &inline_exports, crate::types::ExternalKind::Global, glb_idx);
    Ok(pos + n + n2)
}
