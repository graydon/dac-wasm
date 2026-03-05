use crate::error::DecodeError;
use crate::instruction::Instruction;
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
    if let Some(result) = crate::wat_parse_instr_aux::parse_const_instr(kw, tokens)? {
        return Ok(result);
    }

    // Memory load/store
    if let Some(result) = crate::wat_parse_instr_aux::parse_mem_instr(kw, tokens) {
        return Ok(result);
    }

    // Variable access, call, br (including call_indirect with type)
    if let Some(result) = crate::wat_parse_instr_aux::parse_var_instr(kw, tokens, names)? {
        return Ok(result);
    }

    // br_table
    if kw == "br_table" {
        return crate::wat_parse_instr_aux::parse_br_table_instr(tokens, names);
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
