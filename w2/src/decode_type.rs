use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::{FuncType, ValueType};

/// Decode a single value type from the reader.
fn read_value_type(reader: &mut BinaryReader) -> Result<ValueType, DecodeError> {
    let byte = reader.read_varuint7()?;
    ValueType::from_byte(byte).ok_or(DecodeError::InvalidValueType(byte))
}

/// Decode the Type section payload into a vector of function signatures.
pub fn decode_type_section(data: &[u8]) -> Result<Vec<FuncType>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut types = Vec::with_capacity(count);

    for _ in 0..count {
        let form = reader.read_varuint7()?;
        if form != 0x60 {
            return Err(DecodeError::Other("invalid function type form".into()));
        }

        let param_count = reader.read_varuint32()? as usize;
        let mut params = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            params.push(read_value_type(&mut reader)?);
        }

        let return_count = reader.read_varuint32()? as usize;
        if return_count > 1 {
            return Err(DecodeError::Other("too many return values".into()));
        }
        let mut results = Vec::with_capacity(return_count);
        for _ in 0..return_count {
            results.push(read_value_type(&mut reader)?);
        }

        types.push(FuncType { params, results });
    }

    Ok(types)
}
