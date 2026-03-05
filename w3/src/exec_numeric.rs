/// Dispatch wrappers for i32 and i64 instructions, extracted from exec.rs.

use crate::instruction::Instruction;
use crate::{exec_i32, exec_i64};
use crate::trap::Trap;
use crate::values::Value;

pub(crate) fn dispatch_i32(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        Instruction::I32Eqz => exec_i32::i32_eqz(stack),
        Instruction::I32Eq => exec_i32::i32_eq(stack),
        Instruction::I32Ne => exec_i32::i32_ne(stack),
        Instruction::I32LtS => exec_i32::i32_lt_s(stack),
        Instruction::I32LtU => exec_i32::i32_lt_u(stack),
        Instruction::I32GtS => exec_i32::i32_gt_s(stack),
        Instruction::I32GtU => exec_i32::i32_gt_u(stack),
        Instruction::I32LeS => exec_i32::i32_le_s(stack),
        Instruction::I32LeU => exec_i32::i32_le_u(stack),
        Instruction::I32GeS => exec_i32::i32_ge_s(stack),
        Instruction::I32GeU => exec_i32::i32_ge_u(stack),
        Instruction::I32Clz => exec_i32::i32_clz(stack),
        Instruction::I32Ctz => exec_i32::i32_ctz(stack),
        Instruction::I32Popcnt => exec_i32::i32_popcnt(stack),
        Instruction::I32Add => exec_i32::i32_add(stack),
        Instruction::I32Sub => exec_i32::i32_sub(stack),
        Instruction::I32Mul => exec_i32::i32_mul(stack),
        Instruction::I32DivS => exec_i32::i32_div_s(stack),
        Instruction::I32DivU => exec_i32::i32_div_u(stack),
        Instruction::I32RemS => exec_i32::i32_rem_s(stack),
        Instruction::I32RemU => exec_i32::i32_rem_u(stack),
        Instruction::I32And => exec_i32::i32_and(stack),
        Instruction::I32Or => exec_i32::i32_or(stack),
        Instruction::I32Xor => exec_i32::i32_xor(stack),
        Instruction::I32Shl => exec_i32::i32_shl(stack),
        Instruction::I32ShrS => exec_i32::i32_shr_s(stack),
        Instruction::I32ShrU => exec_i32::i32_shr_u(stack),
        Instruction::I32Rotl => exec_i32::i32_rotl(stack),
        Instruction::I32Rotr => exec_i32::i32_rotr(stack),
        _ => Err(Trap::Other("not an i32 instruction".into())),
    }
}

pub(crate) fn dispatch_i64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        Instruction::I64Eqz => exec_i64::i64_eqz(stack),
        Instruction::I64Eq => exec_i64::i64_eq(stack),
        Instruction::I64Ne => exec_i64::i64_ne(stack),
        Instruction::I64LtS => exec_i64::i64_lt_s(stack),
        Instruction::I64LtU => exec_i64::i64_lt_u(stack),
        Instruction::I64GtS => exec_i64::i64_gt_s(stack),
        Instruction::I64GtU => exec_i64::i64_gt_u(stack),
        Instruction::I64LeS => exec_i64::i64_le_s(stack),
        Instruction::I64LeU => exec_i64::i64_le_u(stack),
        Instruction::I64GeS => exec_i64::i64_ge_s(stack),
        Instruction::I64GeU => exec_i64::i64_ge_u(stack),
        Instruction::I64Clz => exec_i64::i64_clz(stack),
        Instruction::I64Ctz => exec_i64::i64_ctz(stack),
        Instruction::I64Popcnt => exec_i64::i64_popcnt(stack),
        Instruction::I64Add => exec_i64::i64_add(stack),
        Instruction::I64Sub => exec_i64::i64_sub(stack),
        Instruction::I64Mul => exec_i64::i64_mul(stack),
        Instruction::I64DivS => exec_i64::i64_div_s(stack),
        Instruction::I64DivU => exec_i64::i64_div_u(stack),
        Instruction::I64RemS => exec_i64::i64_rem_s(stack),
        Instruction::I64RemU => exec_i64::i64_rem_u(stack),
        Instruction::I64And => exec_i64::i64_and(stack),
        Instruction::I64Or => exec_i64::i64_or(stack),
        Instruction::I64Xor => exec_i64::i64_xor(stack),
        Instruction::I64Shl => exec_i64::i64_shl(stack),
        Instruction::I64ShrS => exec_i64::i64_shr_s(stack),
        Instruction::I64ShrU => exec_i64::i64_shr_u(stack),
        Instruction::I64Rotl => exec_i64::i64_rotl(stack),
        Instruction::I64Rotr => exec_i64::i64_rotr(stack),
        _ => Err(Trap::Other("not an i64 instruction".into())),
    }
}
