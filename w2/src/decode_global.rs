use crate::binary::BinaryReader;
use crate::decode_import::decode_global_type;
use crate::decode_init_expr::{decode_init_expr, InitExpr};
use crate::error::DecodeError;
use crate::types::GlobalType;

/// A global variable entry: its type descriptor and initializer expression.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalEntry {
    pub global_type: GlobalType,
    pub init: InitExpr,
}

/// Decode the global section payload into a vector of global entries.
///
/// Format: count (varuint32), then `count` entries each consisting of
/// a global_type followed by an init_expr.
pub fn decode_global_section(data: &[u8]) -> Result<Vec<GlobalEntry>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut entries = Vec::with_capacity(count);

    for _ in 0..count {
        let global_type = decode_global_type(&mut reader)?;
        let init = decode_init_expr(&mut reader)?;
        entries.push(GlobalEntry { global_type, init });
    }

    Ok(entries)
}
