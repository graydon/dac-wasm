/// A ModuleInstance ties together a module's runtime state with store-level addresses.

use crate::types::{ExternalKind, FuncType};

/// Runtime module instance linking type info to store addresses.
#[derive(Debug, Clone)]
pub struct ModuleInstance {
    pub types: Vec<FuncType>,
    pub func_addrs: Vec<u32>,
    pub table_addrs: Vec<u32>,
    pub memory_addrs: Vec<u32>,
    pub global_addrs: Vec<u32>,
    pub export_map: Vec<(String, ExternalKind, u32)>,
    pub start_func: Option<u32>,
}

impl ModuleInstance {
    /// Create a new module instance with the given type section; all address lists empty.
    pub fn new(types: Vec<FuncType>) -> Self {
        ModuleInstance {
            types,
            func_addrs: Vec::new(),
            table_addrs: Vec::new(),
            memory_addrs: Vec::new(),
            global_addrs: Vec::new(),
            export_map: Vec::new(),
            start_func: None,
        }
    }

    pub fn add_func_addr(&mut self, addr: u32) {
        self.func_addrs.push(addr);
    }

    pub fn add_table_addr(&mut self, addr: u32) {
        self.table_addrs.push(addr);
    }

    pub fn add_memory_addr(&mut self, addr: u32) {
        self.memory_addrs.push(addr);
    }

    pub fn add_global_addr(&mut self, addr: u32) {
        self.global_addrs.push(addr);
    }

    pub fn add_export(&mut self, name: String, kind: ExternalKind, idx: u32) {
        self.export_map.push((name, kind, idx));
    }

    pub fn set_start(&mut self, idx: u32) {
        self.start_func = Some(idx);
    }

    /// Look up a function address by local function index.
    pub fn func_addr(&self, idx: u32) -> Option<u32> {
        self.func_addrs.get(idx as usize).copied()
    }

    /// Look up a table address by local table index.
    pub fn table_addr(&self, idx: u32) -> Option<u32> {
        self.table_addrs.get(idx as usize).copied()
    }

    /// Look up a memory address by local memory index.
    pub fn memory_addr(&self, idx: u32) -> Option<u32> {
        self.memory_addrs.get(idx as usize).copied()
    }

    /// Look up a global address by local global index.
    pub fn global_addr(&self, idx: u32) -> Option<u32> {
        self.global_addrs.get(idx as usize).copied()
    }

    /// Find an export by name, returning its kind and index.
    pub fn find_export(&self, name: &str) -> Option<(ExternalKind, u32)> {
        self.export_map
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, kind, idx)| (*kind, *idx))
    }
}
