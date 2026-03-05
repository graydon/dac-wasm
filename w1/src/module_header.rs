use crate::binary::BinaryReader;
use crate::error::DecodeError;

/// The WebAssembly magic number: `\0asm`.
pub const WASM_MAGIC: [u8; 4] = [0x00, 0x61, 0x73, 0x6D];

/// The WebAssembly MVP version number.
pub const WASM_VERSION: u32 = 1;

/// Reads and validates the 8-byte module preamble (magic number + version).
///
/// Returns `Ok(())` if the header is valid, or an appropriate `DecodeError`.
pub fn validate_header(reader: &mut BinaryReader) -> Result<(), DecodeError> {
    let magic = reader.read_bytes(4)?;
    if magic != WASM_MAGIC {
        return Err(DecodeError::InvalidMagic);
    }

    let version = reader.read_u32()?;
    if version != WASM_VERSION {
        return Err(DecodeError::InvalidVersion);
    }

    Ok(())
}
