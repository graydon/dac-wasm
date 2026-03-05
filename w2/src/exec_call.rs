//! Call-related and utility instruction helpers extracted from exec.

use crate::exec::Vm;
use crate::func_instance::FuncInstance;
use crate::trap::Trap;
use crate::values::Value;

/// Execute a `call` instruction.
pub(crate) fn exec_call(vm: &mut Vm, func_idx: u32) -> Result<(), Trap> {
    let module_idx = vm.frames.last().unwrap().module_idx;
    let func_addr = vm.modules[module_idx as usize]
        .func_addr(func_idx)
        .ok_or_else(|| Trap::Other("call: undefined function index".into()))?;
    vm.call_function(func_addr)
}

/// Execute a `call_indirect` instruction.
pub(crate) fn exec_call_indirect(vm: &mut Vm, type_idx: u32) -> Result<(), Trap> {
    let idx_val = vm.stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on call_indirect".into()))?;
    let table_idx = match idx_val {
        Value::I32(v) => v as u32,
        _ => return Err(Trap::Other("call_indirect index must be i32".into())),
    };
    let module_idx = vm.frames.last().unwrap().module_idx;
    let module = &vm.modules[module_idx as usize];
    // MVP: always table 0
    let table_addr = module.table_addr(0)
        .ok_or_else(|| Trap::Other("call_indirect: no table".into()))?;
    let func_ref = vm.store.table(table_addr)
        .ok_or_else(|| Trap::Other("call_indirect: table not found".into()))?
        .get(table_idx)?;
    let func_addr = func_ref
        .ok_or(Trap::UninitializedElement)?;
    // Type check: compare expected signature with actual
    let expected_type = module.types.get(type_idx as usize)
        .ok_or_else(|| Trap::Other("call_indirect: invalid type index".into()))?
        .clone();
    let func = vm.store.func(func_addr)
        .ok_or_else(|| Trap::Other("call_indirect: undefined function".into()))?
        .clone();
    let actual_type = {
        let (ft_idx, fm_idx) = match &func {
            FuncInstance::Local { type_idx, module_idx, .. } => (*type_idx, *module_idx),
            FuncInstance::Host { type_idx, .. } => {
                // Host functions use the calling module's type space
                (*type_idx, module_idx as u32)
            }
        };
        vm.modules[fm_idx as usize]
            .types
            .get(ft_idx as usize)
            .ok_or_else(|| Trap::Other("call_indirect: bad func type".into()))?
            .clone()
    };
    if actual_type != expected_type {
        return Err(Trap::IndirectCallTypeMismatch);
    }
    vm.call_function(func_addr)
}

/// Execute a `drop` instruction.
pub(crate) fn exec_drop(stack: &mut Vec<Value>) -> Result<(), Trap> {
    stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on drop".into()))?;
    Ok(())
}

/// Execute a `select` instruction.
pub(crate) fn exec_select(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let c = stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
    let val2 = stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
    let val1 = stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
    let cond = match c {
        Value::I32(v) => v != 0,
        _ => return Err(Trap::Other("select condition must be i32".into())),
    };
    stack.push(if cond { val1 } else { val2 });
    Ok(())
}

/// Execute a `get_local` instruction.
pub(crate) fn exec_get_local(
    stack: &mut Vec<Value>, locals: &[Value], idx: u32,
) -> Result<(), Trap> {
    let val = locals.get(idx as usize)
        .ok_or_else(|| Trap::Other("local index out of bounds".into()))?
        .clone();
    stack.push(val);
    Ok(())
}

/// Execute a `set_local` instruction.
pub(crate) fn exec_set_local(
    stack: &mut Vec<Value>, locals: &mut [Value], idx: u32,
) -> Result<(), Trap> {
    let val = stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on set_local".into()))?;
    if (idx as usize) >= locals.len() {
        return Err(Trap::Other("local index out of bounds".into()));
    }
    locals[idx as usize] = val;
    Ok(())
}

/// Execute a `tee_local` instruction.
pub(crate) fn exec_tee_local(
    stack: &[Value], locals: &mut [Value], idx: u32,
) -> Result<(), Trap> {
    let val = stack.last()
        .ok_or_else(|| Trap::Other("stack underflow on tee_local".into()))?
        .clone();
    if (idx as usize) >= locals.len() {
        return Err(Trap::Other("local index out of bounds".into()));
    }
    locals[idx as usize] = val;
    Ok(())
}

/// Execute a `get_global` instruction.
pub(crate) fn exec_get_global(vm: &mut Vm, idx: u32) -> Result<(), Trap> {
    let module_idx = vm.frames.last().unwrap().module_idx;
    let addr = vm.modules[module_idx as usize].global_addr(idx)
        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
    let val = vm.store.global(addr)
        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
        .get();
    vm.stack.push(val);
    Ok(())
}

/// Execute a `set_global` instruction.
pub(crate) fn exec_set_global(vm: &mut Vm, idx: u32) -> Result<(), Trap> {
    let val = vm.stack.pop()
        .ok_or_else(|| Trap::Other("stack underflow on set_global".into()))?;
    let module_idx = vm.frames.last().unwrap().module_idx;
    let addr = vm.modules[module_idx as usize].global_addr(idx)
        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
    vm.store.global_mut(addr)
        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
        .set(val)?;
    Ok(())
}
