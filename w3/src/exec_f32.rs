/// Helper functions for f32 arithmetic and comparison instructions.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

/// Pop one f32 from the stack.
fn pop_f32(stack: &mut Vec<Value>) -> Result<f32, Trap> {
    match stack.pop() {
        Some(Value::F32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f32 on stack".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Pop two f32s: returns (lhs, rhs) where rhs was on top.
fn pop2_f32(stack: &mut Vec<Value>) -> Result<(f32, f32), Trap> {
    let b = pop_f32(stack)?;
    let a = pop_f32(stack)?;
    Ok((a, b))
}

/// Wasm nearest: round to nearest, ties to even.
fn wasm_nearest(v: f32) -> f32 {
    if v.is_nan() {
        return v;
    }
    let rounded = v.round();
    // Check tie case: fractional part is exactly 0.5
    if (v - rounded).abs() == 0.0 {
        return rounded;
    }
    let diff = v - v.floor();
    if (diff - 0.5_f32).abs() < f32::EPSILON {
        // Tie: round to even
        let floor = v.floor();
        let ceil = v.ceil();
        if floor as i64 % 2 == 0 { floor } else { ceil }
    } else {
        rounded
    }
}

/// Wasm f32.min: propagate NaN, -0 < +0.
fn wasm_min(a: f32, b: f32) -> f32 {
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

/// Wasm f32.max: propagate NaN, +0 > -0.
fn wasm_max(a: f32, b: f32) -> f32 {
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

/// Execute an f32 instruction on the given operand stack.
pub fn exec_f32(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // Unary ops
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
            stack.push(Value::F32(wasm_nearest(v)));
        }
        Instruction::F32Sqrt => {
            let v = pop_f32(stack)?;
            stack.push(Value::F32(v.sqrt()));
        }

        // Binary arithmetic ops
        Instruction::F32Add => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(a + b));
        }
        Instruction::F32Sub => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(a - b));
        }
        Instruction::F32Mul => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(a * b));
        }
        Instruction::F32Div => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(a / b));
        }
        Instruction::F32Min => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(wasm_min(a, b)));
        }
        Instruction::F32Max => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(wasm_max(a, b)));
        }
        Instruction::F32Copysign => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::F32(a.copysign(b)));
        }

        // Comparison ops → push I32(0) or I32(1)
        Instruction::F32Eq => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::F32Ne => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::F32Lt => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::F32Gt => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::F32Le => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::F32Ge => {
            let (a, b) = pop2_f32(stack)?;
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }

        _ => return Err(Trap::Other("not an f32 instruction".into())),
    }
    Ok(())
}
