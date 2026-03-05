/// Module-linking and invocation methods for the VM.
///
/// This file contains `add_module` and `run_start`.  The `invoke` and
/// `call_function` methods live in `vm_link_aux`.

use crate::exec_call::Vm;
use crate::import_value::ImportValue;
use crate::module::Module;
use crate::trap::Trap;
use crate::types::ExternalKind;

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
}
