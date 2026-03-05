/// Multi-module linking: resolve imports against previously-loaded named modules.

use crate::exec::{Vm, HostFunc};
use crate::func_instance::FuncInstance;
use crate::instantiate::{self, ImportValue};
use crate::module::Module;
use crate::module_instance::ModuleInstance;
use crate::trap::Trap;
use crate::types::{ExternalKind, FuncType};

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

    /// Register a host module — a named module whose exports are backed by
    /// host (native Rust) functions.
    pub fn add_host_module(
        &mut self,
        name: &str,
        funcs: Vec<(String, FuncType, Box<HostFunc>)>,
    ) -> Result<u32, Trap> {
        let module_idx = self.modules.len() as u32;

        // Collect all FuncTypes first so we can build the types vec.
        let types: Vec<FuncType> = funcs.iter().map(|(_, ft, _)| ft.clone()).collect();
        let mut instance = ModuleInstance::new(types);

        for (i, (export_name, _ft, callback)) in funcs.into_iter().enumerate() {
            let type_idx = i as u32;
            let host_index = self.register_host_func(callback);
            let func_inst = FuncInstance::Host {
                type_idx,
                name: export_name.clone(),
                host_index,
            };
            let func_addr = self.store.funcs.len() as u32;
            self.store.funcs.push(func_inst);
            instance.add_func_addr(func_addr);
            // The export index is the local function index within this module.
            instance.add_export(export_name, ExternalKind::Function, i as u32);
        }

        self.modules.push(instance);
        self.module_names.push(name.to_string());
        Ok(module_idx)
    }
}
