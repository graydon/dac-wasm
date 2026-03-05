/// Local variable helpers extracted from exec.rs.

use crate::exec_call::Frame;
use crate::trap::Trap;
use crate::values::Value;

pub(crate) fn exec_get_local(stack: &mut Vec<Value>, frame: &Frame, idx: u32) -> Result<(), Trap> {
    let val = frame
        .locals
        .get(idx as usize)
        .cloned()
        .ok_or_else(|| Trap::Other("local index out of bounds".into()))?;
    stack.push(val);
    Ok(())
}

pub(crate) fn exec_set_local(stack: &mut Vec<Value>, frame: &mut Frame, idx: u32) -> Result<(), Trap> {
    let val = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on set_local".into()))?;
    if (idx as usize) >= frame.locals.len() {
        return Err(Trap::Other("local index out of bounds".into()));
    }
    frame.locals[idx as usize] = val;
    Ok(())
}

pub(crate) fn exec_tee_local(stack: &mut Vec<Value>, frame: &mut Frame, idx: u32) -> Result<(), Trap> {
    let val = stack
        .last()
        .cloned()
        .ok_or_else(|| Trap::Other("stack underflow on tee_local".into()))?;
    if (idx as usize) >= frame.locals.len() {
        return Err(Trap::Other("local index out of bounds".into()));
    }
    frame.locals[idx as usize] = val;
    Ok(())
}
