//! Module-linking and invocation methods for the VM.

use crate::exec::{Frame, Vm};
use crate::exec_control::precompute_branch_targets;
use crate::func_instance::FuncInstance;
use crate::instantiate::{ImportValue, instantiate};
use crate::module::Module;
use crate::trap::Trap;
use crate::types::ExternalKind;
use crate::values::Value;

impl Vm {
    /// Instantiate a wasm module, resolving its imports against previously
    /// loaded named modules, and register it under `name`.
    /// Returns the module index on success.
    pub fn add_module(&mut self, name: &str, module: &Module) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;

        // Resolve imports from previously-registered modules.
        let mut import_values = Vec::new();
        for entry in &module.imports {
            let src_mod_idx = self
                .module_names
                .iter()
                .position(|n| n == &entry.module)
                .ok_or_else(|| {
                    Trap::Other(format!(
                        "unknown import module '{}'",
                        entry.module
                    ))
                })?;
            let src_instance = &self.modules[src_mod_idx];
            let (kind, local_idx) =
                src_instance.find_export(&entry.field).ok_or_else(|| {
                    Trap::Other(format!(
                        "export '{}' not found in module '{}'",
                        entry.field, entry.module
                    ))
                })?;
            let iv = match kind {
                ExternalKind::Function => {
                    let addr = src_instance.func_addr(local_idx).ok_or_else(|| {
                        Trap::Other("invalid function export index".into())
                    })?;
                    ImportValue::Function(addr)
                }
                ExternalKind::Table => {
                    let addr = src_instance.table_addr(local_idx).ok_or_else(|| {
                        Trap::Other("invalid table export index".into())
                    })?;
                    ImportValue::Table(addr)
                }
                ExternalKind::Memory => {
                    let addr = src_instance.memory_addr(local_idx).ok_or_else(|| {
                        Trap::Other("invalid memory export index".into())
                    })?;
                    ImportValue::Memory(addr)
                }
                ExternalKind::Global => {
                    let addr = src_instance.global_addr(local_idx).ok_or_else(|| {
                        Trap::Other("invalid global export index".into())
                    })?;
                    ImportValue::Global(addr)
                }
            };
            import_values.push(iv);
        }

        let instance =
            instantiate(module, &mut self.store, module_idx, &import_values)?;
        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }

    /// Invoke a function by its store address, passing the given arguments.
    /// Returns the result values or a trap.
    pub fn invoke(&mut self, func_addr: u32, args: Vec<Value>) -> Result<Vec<Value>, Trap> {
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
                // Look up the function signature to determine return arity and local types.
                let func_type = self.modules[module_idx as usize]
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone();

                let return_arity = func_type.results.len();

                // Build locals: first the parameters, then zero-initialized locals.
                let mut locals = args;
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

                self.execute_frame()?;

                // Collect return values from the stack.
                let mut results = Vec::with_capacity(return_arity);
                for _ in 0..return_arity {
                    results.push(
                        self.stack
                            .pop()
                            .ok_or_else(|| Trap::Other("stack underflow".into()))?,
                    );
                }
                results.reverse();
                Ok(results)
            }
            FuncInstance::Host { type_idx, name, host_index } => {
                // Look up the function signature to determine parameter/result arity.
                // Use module 0 as the type source for top-level invocations.
                let func_type = self.modules.first()
                    .and_then(|m| m.types.get(type_idx as usize))
                    .ok_or_else(|| Trap::Other(format!(
                        "host function '{}': invalid type index {}", name, type_idx
                    )))?
                    .clone();

                let param_count = func_type.params.len();
                if args.len() != param_count {
                    return Err(Trap::Other(format!(
                        "host function '{}': expected {} args, got {}",
                        name, param_count, args.len()
                    )));
                }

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
                Ok(results)
            }
        }
    }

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
}
