/// Control-flow execution helpers for the WebAssembly MVP interpreter.
///
/// This module contains the `Label` / `LabelKind` types, the `precompute_targets`
/// helper, and standalone functions that implement Block / Loop / If / Else / End /
/// Br / BrIf / BrTable semantics.  They are called from `exec::Vm::execute_frame`.

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// The kind of a structured control flow label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LabelKind {
    Block,
    Loop,
    If,
}

/// A label tracking a structured control flow block on the label stack.
#[derive(Debug, Clone)]
pub struct Label {
    pub kind: LabelKind,
    /// Branch arity: values carried by `br` to this label (0 for Loop, bt.arity() for Block/If).
    pub arity: usize,
    /// Result arity when the block falls through its End instruction.
    pub block_arity: usize,
    /// Value stack height when the label was pushed.
    pub stack_height: usize,
    /// Instruction index to jump to on branch (End+1 for Block/If, loop-start for Loop).
    pub continuation: usize,
}

// ---------------------------------------------------------------------------
// Precompute branch targets
// ---------------------------------------------------------------------------

/// Precompute branch targets by scanning for matching End/Else for each Block/Loop/If.
/// Returns (block_end_map, if_else_map).
pub fn precompute_targets(
    instrs: &[Instruction],
) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
    let mut block_ends: HashMap<usize, usize> = HashMap::new();
    let mut if_elses: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();

    for (i, instr) in instrs.iter().enumerate() {
        match instr {
            Instruction::Block(_) | Instruction::Loop(_) | Instruction::If(_) => {
                stack.push(i);
            }
            Instruction::Else => {
                if let Some(&start) = stack.last() {
                    if_elses.insert(start, i);
                }
            }
            Instruction::End => {
                if let Some(start) = stack.pop() {
                    block_ends.insert(start, i);
                }
            }
            _ => {}
        }
    }

    (block_ends, if_elses)
}

// ---------------------------------------------------------------------------
// Helpers shared by several functions below
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Block / Loop / If / Else / End
// ---------------------------------------------------------------------------

/// Handle a `Block` instruction: push a block label.
pub fn exec_block(
    labels: &mut Vec<Label>,
    stack_len: usize,
    pc: usize,
    block_ends: &HashMap<usize, usize>,
    bt: &BlockType,
) -> Result<(), Trap> {
    let end_idx = *block_ends.get(&pc).ok_or_else(|| {
        Trap::Other("block without matching end".into())
    })?;
    let arity = bt.arity();
    labels.push(Label {
        kind: LabelKind::Block,
        arity,
        block_arity: arity,
        stack_height: stack_len,
        continuation: end_idx + 1,
    });
    Ok(())
}

/// Handle a `Loop` instruction: push a loop label.
pub fn exec_loop(
    labels: &mut Vec<Label>,
    stack_len: usize,
    pc: usize,
    bt: &BlockType,
) {
    labels.push(Label {
        kind: LabelKind::Loop,
        arity: 0,
        block_arity: bt.arity(),
        stack_height: stack_len,
        continuation: pc + 1,
    });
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

/// Handle an `Else` instruction: the if-true body fell through — pop the label,
/// truncate the stack, and jump past the else body.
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

// ---------------------------------------------------------------------------
// Br / BrIf / BrTable
// ---------------------------------------------------------------------------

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
