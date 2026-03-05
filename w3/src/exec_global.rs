/// Global variable helpers extracted from exec.rs.

use crate::exec_call::Frame;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

pub(crate) fn exec_get_global(
    stack: &mut Vec<Value>,
    frame: &Frame,
    modules: &[ModuleInstance],
    store: &Store,
    idx: u32,
) -> Result<(), Trap> {
    let mod_idx = frame.module_idx;
    let mod_inst = modules
        .get(mod_idx as usize)
        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
    let addr = mod_inst
        .global_addr(idx)
        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
    let g = store
        .global(addr)
        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?;
    stack.push(g.get());
    Ok(())
}

pub(crate) fn exec_set_global(
    stack: &mut Vec<Value>,
    frame: &Frame,
    modules: &[ModuleInstance],
    store: &mut Store,
    idx: u32,
) -> Result<(), Trap> {
    let val = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on set_global".into()))?;
    let mod_idx = frame.module_idx;
    let mod_inst = modules
        .get(mod_idx as usize)
        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
    let addr = mod_inst
        .global_addr(idx)
        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
    let g = store
        .global_mut(addr)
        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?;
    g.set(val)?;
    Ok(())
}
