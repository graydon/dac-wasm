/// Module-linking and invocation methods for the VM.
///
/// This file contains `add_module` and `run_start`.  The `invoke` and
/// `call_function` methods live in `vm_link_aux`.

use crate::exec_call::{HostFunc, Vm};
use crate::func_instance::FuncInstance;
use crate::import_value::ImportValue;
use crate::module::Module;
use crate::module_instance::ModuleInstance;
use crate::trap::Trap;
use crate::types::{ExternalKind, FuncType};

impl Vm {
    /// Instantiate a wasm module, resolving its imports against previously-loaded
    /// named modules, then add it to the VM under `name`. Returns the module index.
    pub fn add_module(&mut self, name: &str, module: &Module) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;

        // Resolve imports from previously-loaded named modules.
        let mut import_values = Vec::new();
        for entry in &module.imports {
            let src_mod_pos = self
                .module_names
                .iter()
                .position(|n| n == &entry.module)
                .ok_or_else(|| {
                    Trap::Other(format!(
                        "unknown import module '{}'",
                        entry.module
                    ))
                })?;
            let src_instance = &self.modules[src_mod_pos];
            let (kind, idx) = src_instance.find_export(&entry.field).ok_or_else(|| {
                Trap::Other(format!(
                    "export '{}' not found in module '{}'",
                    entry.field, entry.module
                ))
            })?;
            let iv = match kind {
                ExternalKind::Function => {
                    let addr = src_instance.func_addr(idx).ok_or_else(|| {
                        Trap::Other("invalid function export index".into())
                    })?;
                    ImportValue::Function(addr)
                }
                ExternalKind::Table => {
                    let addr = src_instance.table_addr(idx).ok_or_else(|| {
                        Trap::Other("invalid table export index".into())
                    })?;
                    ImportValue::Table(addr)
                }
                ExternalKind::Memory => {
                    let addr = src_instance.memory_addr(idx).ok_or_else(|| {
                        Trap::Other("invalid memory export index".into())
                    })?;
                    ImportValue::Memory(addr)
                }
                ExternalKind::Global => {
                    let addr = src_instance.global_addr(idx).ok_or_else(|| {
                        Trap::Other("invalid global export index".into())
                    })?;
                    ImportValue::Global(addr)
                }
            };
            import_values.push(iv);
        }

        let instance = crate::instantiate::instantiate(
            module,
            &mut self.store,
            module_idx,
            &import_values,
        )?;
        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }

    /// Execute the start function of a module, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        let start_func = self
            .modules
            .get(module_idx)
            .ok_or_else(|| Trap::Other("invalid module index".into()))?
            .start_func;
        if let Some(func_addr) = start_func {
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }

    /// Register a host module — a named module whose exports are backed by
    /// host (native Rust) functions.  WAT-parsed modules can then import
    /// functions from this module by name.
    pub fn add_host_module(
        &mut self,
        name: &str,
        funcs: Vec<(String, FuncType, HostFunc)>,
    ) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;
        let types: Vec<FuncType> = funcs.iter().map(|(_, ft, _)| ft.clone()).collect();
        let mut instance = ModuleInstance::new(types);

        for (i, (func_name, _func_type, callback)) in funcs.into_iter().enumerate() {
            let host_index = self.register_host_func(callback);
            let func_inst = FuncInstance::Host {
                type_idx: i as u32,
                module_idx,
                host_index,
                name: func_name.clone(),
            };
            let func_addr = self.store.add_func(func_inst);
            instance.add_func_addr(func_addr);
            instance.add_export(func_name, ExternalKind::Function, i as u32);
        }

        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }
}
