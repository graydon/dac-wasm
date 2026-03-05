//! Auxiliary i32 operations — binary arithmetic, bitwise, shifts and rotates.

use crate::trap::Trap;
use crate::values::Value;
use crate::exec_i32::pop_i32;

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
