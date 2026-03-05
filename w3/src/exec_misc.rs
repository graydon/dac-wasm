/// Miscellaneous instruction helpers (drop, select) extracted from exec.rs.

use crate::trap::Trap;
use crate::values::Value;

pub(crate) fn exec_drop(stack: &mut Vec<Value>) -> Result<(), Trap> {
    stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on drop".into()))?;
    Ok(())
}

pub(crate) fn exec_select(stack: &mut Vec<Value>) -> Result<(), Trap> {
    let c = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on select (c)".into()))?;
    let val2 = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on select (val2)".into()))?;
    let val1 = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on select (val1)".into()))?;
    let cond = match c {
        Value::I32(n) => n != 0,
        _ => return Err(Trap::Other("select condition must be i32".into())),
    };
    stack.push(if cond { val1 } else { val2 });
    Ok(())
}
