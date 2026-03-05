use crate::binary::BinaryReader;
use crate::error::DecodeError;

/// Decode the start section payload, returning the start function index.
pub fn decode_start_section(data: &[u8]) -> Result<u32, DecodeError> {
    let mut reader = BinaryReader::new(data);
    reader.read_varuint32()
}
