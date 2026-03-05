/// Memory load instruction execution for WebAssembly MVP.

use crate::exec::Vm;
use crate::exec_mem_aux::{effective_addr, pop_i32, mem_addr};
use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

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

        // --- Stores + memory size/grow delegated to exec_mem_aux ---
        _ => return crate::exec_mem_aux::exec_mem_store(vm, instr),
    }
    Ok(())
}
