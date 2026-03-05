//! Auxiliary control-flow execution helpers — branch, end, else.

use std::collections::HashMap;

use crate::exec_control::{Label, LabelKind};
use crate::trap::Trap;
use crate::values::Value;

/// Handle an `else` instruction: jump `*pc` past the else-body to the End.
pub fn exec_else(
    pc: &mut usize,
    end_map: &HashMap<usize, usize>,
    instr_pc: usize,
) -> Result<(), Trap> {
    let end_idx = *end_map
        .get(&instr_pc)
        .ok_or_else(|| Trap::Other("missing branch target for else".into()))?;
    *pc = end_idx;
    Ok(())
}

/// Handle an `end` instruction.
///
/// Returns `true` when the label stack is empty (function-level End),
/// meaning the caller should pop the frame and return.  When `false`,
/// the block/loop/if label was successfully unwound.
pub fn exec_end(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
) -> Result<bool, Trap> {
    if labels.is_empty() {
        return Ok(true);
    }
    let label = labels.pop().unwrap();
    let result_arity = label.arity;
    let mut results = Vec::new();
    for _ in 0..result_arity {
        results.push(
            stack
                .pop()
                .ok_or_else(|| Trap::Other("stack underflow on end".into()))?,
        );
    }
    results.reverse();
    stack.truncate(label.stack_height);
    for v in results {
        stack.push(v);
    }
    Ok(false)
}

/// Shared helper: perform a branch to the label at the given depth.
fn do_branch(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    pc: &mut usize,
    label_idx: u32,
) -> Result<(), Trap> {
    let depth = label_idx as usize;
    let label_pos = labels
        .len()
        .checked_sub(1 + depth)
        .ok_or_else(|| Trap::Other("branch target out of bounds".into()))?;
    let label = labels[label_pos].clone();

    let branch_arity = if label.kind == LabelKind::Loop {
        0
    } else {
        label.arity
    };

    // Save the values that the branch carries.
    let mut values = Vec::new();
    for _ in 0..branch_arity {
        values.push(
            stack
                .pop()
                .ok_or_else(|| Trap::Other("stack underflow on branch".into()))?,
        );
    }
    values.reverse();

    // Restore the value stack to the label's height.
    stack.truncate(label.stack_height);

    // Push branch values back.
    for v in values {
        stack.push(v);
    }

    // Remove the target label and everything above it.
    labels.truncate(label_pos);

    // Jump to the label's continuation.
    *pc = label.continuation;

    Ok(())
}

/// Handle a `br` instruction.
pub fn exec_br(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    pc: &mut usize,
    label_idx: u32,
) -> Result<(), Trap> {
    do_branch(stack, labels, pc, label_idx)
}

/// Handle a `br_if` instruction: pop condition, branch if non-zero.
pub fn exec_br_if(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    pc: &mut usize,
    label_idx: u32,
) -> Result<(), Trap> {
    let cond = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on br_if".into()))?;
    let c = match cond {
        Value::I32(v) => v,
        _ => return Err(Trap::Other("br_if condition must be i32".into())),
    };
    if c != 0 {
        do_branch(stack, labels, pc, label_idx)?;
    }
    Ok(())
}

/// Handle a `br_table` instruction: pop index, branch to selected target.
pub fn exec_br_table(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    pc: &mut usize,
    targets: &[u32],
    default: u32,
) -> Result<(), Trap> {
    let idx = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on br_table".into()))?;
    let i = match idx {
        Value::I32(v) => v as u32,
        _ => return Err(Trap::Other("br_table index must be i32".into())),
    };
    let depth = if (i as usize) < targets.len() {
        targets[i as usize]
    } else {
        default
    };
    do_branch(stack, labels, pc, depth)
}
