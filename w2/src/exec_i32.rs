//! Helper functions for i32 comparison and arithmetic instructions.

use crate::trap::Trap;
use crate::values::Value;

fn pop_i32(stack: &mut Vec<Value>) -> Result<i32, Trap> {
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

// ---- Binary arithmetic ----

pub fn i32_add(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a.wrapping_add(b)));
    Ok(())
}

pub fn i32_sub(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a.wrapping_sub(b)));
    Ok(())
}

pub fn i32_mul(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a.wrapping_mul(b)));
    Ok(())
}

pub fn i32_div_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    if b == 0 {
        return Err(Trap::IntegerDivideByZero);
    }
    if a == i32::MIN && b == -1 {
        return Err(Trap::IntegerOverflow);
    }
    stack.push(Value::I32(a.wrapping_div(b)));
    Ok(())
}

pub fn i32_div_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    if b == 0 {
        return Err(Trap::IntegerDivideByZero);
    }
    stack.push(Value::I32(((a as u32) / (b as u32)) as i32));
    Ok(())
}

pub fn i32_rem_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    if b == 0 {
        return Err(Trap::IntegerDivideByZero);
    }
    if a == i32::MIN && b == -1 {
        stack.push(Value::I32(0));
    } else {
        stack.push(Value::I32(a.wrapping_rem(b)));
    }
    Ok(())
}

pub fn i32_rem_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    if b == 0 {
        return Err(Trap::IntegerDivideByZero);
    }
    stack.push(Value::I32(((a as u32) % (b as u32)) as i32));
    Ok(())
}

// ---- Bitwise ----

pub fn i32_and(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a & b));
    Ok(())
}

pub fn i32_or(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a | b));
    Ok(())
}

pub fn i32_xor(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a ^ b));
    Ok(())
}

// ---- Shifts and rotates (shift amount mod 32) ----

pub fn i32_shl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a.wrapping_shl((b as u32) % 32)));
    Ok(())
}

pub fn i32_shr_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(a.wrapping_shr((b as u32) % 32)));
    Ok(())
}

pub fn i32_shr_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32(((a as u32).wrapping_shr((b as u32) % 32)) as i32));
    Ok(())
}

pub fn i32_rotl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32((a as u32).rotate_left((b as u32) % 32) as i32));
    Ok(())
}

pub fn i32_rotr(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let b = pop_i32(stack)?;
    let a = pop_i32(stack)?;
    stack.push(Value::I32((a as u32).rotate_right((b as u32) % 32) as i32));
    Ok(())
}
