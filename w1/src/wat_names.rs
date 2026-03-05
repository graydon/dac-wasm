use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Namespace {
    Type,
    Func,
    Global,
    Memory,
    Table,
    Local,
}

#[derive(Debug, Default)]
pub struct NameContext {
    maps: HashMap<Namespace, HashMap<String, u32>>,
}

impl NameContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bind(&mut self, ns: Namespace, name: &str, index: u32) {
        self.maps.entry(ns).or_default().insert(name.to_string(), index);
    }

    pub fn resolve(&self, ns: Namespace, name: &str) -> Option<u32> {
        self.maps.get(&ns)?.get(name).copied()
    }

    pub fn clear_locals(&mut self) {
        self.maps.remove(&Namespace::Local);
    }
}
