//! Auxiliary VM linking — call_function, run_start, and add_host_module.

use crate::exec::{Frame, HostFunc, Vm};
use crate::exec_control::precompute_branch_targets;
use crate::func_instance::FuncInstance;
use crate::module_instance::ModuleInstance;
use crate::trap::Trap;
use crate::types::{ExternalKind, FuncType};
use crate::values::Value;

impl Vm {
    /// Push a new frame for the function at `func_addr` and execute it.
    /// Parameters are popped from the value stack; declared locals are
    /// zero-initialized.
    pub(crate) fn call_function(&mut self, func_addr: u32) -> Result<(), Trap> {
        if self.frames.len() >= 64 {
            return Err(Trap::CallStackExhausted);
        }

        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other(format!("undefined function address {}", func_addr)))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
                locals: declared_locals,
            } => {
                let func_type = self.modules[module_idx as usize]
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone();

                let param_count = func_type.params.len();
                let return_arity = func_type.results.len();

                // Pop parameters from the value stack.
                if self.stack.len() < param_count {
                    return Err(Trap::Other("stack underflow on call".into()));
                }
                let mut locals: Vec<Value> =
                    self.stack.split_off(self.stack.len() - param_count);

                // Append zero-initialized declared locals.
                for vt in &declared_locals {
                    locals.push(Value::default_for(*vt));
                }

                let (end_map, else_map) = precompute_branch_targets(&code);
                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                    end_map,
                    else_map,
                };
                if self.frames.len() >= 64 {
                    return Err(Trap::CallStackExhausted);
                }
                self.frames.push(frame);
                self.execute_frame()
            }
            FuncInstance::Host { type_idx, name, host_index } => {
                // Look up the calling module to resolve the type.
                let caller_module_idx = self.frames.last()
                    .map(|f| f.module_idx)
                    .unwrap_or(0);
                let func_type = self.modules.get(caller_module_idx as usize)
                    .and_then(|m| m.types.get(type_idx as usize))
                    .ok_or_else(|| Trap::Other(format!(
                        "host function '{}': invalid type index {}", name, type_idx
                    )))?
                    .clone();

                let param_count = func_type.params.len();
                if self.stack.len() < param_count {
                    return Err(Trap::Other(format!(
                        "host function '{}': stack underflow", name
                    )));
                }
                let args = self.stack.split_off(self.stack.len() - param_count);

                let host_fn = self.host_funcs.get(host_index as usize)
                    .ok_or_else(|| Trap::Other(format!(
                        "host function '{}': invalid host index {}", name, host_index
                    )))?;
                let results = host_fn(&args)?;

                if results.len() != func_type.results.len() {
                    return Err(Trap::Other(format!(
                        "host function '{}': expected {} results, got {}",
                        name, func_type.results.len(), results.len()
                    )));
                }
                for val in results {
                    self.stack.push(val);
                }
                Ok(())
            }
        }
    }

    /// Execute the module's start function, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        let start_func = self.modules
            .get(module_idx)
            .ok_or_else(|| Trap::Other(format!("invalid module index {}", module_idx)))?
            .start_func;
        if let Some(func_idx) = start_func {
            let func_addr = self.modules[module_idx]
                .func_addr(func_idx)
                .ok_or_else(|| Trap::Other(format!("invalid start function index {}", func_idx)))?;
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }

    /// Register a host module — a named module whose exports are backed by
    /// host (native Rust) functions.  Returns the module index.
    pub fn add_host_module(
        &mut self,
        name: &str,
        funcs: Vec<(String, FuncType, Box<HostFunc>)>,
    ) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;
        let mut instance = ModuleInstance::new(Vec::new());

        for (func_name, func_type, callback) in funcs {
            let type_idx = instance.types.len() as u32;
            instance.types.push(func_type);

            let host_index = self.register_host_func(callback);
            let func_inst = FuncInstance::Host {
                type_idx,
                name: func_name.clone(),
                host_index,
            };
            let func_addr = self.store.add_func(func_inst);

            let local_idx = instance.func_addrs.len() as u32;
            instance.add_func_addr(func_addr);
            instance.add_export(func_name, ExternalKind::Function, local_idx);
        }

        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }
}
