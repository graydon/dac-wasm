use crate::error::DecodeError;
use crate::instruction::{Instruction, MemArg};
use crate::types::{BlockType, ValueType};
use crate::wat_lexer::Token;
use crate::wat_names::NameContext;
use crate::wat_parse_instr_num::keyword_to_instruction;
use crate::wat_parse_instr_aux;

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

    // B. memory load/store
    if let Some((ctor, nat)) = mem_instr(kw) {
        let (ma, extra) = read_memarg(rest, nat);
        return Ok((ctor(ma), 1 + extra));
    }

    // C. keyword + index ops (br, call, local.get, etc.)
    if let Some(result) = wat_parse_instr_aux::dispatch_index(kw, rest, names)? {
        return Ok(result);
    }

    // D. br_table
    if kw == "br_table" {
        return wat_parse_instr_aux::dispatch_br_table(rest, names);
    }

    // E. constants
    if let Some(result) = wat_parse_instr_aux::dispatch_const(kw, rest)? {
        return Ok(result);
    }

    // F. block/loop/if/else/end
    if let Some(result) = wat_parse_instr_aux::dispatch_block(kw, rest, names)? {
        return Ok(result);
    }

    Err(DecodeError::Other(format!("unknown instruction: {}", kw)))
}
