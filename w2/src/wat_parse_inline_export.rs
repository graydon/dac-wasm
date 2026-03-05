//! Helper for parsing WAT inline export abbreviations.
//!
//! `(func (export "name") ...)` desugars to a separate export entry.

use crate::decode_export::ExportEntry;
use crate::error::DecodeError;
use crate::module::Module;
use crate::types::ExternalKind;
use crate::wat_lexer::Token;

fn err(msg: &str) -> DecodeError {
    DecodeError::Other(msg.into())
}

/// Parse zero or more `(export "name")` abbreviations starting at `pos`.
/// Returns `(export_names, new_position)`.
pub fn parse_inline_exports(
    tokens: &[Token],
    mut pos: usize,
) -> Result<(Vec<String>, usize), DecodeError> {
    let mut names = Vec::new();
    while matches!(
        (tokens.get(pos), tokens.get(pos + 1)),
        (Some(Token::LParen), Some(Token::Keyword(k))) if k == "export"
    ) {
        pos += 2; // skip `(` `export`
        match tokens.get(pos) {
            Some(Token::Str(b)) => {
                names.push(
                    String::from_utf8(b.clone())
                        .map_err(|_| err("bad utf8 in inline export"))?,
                );
                pos += 1;
            }
            _ => return Err(err("expected string after inline export")),
        }
        match tokens.get(pos) {
            Some(Token::RParen) => pos += 1,
            _ => return Err(err("expected ')' closing inline export")),
        }
    }
    Ok((names, pos))
}

/// Push export entries for all collected inline export names.
pub fn push_inline_exports(
    module: &mut Module,
    names: &[String],
    kind: ExternalKind,
    index: u32,
) {
    for name in names {
        module.exports.push(ExportEntry {
            name: name.clone(),
            kind,
            index,
        });
    }
}
