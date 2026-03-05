/// i64 arithmetic and comparison helpers for the execution engine.

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

fn pop_i64(stack: &mut Vec<Value>) -> Result<i64, Trap> {
    match stack.pop() {
        Some(Value::I64(v)) => Ok(v),
        Some(_) => Err(Trap::Other("expected i64".into())),
        None => Err(Trap::Other("stack underflow".into())),
    }
}

/// Execute an i64 unary, comparison, or arithmetic instruction.
pub fn exec_i64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Test ---
        Instruction::I64Eqz => {
            let a = pop_i64(stack)?;
            stack.push(Value::I32(if a == 0 { 1 } else { 0 }));
        }

        // --- Unary ---
        Instruction::I64Clz => {
            let a = pop_i64(stack)?;
            stack.push(Value::I64(a.leading_zeros() as i64));
        }
        Instruction::I64Ctz => {
            let a = pop_i64(stack)?;
            stack.push(Value::I64(a.trailing_zeros() as i64));
        }
        Instruction::I64Popcnt => {
            let a = pop_i64(stack)?;
            stack.push(Value::I64(a.count_ones() as i64));
        }

        // --- Binary comparison (result is i32) ---
        Instruction::I64Eq => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a == b { 1 } else { 0 }));
        }
        Instruction::I64Ne => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a != b { 1 } else { 0 }));
        }
        Instruction::I64LtS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a < b { 1 } else { 0 }));
        }
        Instruction::I64LtU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if (a as u64) < (b as u64) { 1 } else { 0 }));
        }
        Instruction::I64GtS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a > b { 1 } else { 0 }));
        }
        Instruction::I64GtU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if (a as u64) > (b as u64) { 1 } else { 0 }));
        }
        Instruction::I64LeS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a <= b { 1 } else { 0 }));
        }
        Instruction::I64LeU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if (a as u64) <= (b as u64) { 1 } else { 0 }));
        }
        Instruction::I64GeS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if a >= b { 1 } else { 0 }));
        }
        Instruction::I64GeU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I32(if (a as u64) >= (b as u64) { 1 } else { 0 }));
        }

        // --- Wrapping arithmetic ---
        Instruction::I64Add => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a.wrapping_add(b)));
        }
        Instruction::I64Sub => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a.wrapping_sub(b)));
        }
        Instruction::I64Mul => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a.wrapping_mul(b)));
        }

        // --- Division / remainder (may trap) ---
        Instruction::I64DivS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            if a == i64::MIN && b == -1 {
                return Err(Trap::IntegerOverflow);
            }
            stack.push(Value::I64(a.wrapping_div(b)));
        }
        Instruction::I64DivU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            stack.push(Value::I64(((a as u64) / (b as u64)) as i64));
        }
        Instruction::I64RemS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            // i64::MIN % -1 == 0 via wrapping_rem, no overflow trap.
            stack.push(Value::I64(a.wrapping_rem(b)));
        }
        Instruction::I64RemU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            if b == 0 {
                return Err(Trap::IntegerDivideByZero);
            }
            stack.push(Value::I64(((a as u64) % (b as u64)) as i64));
        }

        // --- Bitwise ---
        Instruction::I64And => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a & b));
        }
        Instruction::I64Or => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a | b));
        }
        Instruction::I64Xor => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a ^ b));
        }

        // --- Shifts and rotations (shift amount mod 64) ---
        Instruction::I64Shl => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a.wrapping_shl((b as u64 % 64) as u32)));
        }
        Instruction::I64ShrS => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(a.wrapping_shr((b as u64 % 64) as u32)));
        }
        Instruction::I64ShrU => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64(((a as u64).wrapping_shr((b as u64 % 64) as u32)) as i64));
        }
        Instruction::I64Rotl => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64((a as u64).rotate_left((b as u64 % 64) as u32) as i64));
        }
        Instruction::I64Rotr => {
            let (b, a) = (pop_i64(stack)?, pop_i64(stack)?);
            stack.push(Value::I64((a as u64).rotate_right((b as u64 % 64) as u32) as i64));
        }

        _ => return Err(Trap::Other("not an i64 instruction".into())),
    }
    Ok(())
}
