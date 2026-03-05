//! Helper functions for i64 comparison and arithmetic instructions.

use crate::trap::Trap;
use crate::values::Value;

fn pop_i64(stack: &mut Vec<Value>) -> Result<i64, Trap> {
    match stack.pop() {
        Some(Value::I64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i64".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

fn push_bool(stack: &mut Vec<Value>, b: bool) {
    stack.push(Value::I32(if b { 1 } else { 0 }));
}

// ---- Comparison ----

pub fn i64_eqz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i64(stack)?;
    push_bool(stack, v == 0);
    Ok(())
}

pub fn i64_eq(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a == b); Ok(())
}

pub fn i64_ne(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a != b); Ok(())
}

pub fn i64_lt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a < b); Ok(())
}

pub fn i64_lt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, (a as u64) < (b as u64)); Ok(())
}

pub fn i64_gt_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a > b); Ok(())
}

pub fn i64_gt_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, (a as u64) > (b as u64)); Ok(())
}

pub fn i64_le_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a <= b); Ok(())
}

pub fn i64_le_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, (a as u64) <= (b as u64)); Ok(())
}

pub fn i64_ge_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, a >= b); Ok(())
}

pub fn i64_ge_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    push_bool(stack, (a as u64) >= (b as u64)); Ok(())
}

// ---- Unary arithmetic ----

pub fn i64_clz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i64(stack)?;
    stack.push(Value::I64(v.leading_zeros() as i64));
    Ok(())
}

pub fn i64_ctz(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i64(stack)?;
    stack.push(Value::I64(v.trailing_zeros() as i64));
    Ok(())
}

pub fn i64_popcnt(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let v = pop_i64(stack)?;
    stack.push(Value::I64(v.count_ones() as i64));
    Ok(())
}

// ---- Binary arithmetic ----

pub fn i64_add(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a.wrapping_add(b))); Ok(())
}

pub fn i64_sub(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a.wrapping_sub(b))); Ok(())
}

pub fn i64_mul(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a.wrapping_mul(b))); Ok(())
}

pub fn i64_div_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    if a == i64::MIN && b == -1 { return Err(Trap::IntegerOverflow); }
    stack.push(Value::I64(a.wrapping_div(b))); Ok(())
}

pub fn i64_div_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    stack.push(Value::I64(((a as u64) / (b as u64)) as i64)); Ok(())
}

pub fn i64_rem_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    if a == i64::MIN && b == -1 {
        stack.push(Value::I64(0));
    } else {
        stack.push(Value::I64(a.wrapping_rem(b)));
    }
    Ok(())
}

pub fn i64_rem_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    stack.push(Value::I64(((a as u64) % (b as u64)) as i64)); Ok(())
}

// ---- Bitwise ----

pub fn i64_and(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a & b)); Ok(())
}

pub fn i64_or(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a | b)); Ok(())
}

pub fn i64_xor(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a ^ b)); Ok(())
}

// ---- Shifts and rotates (shift amount mod 64) ----

pub fn i64_shl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a.wrapping_shl((b as u64 % 64) as u32))); Ok(())
}

pub fn i64_shr_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(a.wrapping_shr((b as u64 % 64) as u32))); Ok(())
}

pub fn i64_shr_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64(((a as u64).wrapping_shr((b as u64 % 64) as u32)) as i64)); Ok(())
}

pub fn i64_rotl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64((a as u64).rotate_left((b as u64 % 64) as u32) as i64)); Ok(())
}

pub fn i64_rotr(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i64(stack)?; let a = pop_i64(stack)?;
    stack.push(Value::I64((a as u64).rotate_right((b as u64 % 64) as u32) as i64)); Ok(())
}
