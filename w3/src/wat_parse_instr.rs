use crate::error::DecodeError;
use crate::instruction::{Instruction, MemArg};
use crate::types::{BlockType, ValueType};
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_instr_num::keyword_to_instruction;

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

pub fn parse_instruction(tokens: &[Token], names: &mut NameContext) -> Result<(Instruction, usize), DecodeError> {
    if tokens.is_empty() { return Err(err("expected instruction, got end of tokens")); }
    match &tokens[0] {
        Token::Keyword(kw) => dispatch_total(kw, &tokens[1..], names),
        _ => Err(err("expected keyword for instruction")),
    }
}

pub fn parse_instructions(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < tokens.len() {
        if tokens[pos] == Token::RParen { break; }
        if tokens[pos] == Token::LParen {
            let (instrs, consumed) = crate::wat_parse_fold::parse_folded(&tokens[pos..], names)?;
            out.extend(instrs);
            pos += consumed;
            continue;
        }
        let (instr, consumed) = parse_instruction(&tokens[pos..], names)?;
        out.push(instr);
        pos += consumed;
    }
    Ok((out, pos))
}

fn mem_instr(kw: &str) -> Option<(fn(MemArg) -> Instruction, u32)> {
    use Instruction::*;
    let pair: (fn(MemArg) -> Instruction, u32) = match kw {
        "i32.load" => (I32Load, 2), "i64.load" => (I64Load, 3),
        "f32.load" => (F32Load, 2), "f64.load" => (F64Load, 3),
        "i32.load8_s"  => (I32Load8S, 0),  "i32.load8_u"  => (I32Load8U, 0),
        "i32.load16_s" => (I32Load16S, 1), "i32.load16_u" => (I32Load16U, 1),
        "i64.load8_s"  => (I64Load8S, 0),  "i64.load8_u"  => (I64Load8U, 0),
        "i64.load16_s" => (I64Load16S, 1), "i64.load16_u" => (I64Load16U, 1),
        "i64.load32_s" => (I64Load32S, 2), "i64.load32_u" => (I64Load32U, 2),
        "i32.store"   => (I32Store, 2),  "i64.store"   => (I64Store, 3),
        "f32.store"   => (F32Store, 2),  "f64.store"   => (F64Store, 3),
        "i32.store8"  => (I32Store8, 0), "i32.store16" => (I32Store16, 1),
        "i64.store8"  => (I64Store8, 0), "i64.store16" => (I64Store16, 1),
        "i64.store32" => (I64Store32, 2),
        _ => return None,
    };
    Some(pair)
}

fn parse_kv(s: &str) -> Option<(&str, u32)> {
    let idx = s.find('=')?;
    let val = s[idx + 1..].parse::<u32>().ok()?;
    Some((&s[..idx], val))
}

fn read_memarg(rest: &[Token], natural: u32) -> (MemArg, usize) {
    let (mut offset, mut align, mut eaten) = (0u32, natural, 0usize);
    for tok in rest.iter() {
        if let Token::Keyword(k) = tok {
            if let Some((key, val)) = parse_kv(k) {
                match key {
                    "offset" => { offset = val; eaten += 1; continue; }
                    "align"  => { align = val;  eaten += 1; continue; }
                    _ => {}
                }
            }
        }
        break;
    }
    (MemArg { align, offset }, eaten)
}

pub fn parse_block_type(rest: &[Token]) -> (BlockType, usize) {
    // (result <valtype>)
    if rest.len() >= 4 {
        if let (Token::LParen, Token::Keyword(k), Token::RParen) =
            (&rest[0], &rest[1], &rest[3])
        {
            if k == "result" {
                let vt = match &rest[2] {
                    Token::Keyword(v) => match v.as_str() {
                        "i32" => Some(ValueType::I32),
                        "i64" => Some(ValueType::I64),
                        "f32" => Some(ValueType::F32),
                        "f64" => Some(ValueType::F64),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(vt) = vt {
                    return (BlockType::Value(vt), 4);
                }
            }
        }
    }
    (BlockType::Empty, 0)
}

fn next_u32(rest: &[Token]) -> Result<u32, DecodeError> {
    match rest.first() {
        Some(Token::UnsignedInt(n)) => Ok(*n as u32),
        Some(Token::SignedInt(n)) => Ok(*n as u32),
        _ => Err(err("expected u32 index")),
    }
}

/// Public dispatch for folded expressions: returns (Instruction, tokens_consumed_from_rest)
/// where the count does NOT include the keyword itself.
pub fn dispatch_kw(kw: &str, rest: &[Token], names: &mut NameContext) -> Result<(Instruction, usize), DecodeError> {
    let (inst, total) = dispatch_total(kw, rest, names)?;
    Ok((inst, total - 1))
}

/// Internal dispatch: `kw` is the keyword text, `rest` is tokens after it.
/// Returns (Instruction, total_tokens_consumed) where total INCLUDES the keyword.
fn dispatch_total(kw: &str, rest: &[Token], names: &mut NameContext) -> Result<(Instruction, usize), DecodeError> {
    // A. simple keyword ops (numeric/cmp/conv)
    if let Some(inst) = keyword_to_instruction(kw) { return Ok((inst, 1)); }

    // E. memory load/store
    if let Some((ctor, nat)) = mem_instr(kw) {
        let (ma, extra) = read_memarg(rest, nat);
        return Ok((ctor(ma), 1 + extra));
    }

    // B. keyword + u32 index
    match kw {
        "br" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve_label(name)
                    .ok_or_else(|| err(&format!("unresolved label {}", name)))?;
                return Ok((Instruction::Br(idx), 2));
            }
            return Ok((Instruction::Br(next_u32(rest)?), 2));
        }
        "br_if" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve_label(name)
                    .ok_or_else(|| err(&format!("unresolved label {}", name)))?;
                return Ok((Instruction::BrIf(idx), 2));
            }
            return Ok((Instruction::BrIf(next_u32(rest)?), 2));
        }
        "call" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Funcs, name)
                    .ok_or_else(|| err(&format!("unresolved func {}", name)))?;
                return Ok((Instruction::Call(idx), 2));
            }
            return Ok((Instruction::Call(next_u32(rest)?), 2));
        }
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
                return Ok((Instruction::CallIndirect(idx), 5));
            }
            return Ok((Instruction::CallIndirect(next_u32(rest)?), 2));
        }
        "local.get" | "get_local" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Locals, name)
                    .ok_or_else(|| err(&format!("unresolved local {}", name)))?;
                return Ok((Instruction::GetLocal(idx), 2));
            }
            return Ok((Instruction::GetLocal(next_u32(rest)?), 2));
        }
        "local.set" | "set_local" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Locals, name)
                    .ok_or_else(|| err(&format!("unresolved local {}", name)))?;
                return Ok((Instruction::SetLocal(idx), 2));
            }
            return Ok((Instruction::SetLocal(next_u32(rest)?), 2));
        }
        "local.tee" | "tee_local" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Locals, name)
                    .ok_or_else(|| err(&format!("unresolved local {}", name)))?;
                return Ok((Instruction::TeeLocal(idx), 2));
            }
            return Ok((Instruction::TeeLocal(next_u32(rest)?), 2));
        }
        "global.get" | "get_global" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Globals, name)
                    .ok_or_else(|| err(&format!("unresolved global {}", name)))?;
                return Ok((Instruction::GetGlobal(idx), 2));
            }
            return Ok((Instruction::GetGlobal(next_u32(rest)?), 2));
        }
        "global.set" | "set_global" => {
            if let Some(Token::Id(name)) = rest.first() {
                let idx = names.resolve(Namespace::Globals, name)
                    .ok_or_else(|| err(&format!("unresolved global {}", name)))?;
                return Ok((Instruction::SetGlobal(idx), 2));
            }
            return Ok((Instruction::SetGlobal(next_u32(rest)?), 2));
        }
        _ => {}
    }

    // C. br_table
    if kw == "br_table" {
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
        return Ok((Instruction::BrTable { targets: vals, default }, 1 + eaten));
    }

    // D. constants
    match kw {
        "i32.const" => {
            let v = match rest.first() {
                Some(Token::UnsignedInt(n)) => *n as i32,
                Some(Token::SignedInt(n))   => *n as i32,
                _ => return Err(err("i32.const expects integer")),
            };
            return Ok((Instruction::I32Const(v), 2));
        }
        "i64.const" => {
            let v = match rest.first() {
                Some(Token::UnsignedInt(n)) => *n as i64,
                Some(Token::SignedInt(n))   => *n as i64,
                _ => return Err(err("i64.const expects integer")),
            };
            return Ok((Instruction::I64Const(v), 2));
        }
        "f32.const" => { let (f, c) = parse_f32(rest)?; return Ok((Instruction::F32Const(f), 1 + c)); }
        "f64.const" => { let (f, c) = parse_f64(rest)?; return Ok((Instruction::F64Const(f), 1 + c)); }
        _ => {}
    }

    // F. block/loop/if/else/end
    match kw {
        "block" => {
            let mut skip = 0;
            let label = if let Some(Token::Id(name)) = rest.first() {
                skip = 1;
                Some(name.as_str())
            } else { None };
            names.push_label(label);
            let (bt, c) = parse_block_type(&rest[skip..]);
            return Ok((Instruction::Block(bt), 1 + skip + c));
        }
        "loop" => {
            let mut skip = 0;
            let label = if let Some(Token::Id(name)) = rest.first() {
                skip = 1;
                Some(name.as_str())
            } else { None };
            names.push_label(label);
            let (bt, c) = parse_block_type(&rest[skip..]);
            return Ok((Instruction::Loop(bt), 1 + skip + c));
        }
        "if" => {
            let mut skip = 0;
            let label = if let Some(Token::Id(name)) = rest.first() {
                skip = 1;
                Some(name.as_str())
            } else { None };
            names.push_label(label);
            let (bt, c) = parse_block_type(&rest[skip..]);
            return Ok((Instruction::If(bt), 1 + skip + c));
        }
        "else"  => return Ok((Instruction::Else, 1)),
        "end"   => { names.pop_label(); return Ok((Instruction::End, 1)); }
        _ => {}
    }

    Err(DecodeError::Other(format!("unknown instruction: {}", kw)))
}

fn parse_f32(rest: &[Token]) -> Result<(f32, usize), DecodeError> {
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

fn parse_f64(rest: &[Token]) -> Result<(f64, usize), DecodeError> {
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
