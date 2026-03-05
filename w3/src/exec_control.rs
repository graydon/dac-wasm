/// Control-flow logic extracted from exec.rs:
/// Label/LabelKind, BranchTargets, compute_branch_targets, and helpers for
/// Block / Loop / End instructions.
/// Branch-related helpers (If, Else, Br, BrIf, BrTable) live in exec_branch.

use std::collections::HashMap;

use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::types::BlockType;
use crate::values::Value;

// Re-export branch helpers so existing callers can still use exec_control paths.
pub use crate::exec_branch::{do_branch, exec_br, exec_br_if, exec_br_table, exec_if, exec_else};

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
