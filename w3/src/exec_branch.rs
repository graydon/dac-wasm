/// Branch and conditional control-flow helpers extracted from exec_control.rs.

use crate::exec_call::Frame;
use crate::exec_control::{Label, LabelKind};
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

/// Core branch logic used by Br, BrIf, and BrTable.
pub fn do_branch(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    label_idx: u32,
) -> Result<(), Trap> {
    let labels_len = frame.labels.len();
    let idx = label_idx as usize;
    if idx >= labels_len {
        return Err(Trap::Other("branch target out of bounds".into()));
    }
    let target_vec_idx = labels_len - 1 - idx;
    let label = frame.labels[target_vec_idx].clone();

    // Branch arity: Block/If carry result values, Loop carries 0.
    let arity = label.arity;

    let mut results = Vec::with_capacity(arity);
    for _ in 0..arity {
        results.push(
            stack
                .pop()
                .ok_or_else(|| Trap::Other("stack underflow on branch".into()))?,
        );
    }
    results.reverse();

    // Restore operand stack to the label's saved height, then push results.
    stack.truncate(label.stack_height);
    stack.extend(results);

    // Unwind labels: for Loop keep the target label; for Block/If remove it.
    match label.kind {
        LabelKind::Loop => {
            frame.labels.truncate(target_vec_idx + 1);
        }
        _ => {
            frame.labels.truncate(target_vec_idx);
        }
    }

    frame.pc = label.continuation;
    Ok(())
}

/// Handle a `Br` instruction.
pub fn exec_br(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    label_idx: u32,
) -> Result<(), Trap> {
    do_branch(stack, frame, label_idx)
}

/// Handle a `BrIf` instruction.
pub fn exec_br_if(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    label_idx: u32,
) -> Result<(), Trap> {
    let cond = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on br_if".into()))?;
    let c = match cond {
        Value::I32(n) => n,
        _ => return Err(Trap::Other("br_if condition must be i32".into())),
    };
    if c != 0 {
        do_branch(stack, frame, label_idx)?;
    }
    Ok(())
}

/// Handle a `BrTable` instruction.
pub fn exec_br_table(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    targets: &[u32],
    default: u32,
) -> Result<(), Trap> {
    let idx_val = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on br_table".into()))?;
    let i = match idx_val {
        Value::I32(n) => n as u32,
        _ => return Err(Trap::Other("br_table index must be i32".into())),
    };
    let label_idx = if (i as usize) < targets.len() {
        targets[i as usize]
    } else {
        default
    };
    do_branch(stack, frame, label_idx)
}

/// Handle an `If` instruction.
pub fn exec_if(
    stack: &mut Vec<Value>,
    frame: &mut Frame,
    bt: BlockType,
    pc: usize,
) -> Result<(), Trap> {
    let cond = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on if condition".into()))?;
    let c = match cond {
        Value::I32(n) => n,
        _ => return Err(Trap::Other("if condition must be i32".into())),
    };
    let end_pc = frame
        .branch_targets
        .block_end
        .get(&pc)
        .copied()
        .ok_or_else(|| Trap::Other("missing branch target for if".into()))?;
    frame.labels.push(Label {
        kind: LabelKind::If,
        arity: bt.arity(),
        result_arity: bt.arity(),
        stack_height: stack.len(),
        continuation: end_pc + 1,
    });
    if c == 0 {
        // Condition false: jump to else body or End
        if let Some(&else_pc) = frame.branch_targets.if_else.get(&pc) {
            frame.pc = else_pc + 1;
        } else {
            // No else branch – jump to End so it pops the label
            frame.pc = end_pc;
        }
    }
    Ok(())
}

/// Handle an `Else` instruction (reached from the true branch).
pub fn exec_else(stack: &mut Vec<Value>, frame: &mut Frame) -> Result<(), Trap> {
    let label = frame
        .labels
        .pop()
        .ok_or_else(|| Trap::Other("label stack underflow on else".into()))?;
    let ra = label.result_arity;
    let mut results = Vec::with_capacity(ra);
    for _ in 0..ra {
        results.push(
            stack
                .pop()
                .ok_or_else(|| Trap::Other("stack underflow on else".into()))?,
        );
    }
    results.reverse();
    stack.truncate(label.stack_height);
    stack.extend(results);
    // Jump to continuation (end + 1)
    frame.pc = label.continuation;
    Ok(())
}
