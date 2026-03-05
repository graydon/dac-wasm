//! Function instances for the WebAssembly runtime.

use crate::instruction::Instruction;

/// A function instance — either a locally-defined wasm function or a host import.
#[derive(Debug, Clone)]
pub enum FuncInstance {
    /// A wasm-defined function.
    Local {
        type_idx: u32,
        module_idx: u32,
        code: Vec<Instruction>,
    },
    /// A host-provided function (stub).
    Host {
        type_idx: u32,
        name: String,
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
