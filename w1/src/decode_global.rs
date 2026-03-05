use crate::binary::BinaryReader;
use crate::decode_import::decode_global_type;
use crate::decode_init_expr::{decode_init_expr, InitExpr};
use crate::error::DecodeError;
use crate::types::GlobalType;

/// A single entry in the global section.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalEntry {
    pub global_type: GlobalType,
    pub init: InitExpr,
}

/// Decodes a complete global section payload into a vector of `GlobalEntry`.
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
