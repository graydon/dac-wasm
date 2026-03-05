//! Control-flow instruction helpers for the WebAssembly interpreter.
//!
//! Contains label types, branch-target precomputation, and execution helpers
//! for Block, Loop, If, Else, End, Br, BrIf, and BrTable instructions.

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

// Re-export functions moved to exec_control_aux so callers keep working.
pub use crate::exec_control_aux::{
    exec_else, exec_end, exec_br, exec_br_if, exec_br_table,
};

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


