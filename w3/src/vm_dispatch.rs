/// Function invocation dispatch: invoke, run_start, and call helpers.

use crate::exec::{Vm, Frame, compute_branch_targets};
use crate::func_instance::FuncInstance;
use crate::trap::Trap;
use crate::values::Value;

impl Vm {
    /// Invoke a function by its store address, passing the given arguments.
    /// Returns the result values or a trap.
    pub fn invoke(&mut self, func_addr: u32, args: Vec<Value>) -> Result<Vec<Value>, Trap> {
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
                locals: declared_locals,
            } => {
                // Look up the function type to determine return arity and local types.
                let mod_inst = self
                    .modules
                    .get(module_idx as usize)
                    .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                let func_type = mod_inst
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("type index out of bounds".into()))?;

                let return_arity = func_type.results.len();

                // Build locals: args first, then zero-initialized declared locals.
                let mut locals = args;
                for vt in &declared_locals {
                    locals.push(Value::default_for(*vt));
                }

                if self.frames.len() >= 64 {
                    return Err(Trap::CallStackExhausted);
                }

                let branch_targets = compute_branch_targets(&code);
                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                    branch_targets,
                };
                self.frames.push(frame);

                self.execute_frame()?;

                // Collect return values from the operand stack.
                let mut results = Vec::with_capacity(return_arity);
                for _ in 0..return_arity {
                    let val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on return".into()))?;
                    results.push(val);
                }
                results.reverse();
                Ok(results)
            }
            FuncInstance::Host { type_idx, name, host_index } => {
                // Look up the host callback by index.
                let callback = self
                    .host_funcs
                    .get(host_index as usize)
                    .ok_or_else(|| Trap::Other(format!(
                        "host function '{}' (index {}) not registered", name, host_index
                    )))?;

                // Determine return arity from the function type.
                // Use module 0 as fallback for host type resolution.
                let mod_idx = self.frames.last().map(|f| f.module_idx as usize).unwrap_or(0);
                let func_type = self
                    .modules
                    .get(mod_idx)
                    .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
                    .clone();

                let return_arity = func_type.results.len();

                // Use the args already passed in by the caller (popped from the stack
                // at the Call/CallIndirect site or provided by the top-level invoke).
                let results = callback(&args)?;

                if results.len() != return_arity {
                    return Err(Trap::Other(format!(
                        "host function '{}' returned {} values, expected {}",
                        name, results.len(), return_arity
                    )));
                }

                Ok(results)
            }
        }
    }

    /// Execute the start function of the given module, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        if let Some(func_addr) = self.modules.get(module_idx)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?.start_func
        {
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }
}
