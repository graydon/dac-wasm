/// Auxiliary instruction parsing helpers extracted from wat_parse_instr.rs.

use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_instr::parse_block_type;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

pub(crate) fn next_u32(rest: &[Token]) -> Result<u32, DecodeError> {
    match rest.first() {
        Some(Token::UnsignedInt(n)) => Ok(*n as u32),
        Some(Token::SignedInt(n)) => Ok(*n as u32),
        _ => Err(err("expected u32 index")),
    }
}

pub(crate) fn parse_f32(rest: &[Token]) -> Result<(f32, usize), DecodeError> {
    match rest.first() {
        Some(Token::Float(f))       => Ok((*f as f32, 1)),
        Some(Token::UnsignedInt(n)) => Ok((*n as f32, 1)),
        Some(Token::SignedInt(n))    => Ok((*n as f32, 1)),
        Some(Token::Inf(neg))       => Ok((if *neg { f32::NEG_INFINITY } else { f32::INFINITY }, 1)),
        Some(Token::Nan)            => Ok((f32::NAN, 1)),
        Some(Token::NanPayload(p))  => {
            let bits = 0x7f80_0000u32 | (*p as u32 & 0x007f_ffff);
            Ok((f32::from_bits(bits), 1))
        }
        _ => Err(err("f32.const expects numeric value")),
    }
}

pub(crate) fn parse_f64(rest: &[Token]) -> Result<(f64, usize), DecodeError> {
    match rest.first() {
        Some(Token::Float(f))       => Ok((*f, 1)),
        Some(Token::UnsignedInt(n)) => Ok((*n as f64, 1)),
        Some(Token::SignedInt(n))    => Ok((*n as f64, 1)),
        Some(Token::Inf(neg))       => Ok((if *neg { f64::NEG_INFINITY } else { f64::INFINITY }, 1)),
        Some(Token::Nan)            => Ok((f64::NAN, 1)),
        Some(Token::NanPayload(p))  => {
            let bits = 0x7ff0_0000_0000_0000u64 | (*p & 0x000f_ffff_ffff_ffff);
            Ok((f64::from_bits(bits), 1))
        }
        _ => Err(err("f64.const expects numeric value")),
    }
}

/// Resolve a named or numeric index in the given namespace and wrap with `ctor`.
fn resolve_or_u32(
    rest: &[Token], names: &mut NameContext, ns: Namespace, ctor: fn(u32) -> Instruction,
) -> Result<(Instruction, usize), DecodeError> {
    if let Some(Token::Id(name)) = rest.first() {
        let idx = names.resolve(ns, name)
            .ok_or_else(|| err(&format!("unresolved {}", name)))?;
        return Ok((ctor(idx), 2));
    }
    Ok((ctor(next_u32(rest)?), 2))
}

/// Resolve a named or numeric label index and wrap with `ctor`.
fn resolve_label_or_u32(
    rest: &[Token], names: &mut NameContext, ctor: fn(u32) -> Instruction,
) -> Result<(Instruction, usize), DecodeError> {
    if let Some(Token::Id(name)) = rest.first() {
        let idx = names.resolve_label(name)
            .ok_or_else(|| err(&format!("unresolved label {}", name)))?;
        return Ok((ctor(idx), 2));
    }
    Ok((ctor(next_u32(rest)?), 2))
}

/// Parse an optional label + block type for block/loop/if.
fn parse_labeled_block(
    rest: &[Token], names: &mut NameContext, ctor: fn(crate::types::BlockType) -> Instruction,
) -> (Instruction, usize) {
    let mut skip = 0;
    let label = if let Some(Token::Id(name)) = rest.first() {
        skip = 1; Some(name.as_str())
    } else { None };
    names.push_label(label);
    let (bt, c) = parse_block_type(&rest[skip..]);
    (ctor(bt), 1 + skip + c)
}

/// Dispatch keyword + index instructions (br, call, local.get, etc).
pub(crate) fn dispatch_index(
    kw: &str, rest: &[Token], names: &mut NameContext,
) -> Result<Option<(Instruction, usize)>, DecodeError> {
    match kw {
        "br" => resolve_label_or_u32(rest, names, Instruction::Br).map(Some),
        "br_if" => resolve_label_or_u32(rest, names, Instruction::BrIf).map(Some),
        "call" => resolve_or_u32(rest, names, Namespace::Funcs, Instruction::Call).map(Some),
        "call_indirect" => {
            if matches!((rest.first(), rest.get(1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
            {
                let idx = match rest.get(2) {
                    Some(Token::Id(name)) => names.resolve(Namespace::Types, name)
                        .ok_or_else(|| err(&format!("unresolved type {}", name)))?,
                    Some(Token::UnsignedInt(n)) => *n as u32,
                    _ => return Err(err("expected type index")),
                };
                return Ok(Some((Instruction::CallIndirect(idx), 5)));
            }
            Ok(Some((Instruction::CallIndirect(next_u32(rest)?), 2)))
        }
        "local.get" | "get_local" =>
            resolve_or_u32(rest, names, Namespace::Locals, Instruction::GetLocal).map(Some),
        "local.set" | "set_local" =>
            resolve_or_u32(rest, names, Namespace::Locals, Instruction::SetLocal).map(Some),
        "local.tee" | "tee_local" =>
            resolve_or_u32(rest, names, Namespace::Locals, Instruction::TeeLocal).map(Some),
        "global.get" | "get_global" =>
            resolve_or_u32(rest, names, Namespace::Globals, Instruction::GetGlobal).map(Some),
        "global.set" | "set_global" =>
            resolve_or_u32(rest, names, Namespace::Globals, Instruction::SetGlobal).map(Some),
        _ => Ok(None),
    }
}

/// Dispatch `br_table` instruction.
pub(crate) fn dispatch_br_table(
    rest: &[Token], names: &mut NameContext,
) -> Result<(Instruction, usize), DecodeError> {
    let mut vals = Vec::new();
    let mut eaten = 0usize;
    for tok in rest.iter() {
        match tok {
            Token::UnsignedInt(n) => { vals.push(*n as u32); eaten += 1; }
            Token::Id(name) => {
                let idx = names.resolve_label(name)
                    .ok_or_else(|| err(&format!("unresolved label {}", name)))?;
                vals.push(idx);
                eaten += 1;
            }
            _ => break,
        }
    }
    if vals.is_empty() { return Err(err("br_table needs at least one label")); }
    let default = vals.pop().unwrap();
    Ok((Instruction::BrTable { targets: vals, default }, 1 + eaten))
}

/// Dispatch constant instructions.
pub(crate) fn dispatch_const(
    kw: &str, rest: &[Token],
) -> Result<Option<(Instruction, usize)>, DecodeError> {
    match kw {
        "i32.const" => {
            let v = match rest.first() {
                Some(Token::UnsignedInt(n)) => *n as i32,
                Some(Token::SignedInt(n))   => *n as i32,
                _ => return Err(err("i32.const expects integer")),
            };
            Ok(Some((Instruction::I32Const(v), 2)))
        }
        "i64.const" => {
            let v = match rest.first() {
                Some(Token::UnsignedInt(n)) => *n as i64,
                Some(Token::SignedInt(n))   => *n as i64,
                _ => return Err(err("i64.const expects integer")),
            };
            Ok(Some((Instruction::I64Const(v), 2)))
        }
        "f32.const" => { let (f, c) = parse_f32(rest)?; Ok(Some((Instruction::F32Const(f), 1 + c))) }
        "f64.const" => { let (f, c) = parse_f64(rest)?; Ok(Some((Instruction::F64Const(f), 1 + c))) }
        _ => Ok(None),
    }
}

/// Dispatch block/loop/if/else/end instructions.
pub(crate) fn dispatch_block(
    kw: &str, rest: &[Token], names: &mut NameContext,
) -> Result<Option<(Instruction, usize)>, DecodeError> {
    match kw {
        "block" => Ok(Some(parse_labeled_block(rest, names, Instruction::Block))),
        "loop"  => Ok(Some(parse_labeled_block(rest, names, Instruction::Loop))),
        "if"    => Ok(Some(parse_labeled_block(rest, names, Instruction::If))),
        "else"  => Ok(Some((Instruction::Else, 1))),
        "end"   => { names.pop_label(); Ok(Some((Instruction::End, 1))) }
        _ => Ok(None),
    }
}
