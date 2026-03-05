/// Type conversion and reinterpretation instructions for the execution engine.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

fn pop_i32(stack: &mut Vec<Value>) -> Result<i32, Trap> {
    match stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i32".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

fn pop_i64(stack: &mut Vec<Value>) -> Result<i64, Trap> {
    match stack.pop() {
        Some(Value::I64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i64".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

fn pop_f32(stack: &mut Vec<Value>) -> Result<f32, Trap> {
    match stack.pop() {
        Some(Value::F32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f32".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

fn pop_f64(stack: &mut Vec<Value>) -> Result<f64, Trap> {
    match stack.pop() {
        Some(Value::F64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f64".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Execute a conversion/reinterpretation instruction.
pub fn exec_conv(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Wraps / extends ---
        Instruction::I32WrapI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::I32((v as u32) as i32));
        }
        Instruction::I64ExtendSI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::I64(v as i64));
        }
        Instruction::I64ExtendUI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::I64((v as u32) as u64 as i64));
        }

        // --- Truncate float to int (trapping) ---
        Instruction::I32TruncSF32 => {
            let v = pop_f32(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < (i32::MIN as f32) || t > (i32::MAX as f32) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I32(t as i32));
        }
        Instruction::I32TruncUF32 => {
            let v = pop_f32(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < 0.0 || t > (u32::MAX as f32) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I32((t as u32) as i32));
        }
        Instruction::I32TruncSF64 => {
            let v = pop_f64(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < (i32::MIN as f64) || t > (i32::MAX as f64) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I32(t as i32));
        }
        Instruction::I32TruncUF64 => {
            let v = pop_f64(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < 0.0 || t > (u32::MAX as f64) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I32((t as u32) as i32));
        }
        Instruction::I64TruncSF32 => {
            let v = pop_f32(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < (i64::MIN as f32) || t > (i64::MAX as f32) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I64(t as i64));
        }
        Instruction::I64TruncUF32 => {
            let v = pop_f32(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < 0.0 || t > (u64::MAX as f32) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I64((t as u64) as i64));
        }
        Instruction::I64TruncSF64 => {
            let v = pop_f64(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < (i64::MIN as f64) || t > (i64::MAX as f64) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I64(t as i64));
        }
        Instruction::I64TruncUF64 => {
            let v = pop_f64(stack)?;
            if v.is_nan() { return Err(Trap::InvalidConversionToInteger); }
            let t = v.trunc();
            if t < 0.0 || t > (u64::MAX as f64) { return Err(Trap::IntegerOverflow); }
            stack.push(Value::I64((t as u64) as i64));
        }

        // --- Convert int to float ---
        Instruction::F32ConvertSI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::F32(v as f32));
        }
        Instruction::F32ConvertUI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::F32((v as u32) as f32));
        }
        Instruction::F32ConvertSI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::F32(v as f32));
        }
        Instruction::F32ConvertUI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::F32((v as u64) as f32));
        }
        Instruction::F64ConvertSI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::F64(v as f64));
        }
        Instruction::F64ConvertUI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::F64((v as u32) as f64));
        }
        Instruction::F64ConvertSI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::F64(v as f64));
        }
        Instruction::F64ConvertUI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::F64((v as u64) as f64));
        }

        // --- Demote / promote ---
        Instruction::F32DemoteF64 => {
            let v = pop_f64(stack)?;
            stack.push(Value::F32(v as f32));
        }
        Instruction::F64PromoteF32 => {
            let v = pop_f32(stack)?;
            stack.push(Value::F64(v as f64));
        }

        // --- Reinterpret ---
        Instruction::I32ReinterpretF32 => {
            let v = pop_f32(stack)?;
            stack.push(Value::I32(v.to_bits() as i32));
        }
        Instruction::I64ReinterpretF64 => {
            let v = pop_f64(stack)?;
            stack.push(Value::I64(v.to_bits() as i64));
        }
        Instruction::F32ReinterpretI32 => {
            let v = pop_i32(stack)?;
            stack.push(Value::F32(f32::from_bits(v as u32)));
        }
        Instruction::F64ReinterpretI64 => {
            let v = pop_i64(stack)?;
            stack.push(Value::F64(f64::from_bits(v as u64)));
        }

        _ => unreachable!(),
    }
    Ok(())
}
