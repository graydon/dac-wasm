//! Function instances for the WebAssembly runtime.

use crate::instruction::Instruction;
use crate::types::ValueType;

/// A function instance — either a locally-defined wasm function or a host import.
#[derive(Debug, Clone)]
pub enum FuncInstance {
    /// A wasm-defined function.
    Local {
        type_idx: u32,
        module_idx: u32,
        code: Vec<Instruction>,
        /// Non-parameter local variable types (zero-initialized at call time).
        locals: Vec<ValueType>,
    },
    /// A host-provided function.
    Host {
        type_idx: u32,
        name: String,
        host_index: u32,
    },
}

impl FuncInstance {
    /// Return the type section index for this function.
    pub fn type_index(&self) -> u32 {
        match self {
            FuncInstance::Local { type_idx, .. } => *type_idx,
            FuncInstance::Host { type_idx, .. } => *type_idx,
        }
    }
}
