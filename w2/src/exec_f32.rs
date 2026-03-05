//! Helper functions for f32 arithmetic and comparison instructions.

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

fn push_bool(stack: &mut Vec<Value>, b: bool) {
    stack.push(Value::I32(if b { 1 } else { 0 }));
}

/// Round to nearest even. Uses the intrinsic when available, otherwise
/// manual implementation following IEEE 754 round-ties-to-even.
fn nearest(v: f32) -> f32 {
    // If NaN or infinite, return as-is.
    if v.is_nan() || v.is_infinite() {
        return v;
    }
    let rounded = v.round();
    // round() rounds ties away from zero; we need ties to even.
    // A tie occurs when the fractional part is exactly 0.5.
    let diff = (v - rounded).abs();
    if diff == 0.0 {
        // No tie — already integral.
        rounded
    } else {
        // Check for exact tie: fract is ±0.5.
        let frac = v - v.trunc();
        if frac.abs() == 0.5 {
            // Round to even: if rounded is odd, pick the other.
            let trunc = v.trunc();
            if trunc as i64 % 2 == 0 {
                trunc
            } else {
                rounded
            }
        } else {
            rounded
        }
    }
}

/// Wasm spec f32.min: propagate NaN, -0 < +0, otherwise min.
fn wasm_f32_min(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        return f32::NAN;
    }
    if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() || b.is_sign_negative() {
            return -0.0_f32;
        }
    }
    a.min(b)
}

/// Wasm spec f32.max: propagate NaN, +0 > -0, otherwise max.
fn wasm_f32_max(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        return f32::NAN;
    }
    if a == 0.0 && b == 0.0 {
        if a.is_sign_positive() || b.is_sign_positive() {
            return 0.0_f32;
        }
    }
    a.max(b)
}

pub fn exec_f32(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // ---- Unary ----
        Instruction::F32Abs => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.abs()));
        }
        Instruction::F32Neg => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(-v));
        }
        Instruction::F32Ceil => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.ceil()));
        }
        Instruction::F32Floor => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.floor()));
        }
        Instruction::F32Trunc => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.trunc()));
        }
        Instruction::F32Nearest => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(nearest(v)));
        }
        Instruction::F32Sqrt => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.sqrt()));
        }

        // ---- Binary arithmetic ----
        Instruction::F32Add => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a + b));
        }
        Instruction::F32Sub => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a - b));
        }
        Instruction::F32Mul => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a * b));
        }
        Instruction::F32Div => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a / b));
        }
        Instruction::F32Min => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(wasm_f32_min(a, b)));
        }
        Instruction::F32Max => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(wasm_f32_max(a, b)));
        }
        Instruction::F32Copysign => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            stack.push(Value::F32(a.copysign(b)));
        }

        // ---- Comparison (push I32 0 or 1) ----
        Instruction::F32Eq => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a == b);
        }
        Instruction::F32Ne => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a != b);
        }
        Instruction::F32Lt => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a < b);
        }
        Instruction::F32Gt => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a > b);
        }
        Instruction::F32Le => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a <= b);
        }
        Instruction::F32Ge => {
            let b = pop_f32(stack)?;
            let a = pop_f32(stack)?;
            push_bool(stack, a >= b);
        }

        _ => return Err(Trap::Other("not an f32 instruction".into())),
    }
    Ok(())
}
