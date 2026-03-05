/// Memory load/store instruction execution for WebAssembly MVP.

use crate::exec::Vm;
use crate::instruction::{Instruction, MemArg};
use crate::trap::Trap;
use crate::values::Value;

fn effective_addr(base: u32, memarg: &MemArg) -> Result<u32, Trap> {
    base.checked_add(memarg.offset).ok_or(Trap::MemoryAccessOutOfBounds)
}

fn pop_i32(vm: &mut Vm) -> Result<i32, Trap> {
    match vm.stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        _ => Err(Trap::Other("expected i32 on stack".into())),
    }
}

fn mem_addr(vm: &Vm) -> Result<u32, Trap> {
    let frame = vm.frames.last().ok_or(Trap::Other("no frame".into()))?;
    let mi = vm.modules.get(frame.module_idx as usize)
        .ok_or(Trap::Other("module index oob".into()))?;
    mi.memory_addr(0).ok_or(Trap::UndefinedMemory)
}

pub fn exec_mem(vm: &mut Vm, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // --- Loads ---
        Instruction::I32Load(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i32_le(ea)?;
            vm.stack.push(Value::I32(v));
        }
        Instruction::I64Load(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i64_le(ea)?;
            vm.stack.push(Value::I64(v));
        }
        Instruction::F32Load(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_f32_le(ea)?;
            vm.stack.push(Value::F32(v));
        }
        Instruction::F64Load(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_f64_le(ea)?;
            vm.stack.push(Value::F64(v));
        }
        Instruction::I32Load8S(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i8(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load8U(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_u8(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load16S(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i16_le(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load16U(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_u16_le(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I64Load8S(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i8(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load8U(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_u8(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load16S(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i16_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load16U(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_u16_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load32S(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_i32_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load32U(m) => {
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            let v = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.read_u32_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }

        // --- Stores ---
        Instruction::I32Store(m) => {
            let v = pop_i32(vm)?;
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_i32_le(ea, v)?;
        }
        Instruction::I64Store(m) => {
            let v = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_i64_le(ea, v)?;
        }
        Instruction::F32Store(m) => {
            let v = match vm.stack.pop() { Some(Value::F32(v)) => v, _ => return Err(Trap::Other("expected f32".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_f32_le(ea, v)?;
        }
        Instruction::F64Store(m) => {
            let v = match vm.stack.pop() { Some(Value::F64(v)) => v, _ => return Err(Trap::Other("expected f64".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_f64_le(ea, v)?;
        }
        Instruction::I32Store8(m) => {
            let v = pop_i32(vm)?;
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_u8(ea, v as u8)?;
        }
        Instruction::I32Store16(m) => {
            let v = pop_i32(vm)?;
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_u16_le(ea, v as u16)?;
        }
        Instruction::I64Store8(m) => {
            let v = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_u8(ea, v as u8)?;
        }
        Instruction::I64Store16(m) => {
            let v = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_u16_le(ea, v as u16)?;
        }
        Instruction::I64Store32(m) => {
            let v = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let base = pop_i32(vm)? as u32;
            let ea = effective_addr(base, m)?;
            let addr = mem_addr(vm)?;
            vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.write_u32_le(ea, v as u32)?;
        }

        // --- Memory size / grow ---
        Instruction::CurrentMemory => {
            let addr = mem_addr(vm)?;
            let pages = vm.store.memory(addr).ok_or(Trap::UndefinedMemory)?.page_count();
            vm.stack.push(Value::I32(pages as i32));
        }
        Instruction::GrowMemory => {
            let delta = pop_i32(vm)? as u32;
            let addr = mem_addr(vm)?;
            let result = vm.store.memory_mut(addr).ok_or(Trap::UndefinedMemory)?.grow(delta);
            vm.stack.push(Value::I32(result));
        }

        _ => return Err(Trap::Other("not a memory instruction".into())),
    }
    Ok(())
}
