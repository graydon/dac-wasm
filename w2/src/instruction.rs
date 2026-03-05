//! Instruction types and parsing for the WebAssembly MVP binary format.

use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::opcode::Opcode;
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
    // ---- Control ----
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

    // ---- Calls ----
    Call(u32),
    CallIndirect(u32),

    // ---- Parametric ----
    Drop,
    Select,

    // ---- Variable access ----
    GetLocal(u32),
    SetLocal(u32),
    TeeLocal(u32),
    GetGlobal(u32),
    SetGlobal(u32),

    // ---- Memory ----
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

    // ---- Constants ----
    I32Const(i32),
    I64Const(i64),
    F32Const(f32),
    F64Const(f64),

    // ---- Comparison: i32 ----
    I32Eqz,
    I32Eq,
    I32Ne,
    I32LtS,
    I32LtU,
    I32GtS,
    I32GtU,
    I32LeS,
    I32LeU,
    I32GeS,
    I32GeU,

    // ---- Comparison: i64 ----
    I64Eqz,
    I64Eq,
    I64Ne,
    I64LtS,
    I64LtU,
    I64GtS,
    I64GtU,
    I64LeS,
    I64LeU,
    I64GeS,
    I64GeU,

    // ---- Comparison: f32 ----
    F32Eq,
    F32Ne,
    F32Lt,
    F32Gt,
    F32Le,
    F32Ge,

    // ---- Comparison: f64 ----
    F64Eq,
    F64Ne,
    F64Lt,
    F64Gt,
    F64Le,
    F64Ge,

    // ---- Arithmetic: i32 ----
    I32Clz,
    I32Ctz,
    I32Popcnt,
    I32Add,
    I32Sub,
    I32Mul,
    I32DivS,
    I32DivU,
    I32RemS,
    I32RemU,
    I32And,
    I32Or,
    I32Xor,
    I32Shl,
    I32ShrS,
    I32ShrU,
    I32Rotl,
    I32Rotr,

    // ---- Arithmetic: i64 ----
    I64Clz,
    I64Ctz,
    I64Popcnt,
    I64Add,
    I64Sub,
    I64Mul,
    I64DivS,
    I64DivU,
    I64RemS,
    I64RemU,
    I64And,
    I64Or,
    I64Xor,
    I64Shl,
    I64ShrS,
    I64ShrU,
    I64Rotl,
    I64Rotr,

    // ---- Arithmetic: f32 ----
    F32Abs,
    F32Neg,
    F32Ceil,
    F32Floor,
    F32Trunc,
    F32Nearest,
    F32Sqrt,
    F32Add,
    F32Sub,
    F32Mul,
    F32Div,
    F32Min,
    F32Max,
    F32Copysign,

    // ---- Arithmetic: f64 ----
    F64Abs,
    F64Neg,
    F64Ceil,
    F64Floor,
    F64Trunc,
    F64Nearest,
    F64Sqrt,
    F64Add,
    F64Sub,
    F64Mul,
    F64Div,
    F64Min,
    F64Max,
    F64Copysign,

    // ---- Conversions ----
    I32WrapI64,
    I32TruncSF32,
    I32TruncUF32,
    I32TruncSF64,
    I32TruncUF64,
    I64ExtendSI32,
    I64ExtendUI32,
    I64TruncSF32,
    I64TruncUF32,
    I64TruncSF64,
    I64TruncUF64,
    F32ConvertSI32,
    F32ConvertUI32,
    F32ConvertSI64,
    F32ConvertUI64,
    F32DemoteF64,
    F64ConvertSI32,
    F64ConvertUI32,
    F64ConvertSI64,
    F64ConvertUI64,
    F64PromoteF32,

    // ---- Reinterpretations ----
    I32ReinterpretF32,
    I64ReinterpretF64,
    F32ReinterpretI32,
    F64ReinterpretI64,
}

/// Read a block type byte: 0x40 = Empty, otherwise a value type.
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

/// Read a memory immediate (flags + offset, both varuint32).
fn read_memarg(reader: &mut BinaryReader) -> Result<MemArg, DecodeError> {
    let align = reader.read_varuint32()?;
    let offset = reader.read_varuint32()?;
    Ok(MemArg { align, offset })
}

/// Parse a sequence of instructions from raw bytecode.
///
/// Reads instructions byte-by-byte until the input is exhausted.
pub fn parse_instructions(code: &[u8]) -> Result<Vec<Instruction>, DecodeError> {
    let mut reader = BinaryReader::new(code);
    let mut instructions = Vec::new();

    while !reader.is_empty() {
        let byte = reader.read_byte()?;
        let opcode = Opcode::from_byte(byte)
            .ok_or(DecodeError::InvalidOpcode(byte))?;

        let instr = match opcode {
            // ---- Control ----
            Opcode::Unreachable => Instruction::Unreachable,
            Opcode::Nop => Instruction::Nop,
            Opcode::Block => Instruction::Block(read_block_type(&mut reader)?),
            Opcode::Loop => Instruction::Loop(read_block_type(&mut reader)?),
            Opcode::If => Instruction::If(read_block_type(&mut reader)?),
            Opcode::Else => Instruction::Else,
            Opcode::End => Instruction::End,
            Opcode::Br => Instruction::Br(reader.read_varuint32()?),
            Opcode::BrIf => Instruction::BrIf(reader.read_varuint32()?),
            Opcode::BrTable => {
                let count = reader.read_varuint32()?;
                let mut targets = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    targets.push(reader.read_varuint32()?);
                }
                let default = reader.read_varuint32()?;
                Instruction::BrTable { targets, default }
            }
            Opcode::Return => Instruction::Return,

            // ---- Calls ----
            Opcode::Call => Instruction::Call(reader.read_varuint32()?),
            Opcode::CallIndirect => {
                let type_index = reader.read_varuint32()?;
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "call_indirect reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::CallIndirect(type_index)
            }

            // ---- Parametric ----
            Opcode::Drop => Instruction::Drop,
            Opcode::Select => Instruction::Select,

            // ---- Variable access ----
            Opcode::GetLocal => Instruction::GetLocal(reader.read_varuint32()?),
            Opcode::SetLocal => Instruction::SetLocal(reader.read_varuint32()?),
            Opcode::TeeLocal => Instruction::TeeLocal(reader.read_varuint32()?),
            Opcode::GetGlobal => Instruction::GetGlobal(reader.read_varuint32()?),
            Opcode::SetGlobal => Instruction::SetGlobal(reader.read_varuint32()?),

            // ---- Memory loads ----
            Opcode::I32Load => Instruction::I32Load(read_memarg(&mut reader)?),
            Opcode::I64Load => Instruction::I64Load(read_memarg(&mut reader)?),
            Opcode::F32Load => Instruction::F32Load(read_memarg(&mut reader)?),
            Opcode::F64Load => Instruction::F64Load(read_memarg(&mut reader)?),
            Opcode::I32Load8S => Instruction::I32Load8S(read_memarg(&mut reader)?),
            Opcode::I32Load8U => Instruction::I32Load8U(read_memarg(&mut reader)?),
            Opcode::I32Load16S => Instruction::I32Load16S(read_memarg(&mut reader)?),
            Opcode::I32Load16U => Instruction::I32Load16U(read_memarg(&mut reader)?),
            Opcode::I64Load8S => Instruction::I64Load8S(read_memarg(&mut reader)?),
            Opcode::I64Load8U => Instruction::I64Load8U(read_memarg(&mut reader)?),
            Opcode::I64Load16S => Instruction::I64Load16S(read_memarg(&mut reader)?),
            Opcode::I64Load16U => Instruction::I64Load16U(read_memarg(&mut reader)?),
            Opcode::I64Load32S => Instruction::I64Load32S(read_memarg(&mut reader)?),
            Opcode::I64Load32U => Instruction::I64Load32U(read_memarg(&mut reader)?),

            // ---- Memory stores ----
            Opcode::I32Store => Instruction::I32Store(read_memarg(&mut reader)?),
            Opcode::I64Store => Instruction::I64Store(read_memarg(&mut reader)?),
            Opcode::F32Store => Instruction::F32Store(read_memarg(&mut reader)?),
            Opcode::F64Store => Instruction::F64Store(read_memarg(&mut reader)?),
            Opcode::I32Store8 => Instruction::I32Store8(read_memarg(&mut reader)?),
            Opcode::I32Store16 => Instruction::I32Store16(read_memarg(&mut reader)?),
            Opcode::I64Store8 => Instruction::I64Store8(read_memarg(&mut reader)?),
            Opcode::I64Store16 => Instruction::I64Store16(read_memarg(&mut reader)?),
            Opcode::I64Store32 => Instruction::I64Store32(read_memarg(&mut reader)?),

            // ---- Memory size ----
            Opcode::CurrentMemory => {
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "current_memory reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::CurrentMemory
            }
            Opcode::GrowMemory => {
                let reserved = reader.read_byte()?;
                if reserved != 0x00 {
                    return Err(DecodeError::Other(
                        "grow_memory reserved byte must be 0x00".into(),
                    ));
                }
                Instruction::GrowMemory
            }

            // ---- Constants ----
            Opcode::I32Const => Instruction::I32Const(reader.read_varint32()?),
            Opcode::I64Const => Instruction::I64Const(reader.read_varint64()?),
            Opcode::F32Const => {
                let bytes = reader.read_bytes(4)?;
                Instruction::F32Const(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            }
            Opcode::F64Const => {
                let bytes = reader.read_bytes(8)?;
                Instruction::F64Const(f64::from_le_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3],
                    bytes[4], bytes[5], bytes[6], bytes[7],
                ]))
            }

            // ---- Comparison: i32 ----
            Opcode::I32Eqz => Instruction::I32Eqz,
            Opcode::I32Eq => Instruction::I32Eq,
            Opcode::I32Ne => Instruction::I32Ne,
            Opcode::I32LtS => Instruction::I32LtS,
            Opcode::I32LtU => Instruction::I32LtU,
            Opcode::I32GtS => Instruction::I32GtS,
            Opcode::I32GtU => Instruction::I32GtU,
            Opcode::I32LeS => Instruction::I32LeS,
            Opcode::I32LeU => Instruction::I32LeU,
            Opcode::I32GeS => Instruction::I32GeS,
            Opcode::I32GeU => Instruction::I32GeU,

            // ---- Comparison: i64 ----
            Opcode::I64Eqz => Instruction::I64Eqz,
            Opcode::I64Eq => Instruction::I64Eq,
            Opcode::I64Ne => Instruction::I64Ne,
            Opcode::I64LtS => Instruction::I64LtS,
            Opcode::I64LtU => Instruction::I64LtU,
            Opcode::I64GtS => Instruction::I64GtS,
            Opcode::I64GtU => Instruction::I64GtU,
            Opcode::I64LeS => Instruction::I64LeS,
            Opcode::I64LeU => Instruction::I64LeU,
            Opcode::I64GeS => Instruction::I64GeS,
            Opcode::I64GeU => Instruction::I64GeU,

            // ---- Comparison: f32 ----
            Opcode::F32Eq => Instruction::F32Eq,
            Opcode::F32Ne => Instruction::F32Ne,
            Opcode::F32Lt => Instruction::F32Lt,
            Opcode::F32Gt => Instruction::F32Gt,
            Opcode::F32Le => Instruction::F32Le,
            Opcode::F32Ge => Instruction::F32Ge,

            // ---- Comparison: f64 ----
            Opcode::F64Eq => Instruction::F64Eq,
            Opcode::F64Ne => Instruction::F64Ne,
            Opcode::F64Lt => Instruction::F64Lt,
            Opcode::F64Gt => Instruction::F64Gt,
            Opcode::F64Le => Instruction::F64Le,
            Opcode::F64Ge => Instruction::F64Ge,

            // ---- Arithmetic: i32 ----
            Opcode::I32Clz => Instruction::I32Clz,
            Opcode::I32Ctz => Instruction::I32Ctz,
            Opcode::I32Popcnt => Instruction::I32Popcnt,
            Opcode::I32Add => Instruction::I32Add,
            Opcode::I32Sub => Instruction::I32Sub,
            Opcode::I32Mul => Instruction::I32Mul,
            Opcode::I32DivS => Instruction::I32DivS,
            Opcode::I32DivU => Instruction::I32DivU,
            Opcode::I32RemS => Instruction::I32RemS,
            Opcode::I32RemU => Instruction::I32RemU,
            Opcode::I32And => Instruction::I32And,
            Opcode::I32Or => Instruction::I32Or,
            Opcode::I32Xor => Instruction::I32Xor,
            Opcode::I32Shl => Instruction::I32Shl,
            Opcode::I32ShrS => Instruction::I32ShrS,
            Opcode::I32ShrU => Instruction::I32ShrU,
            Opcode::I32Rotl => Instruction::I32Rotl,
            Opcode::I32Rotr => Instruction::I32Rotr,

            // ---- Arithmetic: i64 ----
            Opcode::I64Clz => Instruction::I64Clz,
            Opcode::I64Ctz => Instruction::I64Ctz,
            Opcode::I64Popcnt => Instruction::I64Popcnt,
            Opcode::I64Add => Instruction::I64Add,
            Opcode::I64Sub => Instruction::I64Sub,
            Opcode::I64Mul => Instruction::I64Mul,
            Opcode::I64DivS => Instruction::I64DivS,
            Opcode::I64DivU => Instruction::I64DivU,
            Opcode::I64RemS => Instruction::I64RemS,
            Opcode::I64RemU => Instruction::I64RemU,
            Opcode::I64And => Instruction::I64And,
            Opcode::I64Or => Instruction::I64Or,
            Opcode::I64Xor => Instruction::I64Xor,
            Opcode::I64Shl => Instruction::I64Shl,
            Opcode::I64ShrS => Instruction::I64ShrS,
            Opcode::I64ShrU => Instruction::I64ShrU,
            Opcode::I64Rotl => Instruction::I64Rotl,
            Opcode::I64Rotr => Instruction::I64Rotr,

            // ---- Arithmetic: f32 ----
            Opcode::F32Abs => Instruction::F32Abs,
            Opcode::F32Neg => Instruction::F32Neg,
            Opcode::F32Ceil => Instruction::F32Ceil,
            Opcode::F32Floor => Instruction::F32Floor,
            Opcode::F32Trunc => Instruction::F32Trunc,
            Opcode::F32Nearest => Instruction::F32Nearest,
            Opcode::F32Sqrt => Instruction::F32Sqrt,
            Opcode::F32Add => Instruction::F32Add,
            Opcode::F32Sub => Instruction::F32Sub,
            Opcode::F32Mul => Instruction::F32Mul,
            Opcode::F32Div => Instruction::F32Div,
            Opcode::F32Min => Instruction::F32Min,
            Opcode::F32Max => Instruction::F32Max,
            Opcode::F32Copysign => Instruction::F32Copysign,

            // ---- Arithmetic: f64 ----
            Opcode::F64Abs => Instruction::F64Abs,
            Opcode::F64Neg => Instruction::F64Neg,
            Opcode::F64Ceil => Instruction::F64Ceil,
            Opcode::F64Floor => Instruction::F64Floor,
            Opcode::F64Trunc => Instruction::F64Trunc,
            Opcode::F64Nearest => Instruction::F64Nearest,
            Opcode::F64Sqrt => Instruction::F64Sqrt,
            Opcode::F64Add => Instruction::F64Add,
            Opcode::F64Sub => Instruction::F64Sub,
            Opcode::F64Mul => Instruction::F64Mul,
            Opcode::F64Div => Instruction::F64Div,
            Opcode::F64Min => Instruction::F64Min,
            Opcode::F64Max => Instruction::F64Max,
            Opcode::F64Copysign => Instruction::F64Copysign,

            // ---- Conversions ----
            Opcode::I32WrapI64 => Instruction::I32WrapI64,
            Opcode::I32TruncSF32 => Instruction::I32TruncSF32,
            Opcode::I32TruncUF32 => Instruction::I32TruncUF32,
            Opcode::I32TruncSF64 => Instruction::I32TruncSF64,
            Opcode::I32TruncUF64 => Instruction::I32TruncUF64,
            Opcode::I64ExtendSI32 => Instruction::I64ExtendSI32,
            Opcode::I64ExtendUI32 => Instruction::I64ExtendUI32,
            Opcode::I64TruncSF32 => Instruction::I64TruncSF32,
            Opcode::I64TruncUF32 => Instruction::I64TruncUF32,
            Opcode::I64TruncSF64 => Instruction::I64TruncSF64,
            Opcode::I64TruncUF64 => Instruction::I64TruncUF64,
            Opcode::F32ConvertSI32 => Instruction::F32ConvertSI32,
            Opcode::F32ConvertUI32 => Instruction::F32ConvertUI32,
            Opcode::F32ConvertSI64 => Instruction::F32ConvertSI64,
            Opcode::F32ConvertUI64 => Instruction::F32ConvertUI64,
            Opcode::F32DemoteF64 => Instruction::F32DemoteF64,
            Opcode::F64ConvertSI32 => Instruction::F64ConvertSI32,
            Opcode::F64ConvertUI32 => Instruction::F64ConvertUI32,
            Opcode::F64ConvertSI64 => Instruction::F64ConvertSI64,
            Opcode::F64ConvertUI64 => Instruction::F64ConvertUI64,
            Opcode::F64PromoteF32 => Instruction::F64PromoteF32,

            // ---- Reinterpretations ----
            Opcode::I32ReinterpretF32 => Instruction::I32ReinterpretF32,
            Opcode::I64ReinterpretF64 => Instruction::I64ReinterpretF64,
            Opcode::F32ReinterpretI32 => Instruction::F32ReinterpretI32,
            Opcode::F64ReinterpretI64 => Instruction::F64ReinterpretI64,
        };

        instructions.push(instr);
    }

    Ok(instructions)
}
