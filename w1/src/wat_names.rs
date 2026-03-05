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
    label_stack: Vec<Option<String>>,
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

    pub fn push_label(&mut self, name: Option<&str>) {
        self.label_stack.push(name.map(|s| s.to_string()));
    }

    pub fn pop_label(&mut self) {
        self.label_stack.pop();
    }

    pub fn resolve_label(&self, name: &str) -> Option<u32> {
        for (i, label) in self.label_stack.iter().rev().enumerate() {
            if let Some(ref n) = label {
                if n == name {
                    return Some(i as u32);
                }
            }
        }
        None
    }
}
