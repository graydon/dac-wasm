//! Memory load/store instruction execution for the WebAssembly MVP.

use crate::exec::Vm;
use crate::instruction::{Instruction, MemArg};
use crate::trap::Trap;
use crate::values::Value;

/// Resolve the store-level memory address for the current frame's module (memory 0).
fn mem_addr(vm: &Vm) -> Result<u32, Trap> {
    let frame = vm.frames.last().ok_or_else(|| Trap::Other("no frame".into()))?;
    let module = &vm.modules[frame.module_idx as usize];
    module.memory_addr(0).ok_or(Trap::UndefinedMemory)
}

/// Pop an i32 base address and compute effective address = base + memarg.offset.
fn pop_ea(vm: &mut Vm, m: &MemArg) -> Result<u32, Trap> {
    let base = match vm.stack.pop() {
        Some(Value::I32(v)) => v as u32,
        _ => return Err(Trap::Other("expected i32 address".into())),
    };
    base.checked_add(m.offset).ok_or(Trap::MemoryAccessOutOfBounds)
}

/// Execute a memory load, store, current_memory, or grow_memory instruction.
pub fn exec_mem(vm: &mut Vm, instr: &Instruction) -> Result<(), Trap> {
    match instr {
        // ---- Loads ----
        Instruction::I32Load(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i32_le(ea)?;
            vm.stack.push(Value::I32(v));
        }
        Instruction::I64Load(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i64_le(ea)?;
            vm.stack.push(Value::I64(v));
        }
        Instruction::F32Load(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_f32_le(ea)?;
            vm.stack.push(Value::F32(v));
        }
        Instruction::F64Load(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_f64_le(ea)?;
            vm.stack.push(Value::F64(v));
        }
        Instruction::I32Load8S(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i8(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load8U(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_u8(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load16S(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i16_le(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I32Load16U(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_u16_le(ea)?;
            vm.stack.push(Value::I32(v as i32));
        }
        Instruction::I64Load8S(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i8(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load8U(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_u8(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load16S(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i16_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load16U(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_u16_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load32S(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_i32_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }
        Instruction::I64Load32U(m) => {
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            let v = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.read_u32_le(ea)?;
            vm.stack.push(Value::I64(v as i64));
        }

        // ---- Stores ----
        Instruction::I32Store(m) => {
            let val = match vm.stack.pop() { Some(Value::I32(v)) => v, _ => return Err(Trap::Other("expected i32".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_i32_le(ea, val)?;
        }
        Instruction::I64Store(m) => {
            let val = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_i64_le(ea, val)?;
        }
        Instruction::F32Store(m) => {
            let val = match vm.stack.pop() { Some(Value::F32(v)) => v, _ => return Err(Trap::Other("expected f32".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_f32_le(ea, val)?;
        }
        Instruction::F64Store(m) => {
            let val = match vm.stack.pop() { Some(Value::F64(v)) => v, _ => return Err(Trap::Other("expected f64".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_f64_le(ea, val)?;
        }
        Instruction::I32Store8(m) => {
            let val = match vm.stack.pop() { Some(Value::I32(v)) => v, _ => return Err(Trap::Other("expected i32".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_u8(ea, val as u8)?;
        }
        Instruction::I32Store16(m) => {
            let val = match vm.stack.pop() { Some(Value::I32(v)) => v, _ => return Err(Trap::Other("expected i32".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_u16_le(ea, val as u16)?;
        }
        Instruction::I64Store8(m) => {
            let val = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_u8(ea, val as u8)?;
        }
        Instruction::I64Store16(m) => {
            let val = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_u16_le(ea, val as u16)?;
        }
        Instruction::I64Store32(m) => {
            let val = match vm.stack.pop() { Some(Value::I64(v)) => v, _ => return Err(Trap::Other("expected i64".into())) };
            let ea = pop_ea(vm, m)?;
            let a = mem_addr(vm)?;
            vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.write_u32_le(ea, val as u32)?;
        }

        // ---- Memory size / grow ----
        Instruction::CurrentMemory => {
            let a = mem_addr(vm)?;
            let pages = vm.store.memory(a).ok_or(Trap::UndefinedMemory)?.page_count();
            vm.stack.push(Value::I32(pages as i32));
        }
        Instruction::GrowMemory => {
            let delta = match vm.stack.pop() {
                Some(Value::I32(v)) => v as u32,
                _ => return Err(Trap::Other("expected i32".into())),
            };
            let a = mem_addr(vm)?;
            let result = vm.store.memory_mut(a).ok_or(Trap::UndefinedMemory)?.grow(delta);
            vm.stack.push(Value::I32(result));
        }

        _ => return Err(Trap::Other("not a memory instruction".into())),
    }
    Ok(())
}
