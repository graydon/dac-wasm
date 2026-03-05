/// Helper functions for f64 arithmetic and comparison instructions.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

/// Pop one f64 from the stack.
fn pop_f64(stack: &mut Vec<Value>) -> Result<f64, Trap> {
    match stack.pop() {
        Some(Value::F64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected f64 on stack".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Pop two f64s: returns (lhs, rhs) where rhs was on top.
fn pop2_f64(stack: &mut Vec<Value>) -> Result<(f64, f64), Trap> {
    let b = pop_f64(stack)?;
    let a = pop_f64(stack)?;
    Ok((a, b))
}

/// Wasm nearest: round to nearest, ties to even.
fn wasm_nearest(v: f64) -> f64 {
    if v.is_nan() {
        return v;
    }
    let rounded = v.round();
    if (v - rounded).abs() == 0.0 {
        return rounded;
    }
    let diff = v - v.floor();
    if (diff - 0.5_f64).abs() < f64::EPSILON {
        let floor = v.floor();
        let ceil = v.ceil();
        if floor as i64 % 2 == 0 { floor } else { ceil }
    } else {
        rounded
    }
}

/// Wasm f64.min: propagate NaN, -0 < +0.
fn wasm_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        if a.is_sign_negative() || b.is_sign_negative() {
            return -0.0_f64;
        }
    }
    a.min(b)
}

/// Wasm f64.max: propagate NaN, +0 > -0.
fn wasm_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        if a.is_sign_positive() || b.is_sign_positive() {
            return 0.0_f64;
        }
    }
    a.max(b)
}

/// Execute an f64 instruction on the given operand stack.
pub fn exec_f64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // Unary ops
        Instruction::F64Abs => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.abs()));
        }
        Instruction::F64Neg => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(-v));
        }
        Instruction::F64Ceil => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.ceil()));
        }
        Instruction::F64Floor => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.floor()));
        }
        Instruction::F64Trunc => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.trunc()));
        }
        Instruction::F64Nearest => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(wasm_nearest(v)));
        }
        Instruction::F64Sqrt => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.sqrt()));
        }

        // Binary arithmetic ops
        Instruction::F64Add => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(a + b));
        }
        Instruction::F64Sub => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(a - b));
        }
        Instruction::F64Mul => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(a * b));
        }
        Instruction::F64Div => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(a / b));
        }
        Instruction::F64Min => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(wasm_min(a, b)));
        }
        Instruction::F64Max => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(wasm_max(a, b)));
        }
        Instruction::F64Copysign => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::F64(a.copysign(b)));
        }

        // Comparison ops → push I32(0) or I32(1)
        Instruction::F64Eq => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::F64Ne => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::F64Lt => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::F64Gt => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::F64Le => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::F64Ge => {
            let (a, b) = pop2_f64(stack)?;
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }

        _ => return Err(Trap::Other("not an f64 instruction".into())),
    }
    Ok(())
}
