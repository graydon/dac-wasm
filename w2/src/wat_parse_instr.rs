//! WAT instruction parser — converts token stream into `Instruction` values.

use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_instr_num::keyword_to_instruction;
use crate::wat_parse_instr_aux::{natural_align, parse_memarg, mem_op};

// Re-export parse_block_type so existing users keep working.
pub use crate::wat_parse_instr_aux::parse_block_type;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

fn kw_at(tokens: &[Token], i: usize) -> Option<&str> {
    match tokens.get(i) { Some(Token::Keyword(k)) => Some(k), _ => None }
}

fn read_u32(tokens: &[Token]) -> Result<u32, DecodeError> {
    match tokens.first() { Some(Token::UnsignedInt(n)) => Ok(*n as u32), _ => Err(err("expected u32")) }
}

fn resolve_index(tokens: &[Token], ns: Namespace, names: &NameContext) -> Result<u32, DecodeError> {
    match tokens.first() {
        Some(Token::Id(name)) => names.resolve(ns, name)
            .ok_or_else(|| err(&format!("unresolved name: {}", name))),
        _ => read_u32(tokens),
    }
}

/// Parse one instruction, returning it and the number of tokens consumed.
pub fn parse_instruction(tokens: &[Token], names: &mut NameContext) -> Result<(Instruction, usize), DecodeError> {
    let kw = match kw_at(tokens, 0) {
        Some(k) => k,
        None => return Err(err("expected instruction keyword")),
    };

    match kw {
        "block" | "loop" | "if" => {
            let mut offset = 1;
            let label = if let Some(Token::Id(name)) = tokens.get(offset) {
                offset += 1;
                Some(name.as_str())
            } else {
                None
            };
            names.push_label(label);
            let (bt, n) = parse_block_type(&tokens[offset..]);
            let i = match kw { "block" => Instruction::Block(bt), "loop" => Instruction::Loop(bt), _ => Instruction::If(bt) };
            return Ok((i, offset + n));
        }
        "else" => return Ok((Instruction::Else, 1)),
        "end" => {
            names.pop_label();
            return Ok((Instruction::End, 1));
        }
        _ => {}
    }

    if let Some(ctor) = mem_op(kw) {
        let nat = natural_align(kw);
        let (ma, n) = parse_memarg(&tokens[1..], nat);
        return Ok((ctor(ma), 1 + n));
    }

    if let Some(instr) = keyword_to_instruction(kw) {
        return Ok((instr, 1));
    }

    match kw {
        "br" => {
            let idx = match tokens.get(1) {
                Some(Token::Id(name)) => names.resolve_label(name)
                    .ok_or_else(|| err(&format!("unresolved label: {}", name)))?,
                _ => read_u32(&tokens[1..])?,
            };
            return Ok((Instruction::Br(idx), 2));
        }
        "br_if" => {
            let idx = match tokens.get(1) {
                Some(Token::Id(name)) => names.resolve_label(name)
                    .ok_or_else(|| err(&format!("unresolved label: {}", name)))?,
                _ => read_u32(&tokens[1..])?,
            };
            return Ok((Instruction::BrIf(idx), 2));
        }
        "call" => return Ok((Instruction::Call(resolve_index(&tokens[1..], Namespace::Func, names)?), 2)),
        "call_indirect" => {
            if matches!((tokens.get(1), tokens.get(2)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
            {
                return Ok((Instruction::CallIndirect(resolve_index(&tokens[3..], Namespace::Type, names)?), 5));
            }
            return Ok((Instruction::CallIndirect(resolve_index(&tokens[1..], Namespace::Type, names)?), 2));
        }
        "local.get" | "get_local" => return Ok((Instruction::GetLocal(resolve_index(&tokens[1..], Namespace::Local, names)?), 2)),
        "local.set" | "set_local" => return Ok((Instruction::SetLocal(resolve_index(&tokens[1..], Namespace::Local, names)?), 2)),
        "local.tee" | "tee_local" => return Ok((Instruction::TeeLocal(resolve_index(&tokens[1..], Namespace::Local, names)?), 2)),
        "global.get" | "get_global" => return Ok((Instruction::GetGlobal(resolve_index(&tokens[1..], Namespace::Global, names)?), 2)),
        "global.set" | "set_global" => return Ok((Instruction::SetGlobal(resolve_index(&tokens[1..], Namespace::Global, names)?), 2)),
        _ => {}
    }

    if kw == "br_table" {
        let mut pos = 1;
        let mut labels = Vec::new();
        loop {
            match tokens.get(pos) {
                Some(Token::UnsignedInt(v)) => {
                    labels.push(*v as u32);
                    pos += 1;
                }
                Some(Token::Id(name)) => {
                    let idx = names.resolve_label(name)
                        .ok_or_else(|| err(&format!("unresolved label: {}", name)))?;
                    labels.push(idx);
                    pos += 1;
                }
                _ => break,
            }
        }
        if labels.is_empty() {
            return Err(err("br_table requires at least one label"));
        }
        let default = labels.pop().unwrap();
        return Ok((Instruction::BrTable { targets: labels, default }, pos));
    }

    match kw {
        "i32.const" => { let v = match tokens.get(1) {
            Some(Token::UnsignedInt(n)) => *n as i32, Some(Token::SignedInt(n)) => *n as i32,
            _ => return Err(err("i32.const: expected integer")),
        }; return Ok((Instruction::I32Const(v), 2)); }
        "i64.const" => { let v = match tokens.get(1) {
            Some(Token::UnsignedInt(n)) => *n as i64, Some(Token::SignedInt(n)) => *n,
            _ => return Err(err("i64.const: expected integer")),
        }; return Ok((Instruction::I64Const(v), 2)); }
        "f32.const" => { let v: f32 = match tokens.get(1) {
            Some(Token::Float(f)) => *f as f32, Some(Token::UnsignedInt(n)) => *n as f32,
            Some(Token::SignedInt(n)) => *n as f32,
            Some(Token::Inf(neg)) => if *neg { f32::NEG_INFINITY } else { f32::INFINITY },
            Some(Token::Nan) => f32::NAN,
            Some(Token::NanPayload(p)) => f32::from_bits(0x7fc00000 | (*p as u32)),
            _ => return Err(err("f32.const: expected number")),
        }; return Ok((Instruction::F32Const(v), 2)); }
        "f64.const" => { let v: f64 = match tokens.get(1) {
            Some(Token::Float(f)) => *f, Some(Token::UnsignedInt(n)) => *n as f64,
            Some(Token::SignedInt(n)) => *n as f64,
            Some(Token::Inf(neg)) => if *neg { f64::NEG_INFINITY } else { f64::INFINITY },
            Some(Token::Nan) => f64::NAN,
            Some(Token::NanPayload(p)) => f64::from_bits(0x7ff8000000000000 | *p),
            _ => return Err(err("f64.const: expected number")),
        }; return Ok((Instruction::F64Const(v), 2)); }
        _ => {}
    }
    Err(err(&format!("unknown instruction: {}", kw)))
}

/// Parse zero or more instructions, stopping at end-of-slice or RParen.
/// Handles both flat keyword instructions and folded `(op ...)` s-expressions.
pub fn parse_instructions(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < tokens.len() {
        match tokens.get(pos) {
            Some(Token::RParen) => break,
            Some(Token::LParen) => {
                let (instrs, n) = crate::wat_parse_fold::parse_folded(&tokens[pos..], names)?;
                out.extend(instrs);
                pos += n;
            }
            Some(Token::Keyword(_)) => {
                let (instr, n) = parse_instruction(&tokens[pos..], names)?;
                out.push(instr);
                pos += n;
            }
            _ => break,
        }
    }
    Ok((out, pos))
}
