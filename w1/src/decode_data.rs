use crate::binary::BinaryReader;
use crate::decode_init_expr::{decode_init_expr, InitExpr};
use crate::error::DecodeError;

/// A single data segment in the data section.
#[derive(Debug, Clone, PartialEq)]
pub struct DataSegment {
    pub memory_index: u32,
    pub offset: InitExpr,
    pub data: Vec<u8>,
}

/// Decodes the data section payload into a vector of data segments.
///
/// Each entry consists of a memory index (varuint32), an offset initializer
/// expression, a byte size (varuint32), and that many raw data bytes.
pub fn decode_data_section(data: &[u8]) -> Result<Vec<DataSegment>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()?;
    let mut segments = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let memory_index = reader.read_varuint32()?;
        let offset = decode_init_expr(&mut reader)?;
        let size = reader.read_varuint32()?;
        let bytes = reader.read_bytes(size as usize)?;
        segments.push(DataSegment {
            memory_index,
            offset,
            data: bytes.to_vec(),
        });
    }

    Ok(segments)
}
