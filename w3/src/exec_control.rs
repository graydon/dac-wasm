/// Control-flow logic extracted from exec.rs:
/// Label/LabelKind, BranchTargets, compute_branch_targets, and helpers for
/// Block / Loop / If / Else / End / Br / BrIf / BrTable instructions.

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

// ── Types ──────────────────────────────────────────────────────────

/// The kind of a structured control-flow label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LabelKind {
    Block,
    Loop,
    If,
}

/// A label on the control-flow label stack.
#[derive(Debug, Clone)]
pub struct Label {
    pub kind: LabelKind,
    /// Branch arity: number of values a `br` targeting this label carries.
    /// For Block/If this equals the block-type result arity; for Loop it is 0 in MVP.
    pub arity: usize,
    /// Result arity used by `End` to keep the correct number of values.
    pub result_arity: usize,
    /// Operand-stack height when the label was pushed.
    pub stack_height: usize,
    /// PC to jump to on branch (or when `End`/`Else` exits the block).
    pub continuation: usize,
}

/// Pre-computed branch-target information for a function body.
#[derive(Debug, Clone)]
pub struct BranchTargets {
    /// Maps the pc of each Block/Loop/If to the pc of its matching End.
    pub block_end: HashMap<usize, usize>,
    /// Maps the pc of each If that has an Else to the pc of that Else.
    pub if_else: HashMap<usize, usize>,
}

// ── Branch-target pre-computation ──────────────────────────────────

/// Scan an instruction slice and build the branch-target maps.
pub fn compute_branch_targets(instructions: &[Instruction]) -> BranchTargets {
    let mut block_end: HashMap<usize, usize> = HashMap::new();
    let mut if_else: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();

    for (i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::Block(_) | Instruction::Loop(_) | Instruction::If(_) => {
                stack.push(i);
            }
            Instruction::Else => {
                if let Some(&if_pc) = stack.last() {
                    if_else.insert(if_pc, i);
                }
            }
            Instruction::End => {
                if let Some(opener) = stack.pop() {
                    block_end.insert(opener, i);
                }
                // else: function-level End, nothing to record
            }
            _ => {}
        }
    }

    BranchTargets { block_end, if_else }
}

// ── Control-flow helpers ───────────────────────────────────────────
//
// Each helper receives the VM operand stack and the current Frame by
// mutable reference.  `exec_end` returns `Ok(true)` when the frame-level
// End is reached (the caller should return from `execute_frame`).

use crate::exec::Frame;

/// Handle a `Block` instruction.
pub fn exec_block(
    stack: &Vec<Value>,
    frame: &mut Frame,
    bt: BlockType,
    pc: usize,
) -> Result<(), Trap> {
    let end_pc = frame
        .branch_targets
        .block_end
        .get(&pc)
        .copied()
        .ok_or_else(|| Trap::Other("missing branch target for block".into()))?;
    frame.labels.push(Label {
        kind: LabelKind::Block,
        arity: bt.arity(),
        result_arity: bt.arity(),
        stack_height: stack.len(),
        continuation: end_pc + 1,
    });
    Ok(())
}

/// Handle a `Loop` instruction.
pub fn exec_loop(
    stack: &Vec<Value>,
    frame: &mut Frame,
    bt: BlockType,
    pc: usize,
) -> Result<(), Trap> {
    frame.labels.push(Label {
        kind: LabelKind::Loop,
        arity: 0,
        result_arity: bt.arity(),
        stack_height: stack.len(),
        continuation: pc + 1,
    });
    Ok(())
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

/// Handle an `End` instruction.
///
/// Returns `Ok(true)` when this is the function-level End (caller should
/// pop the frame and return), `Ok(false)` for a block-level End.
pub fn exec_end(stack: &mut Vec<Value>, frame: &mut Frame) -> Result<bool, Trap> {
    if frame.labels.is_empty() {
        // Function-level End – signal frame return.
        Ok(true)
    } else {
        // Block/Loop/If End – pop label and keep result values.
        let label = frame.labels.pop().unwrap();
        let ra = label.result_arity;
        let mut results = Vec::with_capacity(ra);
        for _ in 0..ra {
            results.push(
                stack
                    .pop()
                    .ok_or_else(|| Trap::Other("stack underflow on block end".into()))?,
            );
        }
        results.reverse();
        stack.truncate(label.stack_height);
        stack.extend(results);
        Ok(false)
    }
}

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
