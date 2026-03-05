/// Binary arithmetic operations for i64.

use crate::exec_i64::pop2_i64;
use crate::trap::Trap;
use crate::values::Value;

pub fn i64_add(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a.wrapping_add(b)));
    Ok(())
}

pub fn i64_sub(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a.wrapping_sub(b)));
    Ok(())
}

pub fn i64_mul(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a.wrapping_mul(b)));
    Ok(())
}

pub fn i64_div_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    if a == i64::MIN && b == -1 { return Err(Trap::IntegerOverflow); }
    stack.push(Value::I64(a.wrapping_div(b)));
    Ok(())
}

pub fn i64_div_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    stack.push(Value::I64(((a as u64) / (b as u64)) as i64));
    Ok(())
}

pub fn i64_rem_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    stack.push(Value::I64(a.wrapping_rem(b)));
    Ok(())
}

pub fn i64_rem_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    if b == 0 { return Err(Trap::IntegerDivideByZero); }
    stack.push(Value::I64(((a as u64) % (b as u64)) as i64));
    Ok(())
}

pub fn i64_and(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a & b));
    Ok(())
}

pub fn i64_or(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a | b));
    Ok(())
}

pub fn i64_xor(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a ^ b));
    Ok(())
}

pub fn i64_shl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a.wrapping_shl((b as u64 % 64) as u32)));
    Ok(())
}

pub fn i64_shr_s(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(a.wrapping_shr((b as u64 % 64) as u32)));
    Ok(())
}

pub fn i64_shr_u(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64(((a as u64).wrapping_shr((b as u64 % 64) as u32)) as i64));
    Ok(())
}

pub fn i64_rotl(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64((a as u64).rotate_left((b as u64 % 64) as u32) as i64));
    Ok(())
}

pub fn i64_rotr(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let (a, b) = pop2_i64(stack)?;
    stack.push(Value::I64((a as u64).rotate_right((b as u64 % 64) as u32) as i64));
    Ok(())
}
