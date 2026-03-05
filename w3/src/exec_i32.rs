/// Helper functions for i32 arithmetic and comparison instructions.

use crate::trap::Trap;
use crate::values::Value;

/// Pop one i32 from the stack.
pub fn pop_i32(stack: &mut Vec<Value>) -> Result<i32, Trap> {
    match stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i32 on stack".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Pop two i32s: returns (first_popped_becomes_rhs, second_popped_becomes_lhs).
pub fn pop2_i32(stack: &mut Vec<Value>) -> Result<(i32, i32), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    Ok((a, b))
}

// ---- Comparison helpers ----

pub fn i32_eqz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i32(stack)?;
    stack.push(Value::I32(if v == 0 { 1 } else { 0 }));
    Ok(())
}

pub fn i32_eq(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a == b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_ne(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a != b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_lt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a < b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_lt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if (a as u32) < (b as u32) { 1 } else { 0 }));
    Ok(())
}

pub fn i32_gt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a > b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_gt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if (a as u32) > (b as u32) { 1 } else { 0 }));
    Ok(())
}

pub fn i32_le_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a <= b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_le_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if (a as u32) <= (b as u32) { 1 } else { 0 }));
    Ok(())
}

pub fn i32_ge_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if a >= b { 1 } else { 0 }));
    Ok(())
}

pub fn i32_ge_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i32(stack)?;
    stack.push(Value::I32(if (a as u32) >= (b as u32) { 1 } else { 0 }));
    Ok(())
}

// ---- Unary arithmetic ----

pub fn i32_clz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i32(stack)?;
    stack.push(Value::I32(v.leading_zeros() as i32));
    Ok(())
}

pub fn i32_ctz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i32(stack)?;
    stack.push(Value::I32(v.trailing_zeros() as i32));
    Ok(())
}

pub fn i32_popcnt(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i32(stack)?;
    stack.push(Value::I32(v.count_ones() as i32));
    Ok(())
}

// ---- Binary arithmetic (in exec_i32_aux) ----

pub use crate::exec_i32_aux::*;
