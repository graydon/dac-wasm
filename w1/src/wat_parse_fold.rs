use crate::error::DecodeError;
use crate::instruction::Instruction;
use crate::wat_lexer::Token;
use crate::wat_names::NameContext;
use crate::wat_parse_instr::{parse_block_type, parse_instruction, parse_instructions};

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.to_string())
}

fn expect_rparen(tokens: &[Token], pos: usize) -> Result<(), DecodeError> {
    match tokens.get(pos) {
        Some(Token::RParen) => Ok(()),
        _ => Err(err("expected ')'")),
    }
}

/// Parse one folded s-expression `(op ...)`.
/// `tokens[0]` must be `LParen`.
pub(crate) fn parse_folded(tokens: &[Token], names: &mut NameContext) -> Result<(Vec<Instruction>, usize), DecodeError> {
    let kw = match tokens.get(1) {
        Some(Token::Keyword(k)) => k.clone(),
        _ => return Err(err("expected keyword after '('")),
    };
    let mut pos = 2;

    match kw.as_str() {
        "block" | "loop" => {
            let label = if let Some(Token::Id(id)) = tokens.get(pos) {
                let name = id.clone();
                pos += 1;
                Some(name)
            } else {
                None
            };
            names.push_label(label.as_deref());
            let (bt, bn) = parse_block_type(&tokens[pos..]);
            pos += bn;
            let (body, body_n) = parse_instructions(&tokens[pos..], names)?;
            pos += body_n;
            expect_rparen(tokens, pos)?;
            pos += 1;
            names.pop_label();
            let hdr = if kw == "block" {
                Instruction::Block(bt)
            } else {
                Instruction::Loop(bt)
            };
            let mut out = vec![hdr];
            out.extend(body);
            out.push(Instruction::End);
            Ok((out, pos))
        }
        "if" => {
            let label = if let Some(Token::Id(id)) = tokens.get(pos) {
                let name = id.clone();
                pos += 1;
                Some(name)
            } else {
                None
            };
            names.push_label(label.as_deref());
            let (bt, bn) = parse_block_type(&tokens[pos..]);
            pos += bn;
            // condition: folded sub-expressions before (then ...)
            let mut cond = Vec::new();
            while matches!(tokens.get(pos), Some(Token::LParen)) {
                if matches!(tokens.get(pos + 1), Some(Token::Keyword(k)) if k == "then" || k == "else")
                {
                    break;
                }
                let (c, cn) = parse_folded(&tokens[pos..], names)?;
                cond.extend(c);
                pos += cn;
            }
            // (then instrs...)
            let mut then_body = Vec::new();
            if matches!(
                (tokens.get(pos), tokens.get(pos + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "then"
            ) {
                pos += 2;
                let (body, bn2) = parse_instructions(&tokens[pos..], names)?;
                then_body = body;
                pos += bn2;
                expect_rparen(tokens, pos)?;
                pos += 1;
            }
            // optional (else instrs...)
            let mut else_body = Vec::new();
            if matches!(
                (tokens.get(pos), tokens.get(pos + 1)),
                (Some(Token::LParen), Some(Token::Keyword(k))) if k == "else"
            ) {
                pos += 2;
                let (body, bn2) = parse_instructions(&tokens[pos..], names)?;
                else_body = body;
                pos += bn2;
                expect_rparen(tokens, pos)?;
                pos += 1;
            }
            expect_rparen(tokens, pos)?;
            pos += 1;
            names.pop_label();
            let mut out = cond;
            out.push(Instruction::If(bt));
            out.extend(then_body);
            if !else_body.is_empty() {
                out.push(Instruction::Else);
                out.extend(else_body);
            }
            out.push(Instruction::End);
            Ok((out, pos))
        }
        _ => {
            // Generic: (op immediates... sub_exprs...)
            let (instr, in_n) = parse_instruction(&tokens[1..], names)?;
            pos = 1 + in_n;
            let mut sub = Vec::new();
            while matches!(tokens.get(pos), Some(Token::LParen)) {
                let (s, sn) = parse_folded(&tokens[pos..], names)?;
                sub.extend(s);
                pos += sn;
            }
            expect_rparen(tokens, pos)?;
            pos += 1;
            sub.push(instr);
            Ok((sub, pos))
        }
    }
}
