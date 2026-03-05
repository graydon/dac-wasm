//! Helper functions for f64 arithmetic and comparison instructions.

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

fn push_bool(stack: &mut Vec<Value>, b: bool) {
    stack.push(Value::I32(if b { 1 } else { 0 }));
}

/// Round to nearest even (IEEE 754 round-ties-to-even).
fn nearest(v: f64) -> f64 {
    if v.is_nan() || v.is_infinite() {
        return v;
    }
    let rounded = v.round();
    let frac = v - v.trunc();
    if frac.abs() == 0.5 {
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

/// Wasm spec f64.min: propagate NaN, -0 < +0, otherwise min.
fn wasm_f64_min(a: f64, b: f64) -> f64 {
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

/// Wasm spec f64.max: propagate NaN, +0 > -0, otherwise max.
fn wasm_f64_max(a: f64, b: f64) -> f64 {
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

pub fn exec_f64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // ---- Unary ----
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
            stack.push(Value::F64(nearest(v)));
        }
        Instruction::F64Sqrt => {
            let v = pop_f64(stack)?;
            stack.push(Value::F64(v.sqrt()));
        }

        // ---- Binary arithmetic ----
        Instruction::F64Add => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a + b));
        }
        Instruction::F64Sub => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a - b));
        }
        Instruction::F64Mul => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a * b));
        }
        Instruction::F64Div => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a / b));
        }
        Instruction::F64Min => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(wasm_f64_min(a, b)));
        }
        Instruction::F64Max => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(wasm_f64_max(a, b)));
        }
        Instruction::F64Copysign => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            stack.push(Value::F64(a.copysign(b)));
        }

        // ---- Comparison (push I32 0 or 1) ----
        Instruction::F64Eq => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a == b);
        }
        Instruction::F64Ne => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a != b);
        }
        Instruction::F64Lt => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a < b);
        }
        Instruction::F64Gt => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a > b);
        }
        Instruction::F64Le => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a <= b);
        }
        Instruction::F64Ge => {
            let b = pop_f64(stack)?;
            let a = pop_f64(stack)?;
            push_bool(stack, a >= b);
        }

        _ => return Err(Trap::Other("not an f64 instruction".into())),
    }
    Ok(())
}
