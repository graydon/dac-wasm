use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::{BlockType, ValueType};

/// Memory immediate arguments for load/store instructions.
#[derive(Debug, Clone, PartialEq)]
pub struct MemArg {
    pub align: u32,
    pub offset: u32,
}

/// A decoded WebAssembly MVP instruction.
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    // Control flow
    Unreachable,
    Nop,
    Block(BlockType),
    Loop(BlockType),
    If(BlockType),
    Else,
    End,
    Br(u32),
    BrIf(u32),
    BrTable { targets: Vec<u32>, default: u32 },
    Return,

    // Call
    Call(u32),
    CallIndirect(u32),

    // Parametric
    Drop,
    Select,

    // Variable
    GetLocal(u32),
    SetLocal(u32),
    TeeLocal(u32),
    GetGlobal(u32),
    SetGlobal(u32),

    // Memory
    I32Load(MemArg),
    I64Load(MemArg),
    F32Load(MemArg),
    F64Load(MemArg),
    I32Load8S(MemArg),
    I32Load8U(MemArg),
    I32Load16S(MemArg),
    I32Load16U(MemArg),
    I64Load8S(MemArg),
    I64Load8U(MemArg),
    I64Load16S(MemArg),
    I64Load16U(MemArg),
    I64Load32S(MemArg),
    I64Load32U(MemArg),
    I32Store(MemArg),
    I64Store(MemArg),
    F32Store(MemArg),
    F64Store(MemArg),
    I32Store8(MemArg),
    I32Store16(MemArg),
    I64Store8(MemArg),
    I64Store16(MemArg),
    I64Store32(MemArg),
    CurrentMemory,
    GrowMemory,

    // Constants
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),

    // Comparison — i32
    I32Eqz, I32Eq, I32Ne, I32LtS, I32LtU, I32GtS, I32GtU, I32LeS, I32LeU, I32GeS, I32GeU,
    // Comparison — i64
    I64Eqz, I64Eq, I64Ne, I64LtS, I64LtU, I64GtS, I64GtU, I64LeS, I64LeU, I64GeS, I64GeU,
    // Comparison — f32
    F32Eq, F32Ne, F32Lt, F32Gt, F32Le, F32Ge,
    // Comparison — f64
    F64Eq, F64Ne, F64Lt, F64Gt, F64Le, F64Ge,

    // Numeric — i32
    I32Clz, I32Ctz, I32Popcnt, I32Add, I32Sub, I32Mul, I32DivS, I32DivU,
    I32RemS, I32RemU, I32And, I32Or, I32Xor, I32Shl, I32ShrS, I32ShrU, I32Rotl, I32Rotr,
    // Numeric — i64
    I64Clz, I64Ctz, I64Popcnt, I64Add, I64Sub, I64Mul, I64DivS, I64DivU,
    I64RemS, I64RemU, I64And, I64Or, I64Xor, I64Shl, I64ShrS, I64ShrU, I64Rotl, I64Rotr,
    // Numeric — f32
    F32Abs, F32Neg, F32Ceil, F32Floor, F32Trunc, F32Nearest, F32Sqrt,
    F32Add, F32Sub, F32Mul, F32Div, F32Min, F32Max, F32Copysign,
    // Numeric — f64
    F64Abs, F64Neg, F64Ceil, F64Floor, F64Trunc, F64Nearest, F64Sqrt,
    F64Add, F64Sub, F64Mul, F64Div, F64Min, F64Max, F64Copysign,

    // Conversions
    I32WrapI64, I32TruncSF32, I32TruncUF32, I32TruncSF64, I32TruncUF64,
    I64ExtendSI32, I64ExtendUI32, I64TruncSF32, I64TruncUF32, I64TruncSF64, I64TruncUF64,
    F32ConvertSI32, F32ConvertUI32, F32ConvertSI64, F32ConvertUI64, F32DemoteF64,
    F64ConvertSI32, F64ConvertUI32, F64ConvertSI64, F64ConvertUI64, F64PromoteF32,
    I32ReinterpretF32, I64ReinterpretF64, F32ReinterpretI32, F64ReinterpretI64,
}

/// Read a block type byte: 0x40 = Empty, otherwise a ValueType.
fn read_block_type(reader: &mut BinaryReader) -> Result<BlockType, DecodeError> {
    let byte = reader.read_byte()?;
    if byte == 0x40 {
        Ok(BlockType::Empty)
    } else {
        match ValueType::from_byte(byte) {
            Some(vt) => Ok(BlockType::Value(vt)),
            None => Err(DecodeError::InvalidValueType(byte)),
        }
    }
}

/// Read a memory immediate (flags/align + offset), both varuint32.
fn read_memarg(reader: &mut BinaryReader) -> Result<MemArg, DecodeError> {
    let align = reader.read_varuint32()?;
    let offset = reader.read_varuint32()?;
    Ok(MemArg { align, offset })
}

/// Parse a sequence of instructions from a byte slice (e.g., a function body).
pub fn parse_instructions(code: &[u8]) -> Result<Vec<Instruction>, DecodeError> {
    let mut reader = BinaryReader::new(code);
    let mut instructions = Vec::new();

    while !reader.is_empty() {
        let byte = reader.read_byte()?;
        let instr = match byte {
            // Control flow
            0x00 => Instruction::Unreachable,
            0x01 => Instruction::Nop,
            0x02 => Instruction::Block(read_block_type(&mut reader)?),
            0x03 => Instruction::Loop(read_block_type(&mut reader)?),
            0x04 => Instruction::If(read_block_type(&mut reader)?),
            0x05 => Instruction::Else,
            0x0b => Instruction::End,
            0x0c => Instruction::Br(reader.read_varuint32()?),
            0x0d => Instruction::BrIf(reader.read_varuint32()?),
            0x0e => {
                let count = reader.read_varuint32()?;
                let mut targets = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    targets.push(reader.read_varuint32()?);
                }
                let default = reader.read_varuint32()?;
                Instruction::BrTable { targets, default }
            }
            0x0f => Instruction::Return,

            // Call
            0x10 => Instruction::Call(reader.read_varuint32()?),
            0x11 => {
                let type_index = reader.read_varuint32()?;
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "call_indirect reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::CallIndirect(type_index)
            }

            // Parametric
            0x1a => Instruction::Drop,
            0x1b => Instruction::Select,

            // Variable access
            0x20 => Instruction::GetLocal(reader.read_varuint32()?),
            0x21 => Instruction::SetLocal(reader.read_varuint32()?),
            0x22 => Instruction::TeeLocal(reader.read_varuint32()?),
            0x23 => Instruction::GetGlobal(reader.read_varuint32()?),
            0x24 => Instruction::SetGlobal(reader.read_varuint32()?),

            // Memory load
            0x28 => Instruction::I32Load(read_memarg(&mut reader)?),
            0x29 => Instruction::I64Load(read_memarg(&mut reader)?),
            0x2a => Instruction::F32Load(read_memarg(&mut reader)?),
            0x2b => Instruction::F64Load(read_memarg(&mut reader)?),
            0x2c => Instruction::I32Load8S(read_memarg(&mut reader)?),
            0x2d => Instruction::I32Load8U(read_memarg(&mut reader)?),
            0x2e => Instruction::I32Load16S(read_memarg(&mut reader)?),
            0x2f => Instruction::I32Load16U(read_memarg(&mut reader)?),
            0x30 => Instruction::I64Load8S(read_memarg(&mut reader)?),
            0x31 => Instruction::I64Load8U(read_memarg(&mut reader)?),
            0x32 => Instruction::I64Load16S(read_memarg(&mut reader)?),
            0x33 => Instruction::I64Load16U(read_memarg(&mut reader)?),
            0x34 => Instruction::I64Load32S(read_memarg(&mut reader)?),
            0x35 => Instruction::I64Load32U(read_memarg(&mut reader)?),

            // Memory store
            0x36 => Instruction::I32Store(read_memarg(&mut reader)?),
            0x37 => Instruction::I64Store(read_memarg(&mut reader)?),
            0x38 => Instruction::F32Store(read_memarg(&mut reader)?),
            0x39 => Instruction::F64Store(read_memarg(&mut reader)?),
            0x3a => Instruction::I32Store8(read_memarg(&mut reader)?),
            0x3b => Instruction::I32Store16(read_memarg(&mut reader)?),
            0x3c => Instruction::I64Store8(read_memarg(&mut reader)?),
            0x3d => Instruction::I64Store16(read_memarg(&mut reader)?),
            0x3e => Instruction::I64Store32(read_memarg(&mut reader)?),

            // Memory size
            0x3f => {
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "current_memory reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::CurrentMemory
            }
            0x40 => {
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "grow_memory reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::GrowMemory
            }

            // Constants
            0x41 => Instruction::I32Const(reader.read_varint32()?),
            0x42 => Instruction::I64Const(reader.read_varint64()?),
            0x43 => {
                let bytes = reader.read_bytes(4)?;
                Instruction::F32Const(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            }
            0x44 => {
                let bytes = reader.read_bytes(8)?;
                Instruction::F64Const(f64::from_le_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3],
                    bytes[4], bytes[5], bytes[6], bytes[7],
                ]))
            }

            // Comparison — i32
            0x45 => Instruction::I32Eqz,
            0x46 => Instruction::I32Eq,
            0x47 => Instruction::I32Ne,
            0x48 => Instruction::I32LtS,
            0x49 => Instruction::I32LtU,
            0x4a => Instruction::I32GtS,
            0x4b => Instruction::I32GtU,
            0x4c => Instruction::I32LeS,
            0x4d => Instruction::I32LeU,
            0x4e => Instruction::I32GeS,
            0x4f => Instruction::I32GeU,

            // Comparison — i64
            0x50 => Instruction::I64Eqz,
            0x51 => Instruction::I64Eq,
            0x52 => Instruction::I64Ne,
            0x53 => Instruction::I64LtS,
            0x54 => Instruction::I64LtU,
            0x55 => Instruction::I64GtS,
            0x56 => Instruction::I64GtU,
            0x57 => Instruction::I64LeS,
            0x58 => Instruction::I64LeU,
            0x59 => Instruction::I64GeS,
            0x5a => Instruction::I64GeU,

            // Comparison — f32
            0x5b => Instruction::F32Eq,
            0x5c => Instruction::F32Ne,
            0x5d => Instruction::F32Lt,
            0x5e => Instruction::F32Gt,
            0x5f => Instruction::F32Le,
            0x60 => Instruction::F32Ge,

            // Comparison — f64
            0x61 => Instruction::F64Eq,
            0x62 => Instruction::F64Ne,
            0x63 => Instruction::F64Lt,
            0x64 => Instruction::F64Gt,
            0x65 => Instruction::F64Le,
            0x66 => Instruction::F64Ge,

            // Numeric — i32
            0x67 => Instruction::I32Clz,
            0x68 => Instruction::I32Ctz,
            0x69 => Instruction::I32Popcnt,
            0x6a => Instruction::I32Add,
            0x6b => Instruction::I32Sub,
            0x6c => Instruction::I32Mul,
            0x6d => Instruction::I32DivS,
            0x6e => Instruction::I32DivU,
            0x6f => Instruction::I32RemS,
            0x70 => Instruction::I32RemU,
            0x71 => Instruction::I32And,
            0x72 => Instruction::I32Or,
            0x73 => Instruction::I32Xor,
            0x74 => Instruction::I32Shl,
            0x75 => Instruction::I32ShrS,
            0x76 => Instruction::I32ShrU,
            0x77 => Instruction::I32Rotl,
            0x78 => Instruction::I32Rotr,

            // Numeric — i64
            0x79 => Instruction::I64Clz,
            0x7a => Instruction::I64Ctz,
            0x7b => Instruction::I64Popcnt,
            0x7c => Instruction::I64Add,
            0x7d => Instruction::I64Sub,
            0x7e => Instruction::I64Mul,
            0x7f => Instruction::I64DivS,
            0x80 => Instruction::I64DivU,
            0x81 => Instruction::I64RemS,
            0x82 => Instruction::I64RemU,
            0x83 => Instruction::I64And,
            0x84 => Instruction::I64Or,
            0x85 => Instruction::I64Xor,
            0x86 => Instruction::I64Shl,
            0x87 => Instruction::I64ShrS,
            0x88 => Instruction::I64ShrU,
            0x89 => Instruction::I64Rotl,
            0x8a => Instruction::I64Rotr,

            // Numeric — f32
            0x8b => Instruction::F32Abs,
            0x8c => Instruction::F32Neg,
            0x8d => Instruction::F32Ceil,
            0x8e => Instruction::F32Floor,
            0x8f => Instruction::F32Trunc,
            0x90 => Instruction::F32Nearest,
            0x91 => Instruction::F32Sqrt,
            0x92 => Instruction::F32Add,
            0x93 => Instruction::F32Sub,
            0x94 => Instruction::F32Mul,
            0x95 => Instruction::F32Div,
            0x96 => Instruction::F32Min,
            0x97 => Instruction::F32Max,
            0x98 => Instruction::F32Copysign,

            // Numeric — f64
            0x99 => Instruction::F64Abs,
            0x9a => Instruction::F64Neg,
            0x9b => Instruction::F64Ceil,
            0x9c => Instruction::F64Floor,
            0x9d => Instruction::F64Trunc,
            0x9e => Instruction::F64Nearest,
            0x9f => Instruction::F64Sqrt,
            0xa0 => Instruction::F64Add,
            0xa1 => Instruction::F64Sub,
            0xa2 => Instruction::F64Mul,
            0xa3 => Instruction::F64Div,
            0xa4 => Instruction::F64Min,
            0xa5 => Instruction::F64Max,
            0xa6 => Instruction::F64Copysign,

            // Conversions
            0xa7 => Instruction::I32WrapI64,
            0xa8 => Instruction::I32TruncSF32,
            0xa9 => Instruction::I32TruncUF32,
            0xaa => Instruction::I32TruncSF64,
            0xab => Instruction::I32TruncUF64,
            0xac => Instruction::I64ExtendSI32,
            0xad => Instruction::I64ExtendUI32,
            0xae => Instruction::I64TruncSF32,
            0xaf => Instruction::I64TruncUF32,
            0xb0 => Instruction::I64TruncSF64,
            0xb1 => Instruction::I64TruncUF64,
            0xb2 => Instruction::F32ConvertSI32,
            0xb3 => Instruction::F32ConvertUI32,
            0xb4 => Instruction::F32ConvertSI64,
            0xb5 => Instruction::F32ConvertUI64,
            0xb6 => Instruction::F32DemoteF64,
            0xb7 => Instruction::F64ConvertSI32,
            0xb8 => Instruction::F64ConvertUI32,
            0xb9 => Instruction::F64ConvertSI64,
            0xba => Instruction::F64ConvertUI64,
            0xbb => Instruction::F64PromoteF32,

            // Reinterpretations
            0xbc => Instruction::I32ReinterpretF32,
            0xbd => Instruction::I64ReinterpretF64,
            0xbe => Instruction::F32ReinterpretI32,
            0xbf => Instruction::F64ReinterpretI64,

            _ => return Err(DecodeError::InvalidOpcode(byte)),
        };

        instructions.push(instr);
    }

    Ok(instructions)
}
