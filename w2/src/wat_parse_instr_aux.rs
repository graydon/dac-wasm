//! Auxiliary instruction parsing helpers — block types, memory args, memory ops.

use crate::instruction::{Instruction, MemArg};
use crate::types::{BlockType, ValueType};
use crate::wat_lexer::Token;

pub fn parse_block_type(tokens: &[Token]) -> (BlockType, usize) {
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

pub(crate) fn natural_align(kw: &str) -> u32 {
    match kw {
        "i32.load" | "i32.store" | "f32.load" | "f32.store" | "i64.load32_s"
        | "i64.load32_u" | "i64.store32" => 2,
        "i64.load" | "i64.store" | "f64.load" | "f64.store" => 3,
        "i32.load16_s" | "i32.load16_u" | "i32.store16" | "i64.load16_s" | "i64.load16_u"
        | "i64.store16" => 1,
        _ => 0, // 8-bit loads/stores
    }
}

pub(crate) fn parse_memarg(tokens: &[Token], nat: u32) -> (MemArg, usize) {
    let (mut offset, mut align, mut pos) = (0u32, nat, 0usize);
    while let Some(Token::Keyword(k)) = tokens.get(pos) {
        if let Some(r) = k.strip_prefix("offset=") { offset = r.parse().unwrap_or(0); pos += 1; }
        else if let Some(r) = k.strip_prefix("align=") { align = r.parse().unwrap_or(nat); pos += 1; }
        else { break; }
    }
    (MemArg { align, offset }, pos)
}

pub(crate) fn mem_op(kw: &str) -> Option<fn(MemArg) -> Instruction> {
    use Instruction::*;
    let f: fn(MemArg) -> Instruction = match kw {
        "i32.load" => I32Load, "i64.load" => I64Load,
        "f32.load" => F32Load, "f64.load" => F64Load,
        "i32.load8_s" => I32Load8S,  "i32.load8_u" => I32Load8U,
        "i32.load16_s" => I32Load16S, "i32.load16_u" => I32Load16U,
        "i64.load8_s" => I64Load8S,  "i64.load8_u" => I64Load8U,
        "i64.load16_s" => I64Load16S, "i64.load16_u" => I64Load16U,
        "i64.load32_s" => I64Load32S, "i64.load32_u" => I64Load32U,
        "i32.store" => I32Store, "i64.store" => I64Store,
        "f32.store" => F32Store, "f64.store" => F64Store,
        "i32.store8" => I32Store8,  "i32.store16" => I32Store16,
        "i64.store8" => I64Store8,  "i64.store16" => I64Store16,
        "i64.store32" => I64Store32,
        _ => return None,
    };
    Some(f)
}
