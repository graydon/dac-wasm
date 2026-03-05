//! Dispatch for numeric (i32, i64, f32, f64) and conversion instructions.

use crate::exec_conv;
use crate::exec_f32;
use crate::exec_f64;
use crate::exec_i32;
use crate::exec_i64;
use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

/// Execute a numeric or conversion instruction.
///
/// Returns `Err` with an "unimplemented instruction" trap for any
/// instruction that is not a numeric or conversion operation.
pub(crate) fn exec_numeric(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match *instr {
        // ---- i32 comparison ----
        Instruction::I32Eqz => exec_i32::i32_eqz(stack)?,
        Instruction::I32Eq => exec_i32::i32_eq(stack)?,
        Instruction::I32Ne => exec_i32::i32_ne(stack)?,
        Instruction::I32LtS => exec_i32::i32_lt_s(stack)?,
        Instruction::I32LtU => exec_i32::i32_lt_u(stack)?,
        Instruction::I32GtS => exec_i32::i32_gt_s(stack)?,
        Instruction::I32GtU => exec_i32::i32_gt_u(stack)?,
        Instruction::I32LeS => exec_i32::i32_le_s(stack)?,
        Instruction::I32LeU => exec_i32::i32_le_u(stack)?,
        Instruction::I32GeS => exec_i32::i32_ge_s(stack)?,
        Instruction::I32GeU => exec_i32::i32_ge_u(stack)?,

        // ---- i32 arithmetic ----
        Instruction::I32Clz => exec_i32::i32_clz(stack)?,
        Instruction::I32Ctz => exec_i32::i32_ctz(stack)?,
        Instruction::I32Popcnt => exec_i32::i32_popcnt(stack)?,
        Instruction::I32Add => exec_i32::i32_add(stack)?,
        Instruction::I32Sub => exec_i32::i32_sub(stack)?,
        Instruction::I32Mul => exec_i32::i32_mul(stack)?,
        Instruction::I32DivS => exec_i32::i32_div_s(stack)?,
        Instruction::I32DivU => exec_i32::i32_div_u(stack)?,
        Instruction::I32RemS => exec_i32::i32_rem_s(stack)?,
        Instruction::I32RemU => exec_i32::i32_rem_u(stack)?,
        Instruction::I32And => exec_i32::i32_and(stack)?,
        Instruction::I32Or => exec_i32::i32_or(stack)?,
        Instruction::I32Xor => exec_i32::i32_xor(stack)?,
        Instruction::I32Shl => exec_i32::i32_shl(stack)?,
        Instruction::I32ShrS => exec_i32::i32_shr_s(stack)?,
        Instruction::I32ShrU => exec_i32::i32_shr_u(stack)?,
        Instruction::I32Rotl => exec_i32::i32_rotl(stack)?,
        Instruction::I32Rotr => exec_i32::i32_rotr(stack)?,

        // ---- i64 comparison ----
        Instruction::I64Eqz => exec_i64::i64_eqz(stack)?,
        Instruction::I64Eq => exec_i64::i64_eq(stack)?,
        Instruction::I64Ne => exec_i64::i64_ne(stack)?,
        Instruction::I64LtS => exec_i64::i64_lt_s(stack)?,
        Instruction::I64LtU => exec_i64::i64_lt_u(stack)?,
        Instruction::I64GtS => exec_i64::i64_gt_s(stack)?,
        Instruction::I64GtU => exec_i64::i64_gt_u(stack)?,
        Instruction::I64LeS => exec_i64::i64_le_s(stack)?,
        Instruction::I64LeU => exec_i64::i64_le_u(stack)?,
        Instruction::I64GeS => exec_i64::i64_ge_s(stack)?,
        Instruction::I64GeU => exec_i64::i64_ge_u(stack)?,

        // ---- i64 arithmetic ----
        Instruction::I64Clz => exec_i64::i64_clz(stack)?,
        Instruction::I64Ctz => exec_i64::i64_ctz(stack)?,
        Instruction::I64Popcnt => exec_i64::i64_popcnt(stack)?,
        Instruction::I64Add => exec_i64::i64_add(stack)?,
        Instruction::I64Sub => exec_i64::i64_sub(stack)?,
        Instruction::I64Mul => exec_i64::i64_mul(stack)?,
        Instruction::I64DivS => exec_i64::i64_div_s(stack)?,
        Instruction::I64DivU => exec_i64::i64_div_u(stack)?,
        Instruction::I64RemS => exec_i64::i64_rem_s(stack)?,
        Instruction::I64RemU => exec_i64::i64_rem_u(stack)?,
        Instruction::I64And => exec_i64::i64_and(stack)?,
        Instruction::I64Or => exec_i64::i64_or(stack)?,
        Instruction::I64Xor => exec_i64::i64_xor(stack)?,
        Instruction::I64Shl => exec_i64::i64_shl(stack)?,
        Instruction::I64ShrS => exec_i64::i64_shr_s(stack)?,
        Instruction::I64ShrU => exec_i64::i64_shr_u(stack)?,
        Instruction::I64Rotl => exec_i64::i64_rotl(stack)?,
        Instruction::I64Rotr => exec_i64::i64_rotr(stack)?,

        // ---- f32 comparison & arithmetic ----
        Instruction::F32Eq
        | Instruction::F32Ne
        | Instruction::F32Lt
        | Instruction::F32Gt
        | Instruction::F32Le
        | Instruction::F32Ge
        | Instruction::F32Abs
        | Instruction::F32Neg
        | Instruction::F32Ceil
        | Instruction::F32Floor
        | Instruction::F32Trunc
        | Instruction::F32Nearest
        | Instruction::F32Sqrt
        | Instruction::F32Add
        | Instruction::F32Sub
        | Instruction::F32Mul
        | Instruction::F32Div
        | Instruction::F32Min
        | Instruction::F32Max
        | Instruction::F32Copysign => exec_f32::exec_f32(stack, instr)?,

        // ---- f64 comparison & arithmetic ----
        Instruction::F64Eq
        | Instruction::F64Ne
        | Instruction::F64Lt
        | Instruction::F64Gt
        | Instruction::F64Le
        | Instruction::F64Ge
        | Instruction::F64Abs
        | Instruction::F64Neg
        | Instruction::F64Ceil
        | Instruction::F64Floor
        | Instruction::F64Trunc
        | Instruction::F64Nearest
        | Instruction::F64Sqrt
        | Instruction::F64Add
        | Instruction::F64Sub
        | Instruction::F64Mul
        | Instruction::F64Div
        | Instruction::F64Min
        | Instruction::F64Max
        | Instruction::F64Copysign => exec_f64::exec_f64(stack, instr)?,

        // ---- conversions / reinterpretations ----
        Instruction::I32WrapI64
        | Instruction::I32TruncSF32
        | Instruction::I32TruncUF32
        | Instruction::I32TruncSF64
        | Instruction::I32TruncUF64
        | Instruction::I64ExtendSI32
        | Instruction::I64ExtendUI32
        | Instruction::I64TruncSF32
        | Instruction::I64TruncUF32
        | Instruction::I64TruncSF64
        | Instruction::I64TruncUF64
        | Instruction::F32ConvertSI32
        | Instruction::F32ConvertUI32
        | Instruction::F32ConvertSI64
        | Instruction::F32ConvertUI64
        | Instruction::F32DemoteF64
        | Instruction::F64ConvertSI32
        | Instruction::F64ConvertUI32
        | Instruction::F64ConvertSI64
        | Instruction::F64ConvertUI64
        | Instruction::F64PromoteF32
        | Instruction::I32ReinterpretF32
        | Instruction::I64ReinterpretF64
        | Instruction::F32ReinterpretI32
        | Instruction::F64ReinterpretI64 => exec_conv::exec_conv(stack, instr)?,

        _ => {
            return Err(Trap::Other("unimplemented instruction".into()));
        }
    }
    Ok(())
}
