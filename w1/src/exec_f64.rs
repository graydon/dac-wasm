/// f64 arithmetic and comparison helpers for the execution engine.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

fn pop_f64(stack: &mut Vec<Value>) -> Result<f64, Trap> {
    match stack.pop() {
        Some(Value::F64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f64".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Nearest-even rounding (IEEE 754 roundTiesToEven).
fn nearest(v: f64) -> f64 {
    if v.is_nan() {
        return v;
    }
    let round = v.round();
    let diff = (v - round).abs();
    if diff == 0.5 && round % 2.0 != 0.0 {
        if v > 0.0 { round - 1.0 } else { round + 1.0 }
    } else {
        round
    }
}

/// Wasm-spec f64.min: propagate NaN, prefer -0.0 over +0.0.
fn wasm_f64_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() || b.is_sign_negative() { -0.0_f64 } else { 0.0_f64 }
    } else {
        a.min(b)
    }
}

/// Wasm-spec f64.max: propagate NaN, prefer +0.0 over -0.0.
fn wasm_f64_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 {
        if a.is_sign_positive() || b.is_sign_positive() { 0.0_f64 } else { -0.0_f64 }
    } else {
        a.max(b)
    }
}

fn copysign(a: f64, b: f64) -> f64 {
    f64::from_bits((a.to_bits() & 0x7FFF_FFFF_FFFF_FFFF) | (b.to_bits() & 0x8000_0000_0000_0000))
}

/// Execute an f64 unary, comparison, or arithmetic instruction.
pub fn exec_f64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Unary ---
        Instruction::F64Abs => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.abs()));
        }
        Instruction::F64Neg => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(-a));
        }
        Instruction::F64Ceil => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.ceil()));
        }
        Instruction::F64Floor => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.floor()));
        }
        Instruction::F64Trunc => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.trunc()));
        }
        Instruction::F64Nearest => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(nearest(a)));
        }
        Instruction::F64Sqrt => {
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.sqrt()));
        }

        // --- Binary arithmetic ---
        Instruction::F64Add => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(a + b));
        }
        Instruction::F64Sub => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(a - b));
        }
        Instruction::F64Mul => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(a * b));
        }
        Instruction::F64Div => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(a / b));
        }
        Instruction::F64Min => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(wasm_f64_min(a, b)));
        }
        Instruction::F64Max => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(wasm_f64_max(a, b)));
        }
        Instruction::F64Copysign => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::F64(copysign(a, b)));
        }

        // --- Comparisons (push i32 0 or 1) ---
        Instruction::F64Eq => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::F64Ne => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::F64Lt => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::F64Gt => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::F64Le => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::F64Ge => {
            let (b, a) = (pop_f64(stack)?, pop_f64(stack)?);
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }

        _ => return Err(Trap::Other(format!("not an f64 instruction: {:?}", instr))),
    }
    Ok(())
}
