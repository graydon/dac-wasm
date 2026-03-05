/// Additional control-flow handlers: If / Else / End / Br / BrIf / BrTable.

use std::collections::HashMap;

use crate::exec_control::{Label, LabelKind};
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

/// Truncate the value stack to `height`, preserving the top `arity` values.
fn truncate_preserving(stack: &mut Vec<Value>, arity: usize, height: usize) -> Result<(), Trap> {
    if arity > 0 {
        let start = stack.len().checked_sub(arity).ok_or_else(|| {
            Trap::Other("stack underflow (truncate_preserving)".into())
        })?;
        let results: Vec<Value> = stack.drain(start..).collect();
        stack.truncate(height);
        stack.extend(results);
    } else {
        stack.truncate(height);
    }
    Ok(())
}

/// Handle an `If` instruction: pop a condition, push a label, and optionally
/// skip to the else/end branch.
pub fn exec_if(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    frame_pc: &mut usize,
    pc: usize,
    block_ends: &HashMap<usize, usize>,
    if_elses: &HashMap<usize, usize>,
    bt: &BlockType,
) -> Result<(), Trap> {
    let cond = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on if".into()))?;
    let c = match cond {
        Value::I32(v) => v,
        _ => return Err(Trap::Other("if condition must be i32".into())),
    };
    let end_idx = *block_ends.get(&pc).ok_or_else(|| {
        Trap::Other("if without matching end".into())
    })?;
    let arity = bt.arity();
    labels.push(Label {
        kind: LabelKind::If,
        arity,
        block_arity: arity,
        stack_height: stack.len(),
        continuation: end_idx + 1,
    });
    if c == 0 {
        if let Some(&else_idx) = if_elses.get(&pc) {
            *frame_pc = else_idx + 1;
        } else {
            *frame_pc = end_idx;
        }
    }
    Ok(())
}

/// Handle an `Else` instruction: the if-true body fell through — jump past
/// the else body.
pub fn exec_else(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    frame_pc: &mut usize,
) -> Result<(), Trap> {
    let label = labels
        .pop()
        .ok_or_else(|| Trap::Other("else without label".into()))?;
    truncate_preserving(stack, label.block_arity, label.stack_height)?;
    *frame_pc = label.continuation;
    Ok(())
}

/// Handle an `End` instruction.
///
/// Returns `true` when this is a function-level End (no label was on the stack),
/// meaning the caller should pop the frame and return from `execute_frame`.
pub fn exec_end(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
) -> Result<bool, Trap> {
    let label_opt = labels.pop();
    if let Some(label) = label_opt {
        truncate_preserving(stack, label.block_arity, label.stack_height)?;
        Ok(false)
    } else {
        Ok(true)
    }
}

/// Execute an unconditional branch to the label at depth `label_idx`.
pub fn exec_br(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    frame_pc: &mut usize,
    label_idx: u32,
) -> Result<(), Trap> {
    let depth = label_idx as usize;
    let target_idx = labels
        .len()
        .checked_sub(1 + depth)
        .ok_or_else(|| Trap::Other("branch depth exceeds label stack".into()))?;
    let label = labels[target_idx].clone();
    truncate_preserving(stack, label.arity, label.stack_height)?;
    *frame_pc = label.continuation;
    if label.kind == LabelKind::Loop {
        labels.truncate(target_idx + 1);
    } else {
        labels.truncate(target_idx);
    }
    Ok(())
}

/// Execute a conditional branch (`br_if`).
pub fn exec_br_if(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    frame_pc: &mut usize,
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
        exec_br(stack, labels, frame_pc, label_idx)?;
    }
    Ok(())
}

/// Execute a table branch (`br_table`).
pub fn exec_br_table(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    frame_pc: &mut usize,
    targets: &[u32],
    default: u32,
) -> Result<(), Trap> {
    let idx_val = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on br_table".into()))?;
    let idx = match idx_val {
        Value::I32(v) => v as u32,
        _ => return Err(Trap::Other("br_table index must be i32".into())),
    };
    let depth = if (idx as usize) < targets.len() {
        targets[idx as usize]
    } else {
        default
    };
    exec_br(stack, labels, frame_pc, depth)
}
