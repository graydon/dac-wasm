//! Control-flow instruction helpers for the WebAssembly interpreter.
//!
//! Contains label types, branch-target precomputation, and execution helpers
//! for Block, Loop, If, Else, End, Br, BrIf, and BrTable instructions.

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

/// The kind of a structured control-flow label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    Block,
    Loop,
    If,
}

/// A label on the control-flow label stack inside a frame.
#[derive(Debug, Clone)]
pub struct Label {
    pub kind: LabelKind,
    pub arity: usize,
    pub stack_height: usize,
    pub continuation: usize,
}

/// Return the result arity of a block type (0 for Empty, 1 for Value).
pub fn block_type_arity(bt: &BlockType) -> usize {
    match bt {
        BlockType::Empty => 0,
        BlockType::Value(_) => 1,
    }
}

/// Precompute branch-target maps for a sequence of instructions.
///
/// Returns `(end_map, else_map)` where:
/// - `end_map` maps the index of each Block/Loop/If (and Else) to its matching End index.
/// - `else_map` maps the index of each If that has an Else to the Else index.
pub fn precompute_branch_targets(
    instructions: &[Instruction],
) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
    let mut end_map = HashMap::new();
    let mut else_map = HashMap::new();
    let mut stack: Vec<(usize, Option<usize>)> = Vec::new();

    for (i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::Block(_) | Instruction::Loop(_) | Instruction::If(_) => {
                stack.push((i, None));
            }
            Instruction::Else => {
                if let Some((if_idx, _)) = stack.pop() {
                    else_map.insert(if_idx, i);
                    stack.push((i, Some(if_idx)));
                }
            }
            Instruction::End => {
                if let Some((start_idx, maybe_if_idx)) = stack.pop() {
                    end_map.insert(start_idx, i);
                    if let Some(if_idx) = maybe_if_idx {
                        end_map.insert(if_idx, i);
                    }
                }
            }
            _ => {}
        }
    }

    (end_map, else_map)
}

/// Handle a `block` instruction: push a Block label onto the label stack.
pub fn exec_block(
    stack_len: usize,
    labels: &mut Vec<Label>,
    end_map: &HashMap<usize, usize>,
    instr_pc: usize,
    bt: &BlockType,
) -> Result<(), Trap> {
    let arity = block_type_arity(bt);
    let end_idx = *end_map
        .get(&instr_pc)
        .ok_or_else(|| Trap::Other("missing branch target for block".into()))?;
    labels.push(Label {
        kind: LabelKind::Block,
        arity,
        stack_height: stack_len,
        continuation: end_idx + 1,
    });
    Ok(())
}

/// Handle a `loop` instruction: push a Loop label onto the label stack.
pub fn exec_loop(
    stack_len: usize,
    labels: &mut Vec<Label>,
    instr_pc: usize,
    bt: &BlockType,
) -> Result<(), Trap> {
    let arity = block_type_arity(bt);
    labels.push(Label {
        kind: LabelKind::Loop,
        arity,
        stack_height: stack_len,
        continuation: instr_pc,
    });
    Ok(())
}

/// Handle an `if` instruction: pop condition, push an If label, and
/// optionally set `*pc` to the else/end target when the condition is false.
pub fn exec_if(
    stack: &mut Vec<Value>,
    labels: &mut Vec<Label>,
    pc: &mut usize,
    end_map: &HashMap<usize, usize>,
    else_map: &HashMap<usize, usize>,
    instr_pc: usize,
    bt: &BlockType,
) -> Result<(), Trap> {
    let cond = stack
        .pop()
        .ok_or_else(|| Trap::Other("stack underflow on if".into()))?;
    let c = match cond {
        Value::I32(v) => v,
        _ => return Err(Trap::Other("if condition must be i32".into())),
    };
    let arity = block_type_arity(bt);
    let end_idx = *end_map
        .get(&instr_pc)
        .ok_or_else(|| Trap::Other("missing branch target for if".into()))?;
    let else_idx = else_map.get(&instr_pc).copied();
    labels.push(Label {
        kind: LabelKind::If,
        arity,
        stack_height: stack.len(),
        continuation: end_idx + 1,
    });
    if c == 0 {
        *pc = if let Some(ei) = else_idx {
            ei + 1
        } else {
            end_idx
        };
    }
    Ok(())
}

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
