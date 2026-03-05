/// Control-flow execution helpers for the WebAssembly MVP interpreter.
///
/// This module contains the `Label` / `LabelKind` types, the `precompute_targets`
/// helper, and `exec_block` / `exec_loop`.  Other control-flow handlers
/// (If, Else, End, Br, BrIf, BrTable) live in `exec_control_aux` and are
/// re-exported here for API compatibility.

pub use crate::exec_control_aux::{exec_br, exec_br_if, exec_br_table, exec_else, exec_end, exec_if};

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;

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
// Block / Loop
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
