use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::types::BlockType;
use crate::wat_lexer::Token;
use crate::wat_names::NameContext;
use crate::wat_parse_instr::{dispatch_kw, parse_block_type, parse_instructions};

fn err(msg: &str) -> DecodeError { DecodeError::Other(msg.into()) }

/// Parse a folded s-expression starting at `tokens[0]` which must be LParen.
/// Returns (flattened instructions, tokens consumed including the outer parens).
pub fn parse_folded(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    debug_assert!(matches!(tokens.first(), Some(Token::LParen)));
    if tokens.len() < 3 {
        return Err(err("incomplete folded expression"));
    }
    let kw = match &tokens[1] {
        Token::Keyword(k) => k.clone(),
        _ => return Err(err("expected keyword after '('")),
    };
    let inner = &tokens[2..]; // after LParen + keyword
    match kw.as_str() {
        "block" => parse_folded_block(inner, false, names),
        "loop"  => parse_folded_block(inner, true, names),
        "if"    => parse_folded_if(inner, names),
        _       => parse_folded_plain(&kw, inner, names),
    }
}

/// Generic folded: `(op arg_tokens... sub_exprs... )`
/// Dispatch the keyword to get the head instruction (may consume immediate tokens),
/// then recursively flatten any remaining sub-expressions, and append head last.
fn parse_folded_plain(kw: &str, inner: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    // First, dispatch keyword + its immediate arguments (indexes, constants, memargs)
    let (head_instr, head_extra) = dispatch_kw(kw, inner, names)?;
    // head_extra = number of tokens consumed from `inner` for immediates
    let mut pos = head_extra;
    let mut out = Vec::new();
    // Now parse any sub-expressions (folded children) before the closing RParen
    while pos < inner.len() && inner[pos] != Token::RParen {
        if inner[pos] == Token::LParen {
            let (sub, consumed) = parse_folded(&inner[pos..], names)?;
            out.extend(sub);
            pos += consumed;
        } else {
            break;
        }
    }
    // Expect closing RParen
    if pos >= inner.len() || inner[pos] != Token::RParen {
        return Err(err("expected ')' closing folded expression"));
    }
    pos += 1; // consume RParen
    out.push(head_instr);
    // total tokens = LParen + keyword + pos
    Ok((out, 2 + pos))
}

/// `(block (result vt)? body...) ` → Block(bt), body_instrs..., End
/// `(loop  (result vt)? body...) ` → Loop(bt),  body_instrs..., End
fn parse_folded_block(inner: &[Token], is_loop: bool, names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut pos = 0;
    // Optional label $id
    let label = if let Some(Token::Id(name)) = inner.first() {
        pos += 1;
        Some(name.as_str())
    } else { None };
    names.push_label(label);
    let (bt, btc) = parse_block_type(&inner[pos..]);
    pos += btc;
    let head = if is_loop { Instruction::Loop(bt) } else { Instruction::Block(bt) };
    let mut out = vec![head];
    // Parse body instructions (can be flat or folded)
    let (body, consumed) = parse_instructions(&inner[pos..], names)?;
    pos += consumed;
    out.extend(body);
    out.push(Instruction::End);
    names.pop_label();
    // Expect closing RParen
    if pos >= inner.len() || inner[pos] != Token::RParen {
        return Err(err("expected ')' closing block/loop"));
    }
    pos += 1;
    Ok((out, 2 + pos))
}

/// `(if (result vt)? <folded_cond> (then body...) (else body...)? )`
fn parse_folded_if(inner: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut pos = 0;
    // Optional label $id
    let label = if let Some(Token::Id(name)) = inner.first() {
        pos += 1;
        Some(name.as_str())
    } else { None };
    names.push_label(label);
    let (bt, btc) = parse_block_type(&inner[pos..]);
    pos += btc;

    let mut out = Vec::new();

    // Parse folded condition expressions (sub-expressions before `then`)
    while pos < inner.len() && inner[pos] == Token::LParen {
        // Peek: is this (then ...) or (else ...)?
        if let Some(Token::Keyword(k)) = inner.get(pos + 1) {
            if k == "then" || k == "else" { break; }
        }
        let (sub, consumed) = parse_folded(&inner[pos..], names)?;
        out.extend(sub);
        pos += consumed;
    }

    out.push(Instruction::If(bt));

    // Parse (then ...)
    if matches!((inner.get(pos), inner.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "then")
    {
        pos += 2; // skip LParen + "then"
        let (then_body, tc) = parse_instructions(&inner[pos..], names)?;
        pos += tc;
        out.extend(then_body);
        // consume RParen of (then ...)
        if pos >= inner.len() || inner[pos] != Token::RParen {
            return Err(err("expected ')' closing then"));
        }
        pos += 1;
    }

    // Parse optional (else ...)
    if matches!((inner.get(pos), inner.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "else")
    {
        out.push(Instruction::Else);
        pos += 2; // skip LParen + "else"
        let (else_body, ec) = parse_instructions(&inner[pos..], names)?;
        pos += ec;
        out.extend(else_body);
        // consume RParen of (else ...)
        if pos >= inner.len() || inner[pos] != Token::RParen {
            return Err(err("expected ')' closing else"));
        }
        pos += 1;
    }

    out.push(Instruction::End);
    names.pop_label();

    // Expect closing RParen of (if ...)
    if pos >= inner.len() || inner[pos] != Token::RParen {
        return Err(err("expected ')' closing if"));
    }
    pos += 1;
    Ok((out, 2 + pos))
}
