use crate::error::DecodeError;
use crate::instruction::{Instruction, MemArg};
use crate::types::{BlockType, ValueType};
use crate::wat_lexer::Token;
use crate::wat_names::{NameContext, Namespace};
use crate::wat_parse_instr_num::keyword_to_instruction;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.to_string())
}

pub(crate) fn parse_block_type(tokens: &[Token]) -> (BlockType, usize) {
    // (result <valtype>)
    if tokens.len() >= 4 {
        if let (Token::LParen, Token::Keyword(k), Token::RParen) =
            (&tokens[0], &tokens[1], &tokens[3])
        {
            if k == "result" {
                let vt = match &tokens[2] {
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

/// Default natural alignment (log2) for memory ops.
fn default_align(kw: &str) -> u32 {
    match kw {
        "i32.load" | "i32.store" | "f32.load" | "f32.store" | "i64.load32_s"
        | "i64.load32_u" | "i64.store32" => 2,
        "i64.load" | "i64.store" | "f64.load" | "f64.store" => 3,
        "i32.load16_s" | "i32.load16_u" | "i32.store16" | "i64.load16_s" | "i64.load16_u"
        | "i64.store16" => 1,
        _ => 0, // 8-bit loads/stores
    }
}

fn is_mem_op(kw: &str) -> bool {
    matches!(
        kw,
        "i32.load" | "i64.load" | "f32.load" | "f64.load"
            | "i32.load8_s" | "i32.load8_u" | "i32.load16_s" | "i32.load16_u"
            | "i64.load8_s" | "i64.load8_u" | "i64.load16_s" | "i64.load16_u"
            | "i64.load32_s" | "i64.load32_u"
            | "i32.store" | "i64.store" | "f32.store" | "f64.store"
            | "i32.store8" | "i32.store16"
            | "i64.store8" | "i64.store16" | "i64.store32"
    )
}

fn mem_op(kw: &str, ma: MemArg) -> Instruction {
    use Instruction::*;
    match kw {
        "i32.load" => I32Load(ma), "i64.load" => I64Load(ma),
        "f32.load" => F32Load(ma), "f64.load" => F64Load(ma),
        "i32.load8_s" => I32Load8S(ma), "i32.load8_u" => I32Load8U(ma),
        "i32.load16_s" => I32Load16S(ma), "i32.load16_u" => I32Load16U(ma),
        "i64.load8_s" => I64Load8S(ma), "i64.load8_u" => I64Load8U(ma),
        "i64.load16_s" => I64Load16S(ma), "i64.load16_u" => I64Load16U(ma),
        "i64.load32_s" => I64Load32S(ma), "i64.load32_u" => I64Load32U(ma),
        "i32.store" => I32Store(ma), "i64.store" => I64Store(ma),
        "f32.store" => F32Store(ma), "f64.store" => F64Store(ma),
        "i32.store8" => I32Store8(ma), "i32.store16" => I32Store16(ma),
        "i64.store8" => I64Store8(ma), "i64.store16" => I64Store16(ma),
        "i64.store32" => I64Store32(ma),
        _ => unreachable!(),
    }
}

fn parse_memarg(tokens: &[Token], kw: &str) -> (MemArg, usize) {
    let mut offset = 0u32;
    let mut align = default_align(kw);
    let mut consumed = 0usize;
    for tok in tokens {
        if let Token::Keyword(k) = tok {
            if let Some(rest) = k.strip_prefix("offset=") {
                if let Ok(n) = rest.parse::<u32>() {
                    offset = n;
                    consumed += 1;
                    continue;
                }
            }
            if let Some(rest) = k.strip_prefix("align=") {
                if let Ok(n) = rest.parse::<u32>() {
                    align = n;
                    consumed += 1;
                    continue;
                }
            }
        }
        break;
    }
    (MemArg { align, offset }, consumed)
}

/// Parse a single instruction from the start of `tokens`.
/// Returns the instruction and number of tokens consumed.
pub fn parse_instruction(tokens: &[Token], names: &mut NameContext) -> Result<(Instruction, usize), DecodeError> {
    let kw = match tokens.first() {
        Some(Token::Keyword(k)) => k.as_str(),
        _ => return Err(err("expected instruction keyword")),
    };

    // Block instructions
    match kw {
        "block" | "loop" | "if" => {
            let (label, skip_label) = if let Some(Token::Id(id)) = tokens.get(1) {
                (Some(id.clone()), 1)
            } else {
                (None, 0)
            };
            names.push_label(label.as_deref());
            let (bt, bt_n) = parse_block_type(&tokens[1 + skip_label..]);
            let instr = match kw {
                "block" => Instruction::Block(bt),
                "loop" => Instruction::Loop(bt),
                _ => Instruction::If(bt),
            };
            return Ok((instr, 1 + skip_label + bt_n));
        }
        "else" => return Ok((Instruction::Else, 1)),
        "end" => {
            names.pop_label();
            return Ok((Instruction::End, 1));
        }
        _ => {}
    }

    // Constants
    match kw {
        "i32.const" => {
            let v = match tokens.get(1) {
                Some(Token::UnsignedInt(n)) => *n as i32,
                Some(Token::SignedInt(n)) => *n as i32,
                _ => return Err(err("i32.const: expected integer")),
            };
            return Ok((Instruction::I32Const(v), 2));
        }
        "i64.const" => {
            let v = match tokens.get(1) {
                Some(Token::UnsignedInt(n)) => *n as i64,
                Some(Token::SignedInt(n)) => *n as i64,
                _ => return Err(err("i64.const: expected integer")),
            };
            return Ok((Instruction::I64Const(v), 2));
        }
        "f32.const" => {
            let v: f32 = match tokens.get(1) {
                Some(Token::Float(f)) => *f as f32,
                Some(Token::UnsignedInt(n)) => *n as f32,
                Some(Token::SignedInt(n)) => *n as f32,
                Some(Token::Inf(neg)) => if *neg { f32::NEG_INFINITY } else { f32::INFINITY },
                Some(Token::Nan) => f32::NAN,
                Some(Token::NanPayload(p)) => f32::from_bits(0x7f800000 | *p as u32),
                _ => return Err(err("f32.const: expected number")),
            };
            return Ok((Instruction::F32Const(v), 2));
        }
        "f64.const" => {
            let v: f64 = match tokens.get(1) {
                Some(Token::Float(f)) => *f,
                Some(Token::UnsignedInt(n)) => *n as f64,
                Some(Token::SignedInt(n)) => *n as f64,
                Some(Token::Inf(neg)) => if *neg { f64::NEG_INFINITY } else { f64::INFINITY },
                Some(Token::Nan) => f64::NAN,
                Some(Token::NanPayload(p)) => f64::from_bits(0x7ff0000000000000 | *p),
                _ => return Err(err("f64.const: expected number")),
            };
            return Ok((Instruction::F64Const(v), 2));
        }
        _ => {}
    }

    // Memory load/store
    if is_mem_op(kw) {
        let (ma, extra) = parse_memarg(&tokens[1..], kw);
        return Ok((mem_op(kw, ma), 1 + extra));
    }

    // call_indirect with (type N) syntax
    if kw == "call_indirect" {
        if matches!((tokens.get(1), tokens.get(2)),
            (Some(Token::LParen), Some(Token::Keyword(k))) if k == "type")
        {
            let idx = match tokens.get(3) {
                Some(Token::UnsignedInt(n)) => *n as u32,
                Some(Token::Id(id)) => names.resolve(Namespace::Type, id)
                    .ok_or_else(|| err(&format!("unresolved type name: {id}")))?,
                _ => return Err(err("expected type index in call_indirect")),
            };
            // consume: call_indirect ( type N ) = 5 tokens
            return Ok((Instruction::CallIndirect(idx), 5));
        }
    }

    // Keyword + u32 index
    match kw {
        "br" | "br_if" | "call" | "call_indirect"
        | "local.get" | "get_local" | "local.set" | "set_local" | "local.tee" | "tee_local"
        | "global.get" | "get_global" | "global.set" | "set_global" => {
            let idx = match tokens.get(1) {
                Some(Token::UnsignedInt(n)) => *n as u32,
                Some(Token::Id(id)) => {
                    match kw {
                        "br" | "br_if" => {
                            names.resolve_label(id)
                                .ok_or_else(|| err(&format!("unresolved label: {id}")))?
                        }
                        _ => {
                            let ns = match kw {
                                "call" => Namespace::Func,
                                "local.get" | "get_local" | "local.set" | "set_local"
                                | "local.tee" | "tee_local" => Namespace::Local,
                                "global.get" | "get_global" | "global.set" | "set_global" => Namespace::Global,
                                _ => Namespace::Func,
                            };
                            names.resolve(ns, id)
                                .ok_or_else(|| err(&format!("unresolved name: {id}")))?
                        }
                    }
                }
                _ => return Err(err("expected u32 index or $name after instruction")),
            };
            let instr = match kw {
                "br" => Instruction::Br(idx),
                "br_if" => Instruction::BrIf(idx),
                "call" => Instruction::Call(idx),
                "call_indirect" => Instruction::CallIndirect(idx),
                "local.get" | "get_local" => Instruction::GetLocal(idx),
                "local.set" | "set_local" => Instruction::SetLocal(idx),
                "local.tee" | "tee_local" => Instruction::TeeLocal(idx),
                "global.get" | "get_global" => Instruction::GetGlobal(idx),
                "global.set" | "set_global" => Instruction::SetGlobal(idx),
                _ => unreachable!(),
            };
            return Ok((instr, 2));
        }
        _ => {}
    }

    // br_table
    if kw == "br_table" {
        let mut vals = Vec::new();
        let mut pos = 1;
        loop {
            match tokens.get(pos) {
                Some(Token::UnsignedInt(n)) => {
                    vals.push(*n as u32);
                    pos += 1;
                }
                Some(Token::Id(id)) => {
                    let idx = names.resolve_label(id)
                        .ok_or_else(|| err(&format!("unresolved label: {id}")))?;
                    vals.push(idx);
                    pos += 1;
                }
                _ => break,
            }
        }
        if vals.is_empty() {
            return Err(err("br_table: expected at least one label"));
        }
        let default = vals.pop().unwrap();
        return Ok((Instruction::BrTable { targets: vals, default }, pos));
    }

    // Simple keyword-only ops
    if let Some(instr) = keyword_to_instruction(kw) {
        return Ok((instr, 1));
    }

    Err(err(&format!("unknown instruction: {}", kw)))
}

/// Parse as many instructions as possible from `tokens`.
/// Stops at end-of-slice or a non-instruction token (e.g. RParen).
/// Handles both flat instructions and folded s-expressions.
pub fn parse_instructions(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    use crate::wat_parse_fold::parse_folded;
    let mut result = Vec::new();
    let mut pos = 0;
    while pos < tokens.len() {
        match tokens.get(pos) {
            Some(Token::Keyword(_)) => {
                let (instr, n) = parse_instruction(&tokens[pos..], names)?;
                result.push(instr);
                pos += n;
            }
            Some(Token::LParen) => {
                let (instrs, n) = parse_folded(&tokens[pos..], names)?;
                result.extend(instrs);
                pos += n;
            }
            _ => break,
        }
    }
    Ok((result, pos))
}
