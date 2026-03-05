/// i32 arithmetic and comparison helpers for the execution engine.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

fn pop_i32(stack: &mut Vec<Value>) -> Result<i32, Trap> {
    match stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i32".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Execute an i32 unary, comparison, or arithmetic instruction.
pub fn exec_i32(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Unary ---
        Instruction::I32Eqz => {
            let a = pop_i32(stack)?;
            stack.push(Value::I32(if a == 0 { 1 } else { 0 }));
        }
        Instruction::I32Clz => {
            let a = pop_i32(stack)?;
            stack.push(Value::I32(a.leading_zeros() as i32));
        }
        Instruction::I32Ctz => {
            let a = pop_i32(stack)?;
            stack.push(Value::I32(a.trailing_zeros() as i32));
        }
        Instruction::I32Popcnt => {
            let a = pop_i32(stack)?;
            stack.push(Value::I32(a.count_ones() as i32));
        }

        // --- Binary comparison ---
        Instruction::I32Eq => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::I32Ne => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::I32LtS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::I32LtU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if (a as u32) < (b as u32) { 1 } else { 0 }));
        }
        Instruction::I32GtS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::I32GtU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if (a as u32) > (b as u32) { 1 } else { 0 }));
        }
        Instruction::I32LeS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::I32LeU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if (a as u32) <= (b as u32) { 1 } else { 0 }));
        }
        Instruction::I32GeS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }
        Instruction::I32GeU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(if (a as u32) >= (b as u32) { 1 } else { 0 }));
        }

        // --- Wrapping arithmetic ---
        Instruction::I32Add => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a.wrapping_add(b)));
        }
        Instruction::I32Sub => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a.wrapping_sub(b)));
        }
        Instruction::I32Mul => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a.wrapping_mul(b)));
        }

        // --- Division / remainder (may trap) ---
        Instruction::I32DivS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            if a == i32::MIN && b == -1 {
                return Err(Trap::IntegerOverflow);
            }
            stack.push(Value::I32(a.wrapping_div(b)));
        }
        Instruction::I32DivU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            stack.push(Value::I32(((a as u32) / (b as u32)) as i32));
        }
        Instruction::I32RemS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            // i32::MIN % -1 == 0 via wrapping_rem, no overflow trap.
            stack.push(Value::I32(a.wrapping_rem(b)));
        }
        Instruction::I32RemU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            stack.push(Value::I32(((a as u32) % (b as u32)) as i32));
        }

        // --- Bitwise ---
        Instruction::I32And => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a & b));
        }
        Instruction::I32Or => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a | b));
        }
        Instruction::I32Xor => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a ^ b));
        }

        // --- Shifts and rotations (shift amount mod 32) ---
        Instruction::I32Shl => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a.wrapping_shl(b as u32 % 32)));
        }
        Instruction::I32ShrS => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(a.wrapping_shr(b as u32 % 32)));
        }
        Instruction::I32ShrU => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32(((a as u32).wrapping_shr(b as u32 % 32)) as i32));
        }
        Instruction::I32Rotl => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32((a as u32).rotate_left(b as u32 % 32) as i32));
        }
        Instruction::I32Rotr => {
            let (b, a) = (pop_i32(stack)?, pop_i32(stack)?);
            stack.push(Value::I32((a as u32).rotate_right(b as u32 % 32) as i32));
        }

        _ => return Err(Trap::Other("not an i32 instruction".into())),
    }
    Ok(())
}
