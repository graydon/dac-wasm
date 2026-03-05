use crate::binary::BinaryReader;
use crate::error::DecodeError;

/// A constant initializer expression, used in globals and data/element segments.
#[derive(Debug, Clone, PartialEq)]
pub enum InitExpr {
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),
    GlobalGet(u32),
}

/// Decodes an initializer expression from the reader.
///
/// Reads one instruction opcode followed by its immediate, then expects
/// the `end` (0x0B) byte.
pub fn decode_init_expr(reader: &mut BinaryReader) -> Result<InitExpr, DecodeError> {
    let opcode = reader.read_byte()?;

    let expr = match opcode {
        0x41 => {
            let val = reader.read_varint32()?;
            InitExpr::I32Const(val)
        }
        0x42 => {
            let val = reader.read_varint64()?;
            InitExpr::I64Const(val)
        }
        0x43 => {
            let bytes = reader.read_bytes(4)?;
            let val = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            InitExpr::F32Const(val)
        }
        0x44 => {
            let bytes = reader.read_bytes(8)?;
            let val = f64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3],
                bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            InitExpr::F64Const(val)
        }
        0x23 => {
            let idx = reader.read_varuint32()?;
            InitExpr::GlobalGet(idx)
        }
        _ => {
            return Err(DecodeError::Other(
                "invalid init expression opcode".to_string(),
            ));
        }
    };

    // Expect the end byte (0x0B).
    let end = reader.read_byte()?;
    if end != 0x0B {
        return Err(DecodeError::Other(
            "expected end (0x0B) after init expression".to_string(),
        ));
    }

    Ok(expr)
}
