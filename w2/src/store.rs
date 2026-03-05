//! The WebAssembly Store — holds all runtime instances.

use crate::func_instance::FuncInstance;
use crate::global::GlobalInstance;
use crate::memory::Memory;
use crate::table::Table;

/// The Store holds all runtime memory, table, and global instances.
#[derive(Debug)]
pub struct Store {
    pub memories: Vec<Memory>,
    pub tables: Vec<Table>,
    pub globals: Vec<GlobalInstance>,
    pub funcs: Vec<FuncInstance>,
}

impl Store {
    /// Create an empty store.
    pub fn new() -> Self {
        Self {
            memories: Vec::new(),
            tables: Vec::new(),
            globals: Vec::new(),
            funcs: Vec::new(),
        }
    }

    /// Add a memory instance, returning its index.
    pub fn add_memory(&mut self, mem: Memory) -> u32 {
        let idx = self.memories.len() as u32;
        self.memories.push(mem);
        idx
    }

    /// Add a table instance, returning its index.
    pub fn add_table(&mut self, tbl: Table) -> u32 {
        let idx = self.tables.len() as u32;
        self.tables.push(tbl);
        idx
    }

    /// Add a global instance, returning its index.
    pub fn add_global(&mut self, g: GlobalInstance) -> u32 {
        let idx = self.globals.len() as u32;
        self.globals.push(g);
        idx
    }

    /// Get a shared reference to a memory by index.
    pub fn memory(&self, idx: u32) -> Option<&Memory> {
        self.memories.get(idx as usize)
    }

    /// Get a mutable reference to a memory by index.
    pub fn memory_mut(&mut self, idx: u32) -> Option<&mut Memory> {
        self.memories.get_mut(idx as usize)
    }

    /// Get a shared reference to a table by index.
    pub fn table(&self, idx: u32) -> Option<&Table> {
        self.tables.get(idx as usize)
    }

    /// Get a mutable reference to a table by index.
    pub fn table_mut(&mut self, idx: u32) -> Option<&mut Table> {
        self.tables.get_mut(idx as usize)
    }

    /// Get a shared reference to a global by index.
    pub fn global(&self, idx: u32) -> Option<&GlobalInstance> {
        self.globals.get(idx as usize)
    }

    /// Get a mutable reference to a global by index.
    pub fn global_mut(&mut self, idx: u32) -> Option<&mut GlobalInstance> {
        self.globals.get_mut(idx as usize)
    }

    /// Add a function instance, returning its index.
    pub fn add_func(&mut self, f: FuncInstance) -> u32 {
        let idx = self.funcs.len() as u32;
        self.funcs.push(f);
        idx
    }

    /// Get a shared reference to a function by index.
    pub fn func(&self, idx: u32) -> Option<&FuncInstance> {
        self.funcs.get(idx as usize)
    }
}
