use crate::binary::BinaryReader;
use crate::error::DecodeError;

/// Decode the function section payload into a vector of type indices.
///
/// The function section contains a count followed by that many varuint32
/// values, each an index into the type section.
pub fn decode_function_section(data: &[u8]) -> Result<Vec<u32>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut type_indices = Vec::with_capacity(count);

    for _ in 0..count {
        type_indices.push(reader.read_varuint32()?);
    }

    Ok(type_indices)
}
