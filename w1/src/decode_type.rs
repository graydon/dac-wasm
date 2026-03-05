use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::{FuncType, ValueType};

/// Decode a sequence of value types from the reader.
fn read_value_types(reader: &mut BinaryReader, count: u32) -> Result<Vec<ValueType>, DecodeError> {
    let mut types = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let byte = reader.read_varuint7()?;
        match ValueType::from_byte(byte) {
            Some(vt) => types.push(vt),
            None => return Err(DecodeError::InvalidValueType(byte)),
        }
    }
    Ok(types)
}

/// Decode the Type section payload into a vector of function signatures.
///
/// The payload format is:
/// - count: varuint32
/// - For each entry:
///   - form: varuint7 (must be 0x60)
///   - param_count: varuint32, followed by param_count value types
///   - return_count: varuint32 (MVP: 0 or 1), followed by return_count value types
pub fn decode_type_section(data: &[u8]) -> Result<Vec<FuncType>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()?;
    let mut func_types = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let form = reader.read_varuint7()?;
        if form != 0x60 {
            return Err(DecodeError::Other("invalid function type form".into()));
        }

        let param_count = reader.read_varuint32()?;
        let params = read_value_types(&mut reader, param_count)?;

        let return_count = reader.read_varuint32()?;
        if return_count > 1 {
            return Err(DecodeError::Other("too many return values".into()));
        }
        let results = read_value_types(&mut reader, return_count)?;

        func_types.push(FuncType { params, results });
    }

    Ok(func_types)
}
