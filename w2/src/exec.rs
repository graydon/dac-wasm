//! Core execution engine for the WebAssembly interpreter.

use std::collections::HashMap;

use crate::exec_control::Label;
use crate::exec_dispatch::{self, FrameAction};
use crate::instruction::Instruction;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

/// Type alias for host function callbacks.
pub type HostFunc = dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>;

/// A single activation frame on the call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
    pub labels: Vec<Label>,
    pub end_map: HashMap<usize, usize>,
    pub else_map: HashMap<usize, usize>,
}

/// The virtual machine that drives WebAssembly execution.
pub struct Vm {
    pub stack: Vec<Value>,
    pub frames: Vec<Frame>,
    pub store: Store,
    pub modules: Vec<ModuleInstance>,
    pub module_names: Vec<String>,
    pub(crate) host_funcs: Vec<Box<HostFunc>>,
}

impl std::fmt::Debug for Vm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vm")
            .field("stack", &self.stack)
            .field("frames", &self.frames)
            .field("store", &self.store)
            .field("modules", &self.modules)
            .field("module_names", &self.module_names)
            .field("host_funcs", &format!("[{} host funcs]", self.host_funcs.len()))
            .finish()
    }
}

impl Vm {
    /// Create a new VM with the given store and module instances.
    pub fn new(store: Store, modules: Vec<ModuleInstance>) -> Self {
        let module_names = vec![String::new(); modules.len()];
        Self {
            stack: Vec::new(),
            frames: Vec::new(),
            store,
            modules,
            module_names,
            host_funcs: Vec::new(),
        }
    }

    /// Return an immutable reference to the store.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Register a host function callback. Returns the host index that
    /// should be stored in `FuncInstance::Host::host_index`.
    pub fn register_host_func(
        &mut self,
        func: Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>,
    ) -> u32 {
        let idx = self.host_funcs.len() as u32;
        self.host_funcs.push(func);
        idx
    }

    /// Execute the current top-most frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        loop {
            let frame = self
                .frames
                .last()
                .ok_or_else(|| Trap::Other("no active frame".into()))?;

            if frame.pc >= frame.instructions.len() {
                // Fell off the end of the instruction stream — implicit return.
                self.frames.pop();
                return Ok(());
            }

            // Clone the instruction to avoid borrow issues with &mut self.
            let instr_pc = frame.pc;
            let instr = frame.instructions[instr_pc].clone();

            // Advance the PC (we need mutable access to the frame).
            self.frames.last_mut().unwrap().pc = instr_pc + 1;

            match exec_dispatch::dispatch(self, &instr, instr_pc)? {
                FrameAction::Continue => {}
                FrameAction::Return => {
                    self.frames.pop();
                    return Ok(());
                }
            }
        }
    }
}
