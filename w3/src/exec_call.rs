/// Call-related execution helpers: frame definition and call dispatch.

use crate::exec::Vm;
use crate::exec_control::{BranchTargets, Label};
use crate::func_instance::FuncInstance;
use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

/// Type alias for a host function callback.
pub type HostFunc = dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>;

/// A single call frame on the VM call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
    pub labels: Vec<Label>,
    pub branch_targets: BranchTargets,
}

impl Vm {
    /// Handle the `call` instruction: resolve function, pop args, invoke.
    pub(crate) fn exec_call(
        &mut self,
        frame_idx: usize,
        func_idx: u32,
    ) -> Result<(), Trap> {
        let mod_idx = self.frames[frame_idx].module_idx;
        let mod_inst = self
            .modules
            .get(mod_idx as usize)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
        let func_addr = mod_inst
            .func_addr(func_idx)
            .ok_or_else(|| Trap::Other("function index out of bounds".into()))?;
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
            .clone();
        let type_idx = func.type_index();
        // Use the target function's owning module for type resolution,
        // not the calling module, since type_idx is relative to that module.
        let target_mod_idx = match &func {
            FuncInstance::Local { module_idx, .. } => *module_idx,
            FuncInstance::Host { .. } => mod_idx,
        };
        let func_type = self
            .modules
            .get(target_mod_idx as usize)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
            .types
            .get(type_idx as usize)
            .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
            .clone();
        let param_count = func_type.params.len();
        let mut args = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            args.push(
                self.stack
                    .pop()
                    .ok_or_else(|| Trap::Other("stack underflow on call".into()))?,
            );
        }
        args.reverse();
        let results = self.invoke(func_addr, args)?;
        self.stack.extend(results);
        Ok(())
    }

    /// Handle the `call_indirect` instruction: pop index, validate type, invoke.
    pub(crate) fn exec_call_indirect(
        &mut self,
        frame_idx: usize,
        type_idx: u32,
    ) -> Result<(), Trap> {
        let idx_val = self
            .stack
            .pop()
            .ok_or_else(|| Trap::Other("stack underflow on call_indirect".into()))?;
        let elem_idx = match idx_val {
            Value::I32(n) => n as u32,
            _ => return Err(Trap::Other("call_indirect index must be i32".into())),
        };
        let mod_idx = self.frames[frame_idx].module_idx;
        let mod_inst = self
            .modules
            .get(mod_idx as usize)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
        let table_addr = mod_inst
            .table_addr(0)
            .ok_or_else(|| Trap::Other("table 0 not found".into()))?;
        let func_addr = self
            .store
            .table(table_addr)
            .ok_or(Trap::UndefinedElement)?
            .get(elem_idx)?
            .ok_or(Trap::UninitializedElement)?;
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
            .clone();
        // Validate type: compare expected vs actual function type structurally.
        let expected_type = self
            .modules
            .get(mod_idx as usize)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
            .types
            .get(type_idx as usize)
            .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
            .clone();
        // Get actual type from the function's owning module.
        let actual_mod_idx = match &func {
            FuncInstance::Local { module_idx, .. } => *module_idx,
            FuncInstance::Host { .. } => mod_idx,
        };
        let actual_type_idx = func.type_index();
        let actual_type = self
            .modules
            .get(actual_mod_idx as usize)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
            .types
            .get(actual_type_idx as usize)
            .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
            .clone();
        if expected_type != actual_type {
            return Err(Trap::IndirectCallTypeMismatch);
        }
        let param_count = expected_type.params.len();
        let mut args = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            args.push(
                self.stack.pop().ok_or_else(|| {
                    Trap::Other("stack underflow on call_indirect".into())
                })?,
            );
        }
        args.reverse();
        let results = self.invoke(func_addr, args)?;
        self.stack.extend(results);
        Ok(())
    }
}
