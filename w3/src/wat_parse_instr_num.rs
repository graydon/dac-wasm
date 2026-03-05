use crate::instruction::Instruction;

/// Map a WAT keyword string to a simple (no-operand) Instruction variant.
pub fn keyword_to_instruction(kw: &str) -> Option<Instruction> {
    use Instruction::*;
    let inst = match kw {
        "nop" => Nop, "unreachable" => Unreachable, "return" => Return,
        "drop" => Drop, "select" => Select,
        "memory.size" | "current_memory" => CurrentMemory,
        "memory.grow" | "grow_memory" => GrowMemory,
        // i32 cmp
        "i32.eqz" => I32Eqz, "i32.eq" => I32Eq, "i32.ne" => I32Ne,
        "i32.lt_s" => I32LtS, "i32.lt_u" => I32LtU,
        "i32.gt_s" => I32GtS, "i32.gt_u" => I32GtU,
        "i32.le_s" => I32LeS, "i32.le_u" => I32LeU,
        "i32.ge_s" => I32GeS, "i32.ge_u" => I32GeU,
        // i32 arith
        "i32.clz" => I32Clz, "i32.ctz" => I32Ctz, "i32.popcnt" => I32Popcnt,
        "i32.add" => I32Add, "i32.sub" => I32Sub, "i32.mul" => I32Mul,
        "i32.div_s" => I32DivS, "i32.div_u" => I32DivU,
        "i32.rem_s" => I32RemS, "i32.rem_u" => I32RemU,
        "i32.and" => I32And, "i32.or" => I32Or, "i32.xor" => I32Xor,
        "i32.shl" => I32Shl, "i32.shr_s" => I32ShrS, "i32.shr_u" => I32ShrU,
        "i32.rotl" => I32Rotl, "i32.rotr" => I32Rotr,
        // i64 cmp
        "i64.eqz" => I64Eqz, "i64.eq" => I64Eq, "i64.ne" => I64Ne,
        "i64.lt_s" => I64LtS, "i64.lt_u" => I64LtU,
        "i64.gt_s" => I64GtS, "i64.gt_u" => I64GtU,
        "i64.le_s" => I64LeS, "i64.le_u" => I64LeU,
        "i64.ge_s" => I64GeS, "i64.ge_u" => I64GeU,
        // i64 arith
        "i64.clz" => I64Clz, "i64.ctz" => I64Ctz, "i64.popcnt" => I64Popcnt,
        "i64.add" => I64Add, "i64.sub" => I64Sub, "i64.mul" => I64Mul,
        "i64.div_s" => I64DivS, "i64.div_u" => I64DivU,
        "i64.rem_s" => I64RemS, "i64.rem_u" => I64RemU,
        "i64.and" => I64And, "i64.or" => I64Or, "i64.xor" => I64Xor,
        "i64.shl" => I64Shl, "i64.shr_s" => I64ShrS, "i64.shr_u" => I64ShrU,
        "i64.rotl" => I64Rotl, "i64.rotr" => I64Rotr,
        // f32 ops
        "f32.abs" => F32Abs, "f32.neg" => F32Neg,
        "f32.ceil" => F32Ceil, "f32.floor" => F32Floor,
        "f32.trunc" => F32Trunc, "f32.nearest" => F32Nearest, "f32.sqrt" => F32Sqrt,
        "f32.add" => F32Add, "f32.sub" => F32Sub, "f32.mul" => F32Mul,
        "f32.div" => F32Div, "f32.min" => F32Min, "f32.max" => F32Max,
        "f32.copysign" => F32Copysign,
        // f32 cmp
        "f32.eq" => F32Eq, "f32.ne" => F32Ne,
        "f32.lt" => F32Lt, "f32.gt" => F32Gt, "f32.le" => F32Le, "f32.ge" => F32Ge,
        // f64 ops
        "f64.abs" => F64Abs, "f64.neg" => F64Neg,
        "f64.ceil" => F64Ceil, "f64.floor" => F64Floor,
        "f64.trunc" => F64Trunc, "f64.nearest" => F64Nearest, "f64.sqrt" => F64Sqrt,
        "f64.add" => F64Add, "f64.sub" => F64Sub, "f64.mul" => F64Mul,
        "f64.div" => F64Div, "f64.min" => F64Min, "f64.max" => F64Max,
        "f64.copysign" => F64Copysign,
        // f64 cmp
        "f64.eq" => F64Eq, "f64.ne" => F64Ne,
        "f64.lt" => F64Lt, "f64.gt" => F64Gt, "f64.le" => F64Le, "f64.ge" => F64Ge,
        // conversions — new underscore syntax
        "i32.wrap_i64" => I32WrapI64,
        "i32.trunc_f32_s" => I32TruncSF32, "i32.trunc_f32_u" => I32TruncUF32,
        "i32.trunc_f64_s" => I32TruncSF64, "i32.trunc_f64_u" => I32TruncUF64,
        "i64.extend_i32_s" => I64ExtendSI32, "i64.extend_i32_u" => I64ExtendUI32,
        "i64.trunc_f32_s" => I64TruncSF32, "i64.trunc_f32_u" => I64TruncUF32,
        "i64.trunc_f64_s" => I64TruncSF64, "i64.trunc_f64_u" => I64TruncUF64,
        "f32.convert_i32_s" => F32ConvertSI32, "f32.convert_i32_u" => F32ConvertUI32,
        "f32.convert_i64_s" => F32ConvertSI64, "f32.convert_i64_u" => F32ConvertUI64,
        "f32.demote_f64" => F32DemoteF64,
        "f64.convert_i32_s" => F64ConvertSI32, "f64.convert_i32_u" => F64ConvertUI32,
        "f64.convert_i64_s" => F64ConvertSI64, "f64.convert_i64_u" => F64ConvertUI64,
        "f64.promote_f32" => F64PromoteF32,
        // conversions — old slash syntax
        "i32.wrap/i64" => I32WrapI64,
        "i32.trunc_s/f32" => I32TruncSF32, "i32.trunc_u/f32" => I32TruncUF32,
        "i32.trunc_s/f64" => I32TruncSF64, "i32.trunc_u/f64" => I32TruncUF64,
        "i64.extend_s/i32" => I64ExtendSI32, "i64.extend_u/i32" => I64ExtendUI32,
        "i64.trunc_s/f32" => I64TruncSF32, "i64.trunc_u/f32" => I64TruncUF32,
        "i64.trunc_s/f64" => I64TruncSF64, "i64.trunc_u/f64" => I64TruncUF64,
        "f32.convert_s/i32" => F32ConvertSI32, "f32.convert_u/i32" => F32ConvertUI32,
        "f32.convert_s/i64" => F32ConvertSI64, "f32.convert_u/i64" => F32ConvertUI64,
        "f32.demote/f64" => F32DemoteF64,
        "f64.convert_s/i32" => F64ConvertSI32, "f64.convert_u/i32" => F64ConvertUI32,
        "f64.convert_s/i64" => F64ConvertSI64, "f64.convert_u/i64" => F64ConvertUI64,
        "f64.promote/f32" => F64PromoteF32,
        // reinterpret — both syntaxes
        "i32.reinterpret_f32" | "i32.reinterpret/f32" => I32ReinterpretF32,
        "i64.reinterpret_f64" | "i64.reinterpret/f64" => I64ReinterpretF64,
        "f32.reinterpret_i32" | "f32.reinterpret/i32" => F32ReinterpretI32,
        "f64.reinterpret_i64" | "f64.reinterpret/i64" => F64ReinterpretI64,
        _ => return None,
    };
    Some(inst)
}
