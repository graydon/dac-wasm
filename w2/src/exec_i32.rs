//! Helper functions for i32 comparison and arithmetic instructions.

use crate::trap::Trap;
use crate::values::Value;

// Re-export functions moved to exec_i32_aux.
pub use crate::exec_i32_aux::{
    i32_add, i32_sub, i32_mul, i32_div_s, i32_div_u, i32_rem_s, i32_rem_u,
    i32_and, i32_or, i32_xor, i32_shl, i32_shr_s, i32_shr_u, i32_rotl, i32_rotr,
};

pub(crate) fn pop_i32(stack: &mut Vec<Value>) -> Result<i32, Trap> {
    match stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i32".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

fn push_bool(stack: &mut Vec<Value>, b: bool) {
    stack.push(Value::I32(if b { 1 } else { 0 }));
}

// ---- Comparison ----

pub fn i32_eqz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i32(stack)?;
    push_bool(stack, v == 0);
    Ok(())
}

pub fn i32_eq(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a == b);
    Ok(())
}

pub fn i32_ne(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a != b);
    Ok(())
}

pub fn i32_lt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a < b);
    Ok(())
}

pub fn i32_lt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, (a as u32) < (b as u32));
    Ok(())
}

pub fn i32_gt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a > b);
    Ok(())
}

pub fn i32_gt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, (a as u32) > (b as u32));
    Ok(())
}

pub fn i32_le_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a <= b);
    Ok(())
}

pub fn i32_le_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, (a as u32) <= (b as u32));
    Ok(())
}

pub fn i32_ge_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, a >= b);
    Ok(())
}

pub fn i32_ge_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    push_bool(stack, (a as u32) >= (b as u32));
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


