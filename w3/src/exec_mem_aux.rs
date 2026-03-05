/// Store and memory management operations for WebAssembly MVP.

use crate::exec::Vm;
use crate::instruction::{Instruction, MemArg};
use crate::trap::Trap;
use crate::values::Value;

pub(crate) fn effective_addr(base: u32, memarg: &MemArg) -> Result<u32, Trap> {
    base.checked_add(memarg.offset).ok_or(Trap::MemoryAccessOutOfBounds)
}

pub(crate) fn pop_i32(vm: &mut Vm) -> Result<i32, Trap> {
    match vm.stack.pop() {
        Some(Value::I32(v)) => Ok(v),
        _ => Err(Trap::Other("expected i32 on stack".into())),
    }
}

pub(crate) fn mem_addr(vm: &Vm) -> Result<u32, Trap> {
    let frame = vm.frames.last().ok_or(Trap::Other("no frame".into()))?;
    let mi = vm.modules.get(frame.module_idx as usize)
        .ok_or(Trap::Other("module index oob".into()))?;
    mi.memory_addr(0).ok_or(Trap::UndefinedMemory)
}

/// Execute store + memory.size/grow instructions.
pub fn exec_mem_store(vm: &mut Vm, instr: &Instruction) -> Result<(), Trap> {
    match instr {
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
