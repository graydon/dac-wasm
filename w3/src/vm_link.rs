/// Multi-module linking: resolve imports against previously-loaded named modules.

use crate::exec::Vm;
use crate::instantiate::{self, ImportValue};
use crate::module::Module;
use crate::trap::Trap;
use crate::types::ExternalKind;

impl Vm {
    /// Instantiate a wasm module, automatically resolving its imports
    /// against previously-loaded named modules. The new module is
    /// registered under `name` and its module index is returned.
    pub fn add_module(&mut self, name: &str, module: &Module) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;
        let mut import_values = Vec::new();

        for imp in &module.imports {
            // Find the provider module by name.
            let provider_idx = self
                .module_names
                .iter()
                .position(|n| n == &imp.module)
                .ok_or_else(|| {
                    Trap::Other(format!(
                        "import module '{}' not found",
                        imp.module
                    ))
                })?;
            let provider = &self.modules[provider_idx];

            // Look up the export in the provider module.
            let (kind, local_idx) = provider
                .find_export(&imp.field)
                .ok_or_else(|| {
                    Trap::Other(format!(
                        "export '{}' not found in module '{}'",
                        imp.field, imp.module
                    ))
                })?;

            // Map ExternalKind + local index to an ImportValue (store address).
            let val = match kind {
                ExternalKind::Function => {
                    let addr = provider.func_addr(local_idx).ok_or_else(|| {
                        Trap::Other("func addr out of bounds".into())
                    })?;
                    ImportValue::Function(addr)
                }
                ExternalKind::Table => {
                    let addr = provider.table_addr(local_idx).ok_or_else(|| {
                        Trap::Other("table addr out of bounds".into())
                    })?;
                    ImportValue::Table(addr)
                }
                ExternalKind::Memory => {
                    let addr = provider.memory_addr(local_idx).ok_or_else(|| {
                        Trap::Other("memory addr out of bounds".into())
                    })?;
                    ImportValue::Memory(addr)
                }
                ExternalKind::Global => {
                    let addr = provider.global_addr(local_idx).ok_or_else(|| {
                        Trap::Other("global addr out of bounds".into())
                    })?;
                    ImportValue::Global(addr)
                }
            };
            import_values.push(val);
        }

        let instance = instantiate::instantiate(
            module,
            &mut self.store,
            module_idx,
            &import_values,
        )?;
        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }
}
