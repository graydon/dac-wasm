//! WAT folded s-expression support.
//!
//! Converts folded forms like `(i32.add (i32.const 1) (i32.const 2))`
//! into flat instruction sequences: `[I32Const(1), I32Const(2), I32Add]`.

use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::wat_lexer::Token;
use crate::wat_names::NameContext;
use crate::wat_parse_instr::{parse_block_type, parse_instruction, parse_instructions};

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

/// Parse a folded s-expression. `tokens[0]` must be `LParen`.
/// Returns flattened instructions and total tokens consumed (including parens).
pub fn parse_folded(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    debug_assert!(matches!(tokens.get(0), Some(Token::LParen)));

    let kw = match tokens.get(1) {
        Some(Token::Keyword(k)) => k.clone(),
        _ => return Err(err("expected keyword after '('")),
    };

    match kw.as_str() {
        "block" | "loop" => parse_folded_block(tokens, &kw, names),
        "if" => parse_folded_if(tokens, names),
        _ => parse_folded_plain(tokens, names),
    }
}

/// `(block (result vt)? body...)` → Block(bt), body..., End
/// `(loop  (result vt)? body...)` → Loop(bt),  body..., End
fn parse_folded_block(tokens: &[Token], kw: &str, names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut pos = 2; // skip LParen + keyword
    let label = if let Some(Token::Id(name)) = tokens.get(pos) {
        pos += 1;
        Some(name.as_str())
    } else {
        None
    };
    names.push_label(label);
    let (bt, bt_n) = parse_block_type(&tokens[pos..]);
    pos += bt_n;

    let head = if kw == "block" {
        Instruction::Block(bt)
    } else {
        Instruction::Loop(bt)
    };

    let (body, body_n) = parse_instructions(&tokens[pos..], names)?;
    pos += body_n;

    names.pop_label();

    if !matches!(tokens.get(pos), Some(Token::RParen)) {
        return Err(err("expected ')' to close block/loop"));
    }
    pos += 1;

    let mut out = Vec::with_capacity(2 + body.len());
    out.push(head);
    out.extend(body);
    out.push(Instruction::End);
    Ok((out, pos))
}

/// `(if (result vt)? cond (then ...) (else ...)?)` →
///   cond_instrs, If(bt), then_instrs, Else, else_instrs, End
fn parse_folded_if(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let mut pos = 2; // skip LParen + "if"
    let label = if let Some(Token::Id(name)) = tokens.get(pos) {
        pos += 1;
        Some(name.as_str())
    } else {
        None
    };
    names.push_label(label);
    let (bt, bt_n) = parse_block_type(&tokens[pos..]);
    pos += bt_n;

    // ---- condition: instructions until we see (then or (else or RParen ----
    let mut cond = Vec::new();
    while pos < tokens.len() {
        if is_then_or_else(tokens, pos) || matches!(tokens.get(pos), Some(Token::RParen)) {
            break;
        }
        if matches!(tokens.get(pos), Some(Token::LParen)) {
            let (sub, n) = parse_folded(&tokens[pos..], names)?;
            cond.extend(sub);
            pos += n;
        } else if matches!(tokens.get(pos), Some(Token::Keyword(_))) {
            let (instr, n) = parse_instruction(&tokens[pos..], names)?;
            cond.push(instr);
            pos += n;
        } else {
            break;
        }
    }

    // ---- (then instrs...) ----
    let mut then_body = Vec::new();
    if matches!(
        (tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "then"
    ) {
        pos += 2; // skip LParen + "then"
        let (body, n) = parse_instructions(&tokens[pos..], names)?;
        then_body = body;
        pos += n;
        expect_rparen(tokens, &mut pos, "then")?;
    }

    // ---- (else instrs...)? ----
    let mut else_body = Vec::new();
    let has_else = if matches!(
        (tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "else"
    ) {
        pos += 2; // skip LParen + "else"
        let (body, n) = parse_instructions(&tokens[pos..], names)?;
        else_body = body;
        pos += n;
        expect_rparen(tokens, &mut pos, "else")?;
        true
    } else {
        false
    };

    // ---- closing RParen for the whole (if ...) ----
    if !matches!(tokens.get(pos), Some(Token::RParen)) {
        return Err(err("expected ')' to close if"));
    }
    pos += 1;

    names.pop_label();

    let mut out = cond;
    out.push(Instruction::If(bt));
    out.extend(then_body);
    if has_else {
        out.push(Instruction::Else);
        out.extend(else_body);
    }
    out.push(Instruction::End);
    Ok((out, pos))
}

/// Generic folded form: `(op immediate* folded_sub*)` →
///   sub1_instrs..., sub2_instrs..., op_instr
fn parse_folded_plain(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    // Parse the head instruction (keyword + any immediates) starting at tokens[1]
    let (instr, instr_n) = parse_instruction(&tokens[1..], names)?;
    let mut pos = 1 + instr_n;

    // Collect flattened sub-expressions
    let mut subs = Vec::new();
    while pos < tokens.len() {
        if !matches!(tokens.get(pos), Some(Token::LParen)) {
            break;
        }
        let (sub, n) = parse_folded(&tokens[pos..], names)?;
        subs.extend(sub);
        pos += n;
    }

    if !matches!(tokens.get(pos), Some(Token::RParen)) {
        return Err(err("expected ')' to close folded expression"));
    }
    pos += 1;

    subs.push(instr);
    Ok((subs, pos))
}

// ---- helpers ----

fn is_then_or_else(tokens: &[Token], pos: usize) -> bool {
    matches!(
        (tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "then" || k == "else"
    )
}

fn expect_rparen(tokens: &[Token], pos: &mut usize, ctx: &str) -> Result<(), DecodeError> {
    if !matches!(tokens.get(*pos), Some(Token::RParen)) {
        return Err(err(&format!("expected ')' to close {}", ctx)));
    }
    *pos += 1;
    Ok(())
}
