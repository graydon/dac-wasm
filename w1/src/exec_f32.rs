/// f32 arithmetic and comparison helpers for the execution engine.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

fn pop_f32(stack: &mut Vec<Value>) -> Result<f32, Trap> {
    match stack.pop() {
        Some(Value::F32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f32".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Nearest-even rounding (IEEE 754 roundTiesToEven).
fn nearest(v: f32) -> f32 {
    if v.is_nan() {
        return v;
    }
    let round = v.round();
    // Break ties to even: when fractional part is exactly 0.5
    let diff = (v - round).abs();
    if diff == 0.5 && round % 2.0 != 0.0 {
        // round was odd, move toward even
        if v > 0.0 { round - 1.0 } else { round + 1.0 }
    } else {
        round
    }
}

/// Wasm-spec f32.min: propagate NaN, prefer -0.0 over +0.0.
fn wasm_f32_min(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() || b.is_sign_negative() { -0.0_f32 } else { 0.0_f32 }
    } else {
        a.min(b)
    }
}

/// Wasm-spec f32.max: propagate NaN, prefer +0.0 over -0.0.
fn wasm_f32_max(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_positive() || b.is_sign_positive() { 0.0_f32 } else { -0.0_f32 }
    } else {
        a.max(b)
    }
}

fn copysign(a: f32, b: f32) -> f32 {
    f32::from_bits((a.to_bits() & 0x7FFF_FFFF) | (b.to_bits() & 0x8000_0000))
}

/// Execute an f32 unary, comparison, or arithmetic instruction.
pub fn exec_f32(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Unary ---
        Instruction::F32Abs => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.abs()));
        }
        Instruction::F32Neg => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(-a));
        }
        Instruction::F32Ceil => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.ceil()));
        }
        Instruction::F32Floor => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.floor()));
        }
        Instruction::F32Trunc => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.trunc()));
        }
        Instruction::F32Nearest => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(nearest(a)));
        }
        Instruction::F32Sqrt => {
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.sqrt()));
        }

        // --- Binary arithmetic ---
        Instruction::F32Add => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(a + b));
        }
        Instruction::F32Sub => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(a - b));
        }
        Instruction::F32Mul => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(a * b));
        }
        Instruction::F32Div => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(a / b));
        }
        Instruction::F32Min => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(wasm_f32_min(a, b)));
        }
        Instruction::F32Max => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(wasm_f32_max(a, b)));
        }
        Instruction::F32Copysign => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::F32(copysign(a, b)));
        }

        // --- Comparisons (push i32 0 or 1) ---
        Instruction::F32Eq => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::F32Ne => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::F32Lt => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::F32Gt => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::F32Le => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::F32Ge => {
            let (b, a) = (pop_f32(stack)?, pop_f32(stack)?);
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }

        _ => return Err(Trap::Other(format!("not an f32 instruction: {:?}", instr))),
    }
    Ok(())
}
