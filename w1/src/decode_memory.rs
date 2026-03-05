use crate::binary::BinaryReader;
use crate::decode_import::decode_memory_type;
use crate::error::DecodeError;
use crate::types::MemoryType;

/// Decodes the memory section payload into a vector of `MemoryType`.
pub fn decode_memory_section(data: &[u8]) -> Result<Vec<MemoryType>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut memories = Vec::with_capacity(count);

    for _ in 0..count {
        memories.push(decode_memory_type(&mut reader)?);
    }

    Ok(memories)
}
