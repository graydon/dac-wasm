use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::ValueType;

#[derive(Debug, Clone, PartialEq)]
pub struct LocalEntry {
    pub count: u32,
    pub value_type: ValueType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionBody {
    pub locals: Vec<LocalEntry>,
    pub code: Vec<u8>,
    pub parsed_instructions: Option<Vec<crate::instruction::Instruction>>,
}

pub fn decode_code_section(data: &[u8]) -> Result<Vec<FunctionBody>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()?;
    let mut bodies = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let body_size = reader.read_varuint32()? as usize;
        let pos_start = reader.position();

        let local_count = reader.read_varuint32()?;
        let mut locals = Vec::with_capacity(local_count as usize);

        for _ in 0..local_count {
            let n = reader.read_varuint32()?;
            let type_byte = reader.read_byte()?;
            let vt = ValueType::from_byte(type_byte)
                .ok_or(DecodeError::InvalidValueType(type_byte))?;
            locals.push(LocalEntry {
                count: n,
                value_type: vt,
            });
        }

        let consumed = reader.position() - pos_start;
        if consumed > body_size {
            return Err(DecodeError::Other("code body size mismatch".into()));
        }
        let code_len = body_size - consumed;
        let code = reader.read_bytes(code_len)?;

        if code.is_empty() || *code.last().unwrap() != 0x0B {
            return Err(DecodeError::Other(
                "function body must end with 0x0B (end opcode)".into(),
            ));
        }

        bodies.push(FunctionBody {
            locals,
            code: code.to_vec(),
            parsed_instructions: None,
        });
    }

    Ok(bodies)
}
