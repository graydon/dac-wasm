use crate::instruction::Instruction;

/// Maps a WAT keyword to a simple (no-argument) Instruction variant.
pub fn keyword_to_instruction(kw: &str) -> Option<Instruction> {
    use Instruction::*;
    match kw {
        "nop" => Some(Nop),
        "unreachable" => Some(Unreachable),
        "return" => Some(Return),
        "drop" => Some(Drop),
        "select" => Some(Select),
        "memory.size" | "current_memory" => Some(CurrentMemory),
        "memory.grow" | "grow_memory" => Some(GrowMemory),

        // i32 arithmetic
        "i32.clz" => Some(I32Clz), "i32.ctz" => Some(I32Ctz), "i32.popcnt" => Some(I32Popcnt),
        "i32.add" => Some(I32Add), "i32.sub" => Some(I32Sub), "i32.mul" => Some(I32Mul),
        "i32.div_s" => Some(I32DivS), "i32.div_u" => Some(I32DivU),
        "i32.rem_s" => Some(I32RemS), "i32.rem_u" => Some(I32RemU),
        "i32.and" => Some(I32And), "i32.or" => Some(I32Or), "i32.xor" => Some(I32Xor),
        "i32.shl" => Some(I32Shl), "i32.shr_s" => Some(I32ShrS), "i32.shr_u" => Some(I32ShrU),
        "i32.rotl" => Some(I32Rotl), "i32.rotr" => Some(I32Rotr),
        // i32 comparison
        "i32.eqz" => Some(I32Eqz), "i32.eq" => Some(I32Eq), "i32.ne" => Some(I32Ne),
        "i32.lt_s" => Some(I32LtS), "i32.lt_u" => Some(I32LtU),
        "i32.gt_s" => Some(I32GtS), "i32.gt_u" => Some(I32GtU),
        "i32.le_s" => Some(I32LeS), "i32.le_u" => Some(I32LeU),
        "i32.ge_s" => Some(I32GeS), "i32.ge_u" => Some(I32GeU),

        // i64 arithmetic
        "i64.clz" => Some(I64Clz), "i64.ctz" => Some(I64Ctz), "i64.popcnt" => Some(I64Popcnt),
        "i64.add" => Some(I64Add), "i64.sub" => Some(I64Sub), "i64.mul" => Some(I64Mul),
        "i64.div_s" => Some(I64DivS), "i64.div_u" => Some(I64DivU),
        "i64.rem_s" => Some(I64RemS), "i64.rem_u" => Some(I64RemU),
        "i64.and" => Some(I64And), "i64.or" => Some(I64Or), "i64.xor" => Some(I64Xor),
        "i64.shl" => Some(I64Shl), "i64.shr_s" => Some(I64ShrS), "i64.shr_u" => Some(I64ShrU),
        "i64.rotl" => Some(I64Rotl), "i64.rotr" => Some(I64Rotr),
        // i64 comparison
        "i64.eqz" => Some(I64Eqz), "i64.eq" => Some(I64Eq), "i64.ne" => Some(I64Ne),
        "i64.lt_s" => Some(I64LtS), "i64.lt_u" => Some(I64LtU),
        "i64.gt_s" => Some(I64GtS), "i64.gt_u" => Some(I64GtU),
        "i64.le_s" => Some(I64LeS), "i64.le_u" => Some(I64LeU),
        "i64.ge_s" => Some(I64GeS), "i64.ge_u" => Some(I64GeU),

        // f32 arithmetic
        "f32.abs" => Some(F32Abs), "f32.neg" => Some(F32Neg),
        "f32.ceil" => Some(F32Ceil), "f32.floor" => Some(F32Floor),
        "f32.trunc" => Some(F32Trunc), "f32.nearest" => Some(F32Nearest),
        "f32.sqrt" => Some(F32Sqrt),
        "f32.add" => Some(F32Add), "f32.sub" => Some(F32Sub),
        "f32.mul" => Some(F32Mul), "f32.div" => Some(F32Div),
        "f32.min" => Some(F32Min), "f32.max" => Some(F32Max),
        "f32.copysign" => Some(F32Copysign),
        // f32 comparison
        "f32.eq" => Some(F32Eq), "f32.ne" => Some(F32Ne),
        "f32.lt" => Some(F32Lt), "f32.gt" => Some(F32Gt),
        "f32.le" => Some(F32Le), "f32.ge" => Some(F32Ge),

        // f64 arithmetic
        "f64.abs" => Some(F64Abs), "f64.neg" => Some(F64Neg),
        "f64.ceil" => Some(F64Ceil), "f64.floor" => Some(F64Floor),
        "f64.trunc" => Some(F64Trunc), "f64.nearest" => Some(F64Nearest),
        "f64.sqrt" => Some(F64Sqrt),
        "f64.add" => Some(F64Add), "f64.sub" => Some(F64Sub),
        "f64.mul" => Some(F64Mul), "f64.div" => Some(F64Div),
        "f64.min" => Some(F64Min), "f64.max" => Some(F64Max),
        "f64.copysign" => Some(F64Copysign),
        // f64 comparison
        "f64.eq" => Some(F64Eq), "f64.ne" => Some(F64Ne),
        "f64.lt" => Some(F64Lt), "f64.gt" => Some(F64Gt),
        "f64.le" => Some(F64Le), "f64.ge" => Some(F64Ge),

        // conversions
        "i32.wrap_i64" | "i32.wrap/i64" => Some(I32WrapI64),
        "i32.trunc_f32_s" | "i32.trunc_s/f32" => Some(I32TruncSF32),
        "i32.trunc_f32_u" | "i32.trunc_u/f32" => Some(I32TruncUF32),
        "i32.trunc_f64_s" | "i32.trunc_s/f64" => Some(I32TruncSF64),
        "i32.trunc_f64_u" | "i32.trunc_u/f64" => Some(I32TruncUF64),
        "i64.extend_i32_s" | "i64.extend_s/i32" => Some(I64ExtendSI32),
        "i64.extend_i32_u" | "i64.extend_u/i32" => Some(I64ExtendUI32),
        "i64.trunc_f32_s" | "i64.trunc_s/f32" => Some(I64TruncSF32),
        "i64.trunc_f32_u" | "i64.trunc_u/f32" => Some(I64TruncUF32),
        "i64.trunc_f64_s" | "i64.trunc_s/f64" => Some(I64TruncSF64),
        "i64.trunc_f64_u" | "i64.trunc_u/f64" => Some(I64TruncUF64),
        "f32.convert_i32_s" | "f32.convert_s/i32" => Some(F32ConvertSI32),
        "f32.convert_i32_u" | "f32.convert_u/i32" => Some(F32ConvertUI32),
        "f32.convert_i64_s" | "f32.convert_s/i64" => Some(F32ConvertSI64),
        "f32.convert_i64_u" | "f32.convert_u/i64" => Some(F32ConvertUI64),
        "f32.demote_f64" | "f32.demote/f64" => Some(F32DemoteF64),
        "f64.convert_i32_s" | "f64.convert_s/i32" => Some(F64ConvertSI32),
        "f64.convert_i32_u" | "f64.convert_u/i32" => Some(F64ConvertUI32),
        "f64.convert_i64_s" | "f64.convert_s/i64" => Some(F64ConvertSI64),
        "f64.convert_i64_u" | "f64.convert_u/i64" => Some(F64ConvertUI64),
        "f64.promote_f32" | "f64.promote/f32" => Some(F64PromoteF32),
        "i32.reinterpret_f32" | "i32.reinterpret/f32" => Some(I32ReinterpretF32),
        "i64.reinterpret_f64" | "i64.reinterpret/f64" => Some(I64ReinterpretF64),
        "f32.reinterpret_i32" | "f32.reinterpret/i32" => Some(F32ReinterpretI32),
        "f64.reinterpret_i64" | "f64.reinterpret/i64" => Some(F64ReinterpretI64),

        _ => None,
    }
}
