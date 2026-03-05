use crate::binary::BinaryReader;
use crate::error::DecodeError;

/// A constant expression used to initialize globals, memory offsets, etc.
#[derive(Debug, Clone, PartialEq)]
pub enum InitExpr {
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),
    GlobalGet(u32),
}

/// Decode a single init expression (constant expression) from the binary stream.
///
/// Reads one instruction opcode followed by its immediate, then expects
/// the 0x0B (end) byte.
pub fn decode_init_expr(reader: &mut BinaryReader) -> Result<InitExpr, DecodeError> {
    let opcode = reader.read_byte()?;

    let expr = match opcode {
        0x41 => {
            // i32.const
            let value = reader.read_varint32()?;
            InitExpr::I32Const(value)
        }
        0x42 => {
            // i64.const
            let value = reader.read_varint64()?;
            InitExpr::I64Const(value)
        }
        0x43 => {
            // f32.const
            let bytes = reader.read_bytes(4)?;
            let value = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            InitExpr::F32Const(value)
        }
        0x44 => {
            // f64.const
            let bytes = reader.read_bytes(8)?;
            let value = f64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3],
                bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            InitExpr::F64Const(value)
        }
        0x23 => {
            // global.get
            let index = reader.read_varuint32()?;
            InitExpr::GlobalGet(index)
        }
        _ => {
            return Err(DecodeError::Other(
                "invalid init expression opcode".into(),
            ));
        }
    };

    // Expect the 0x0B end byte
    let end = reader.read_byte()?;
    if end != 0x0B {
        return Err(DecodeError::Other(
            "expected 0x0B end byte in init expression".into(),
        ));
    }

    Ok(expr)
}
