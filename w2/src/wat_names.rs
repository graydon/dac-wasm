//! WAT name resolution — maps `$name` identifiers to numeric indices.

use std::collections::HashMap;

/// Which index namespace a name belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Namespace {
    Type,
    Func,
    Global,
    Memory,
    Table,
    Local,
}

/// Tracks `$name` → index bindings across all WAT namespaces.
#[derive(Debug, Default)]
pub struct NameContext {
    maps: HashMap<Namespace, HashMap<String, u32>>,
}

impl NameContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind `$name` to `index` in the given namespace.
    pub fn bind(&mut self, ns: Namespace, name: &str, index: u32) {
        self.maps.entry(ns).or_default().insert(name.to_string(), index);
    }

    /// Resolve `$name` in the given namespace, returning its index if known.
    pub fn resolve(&self, ns: Namespace, name: &str) -> Option<u32> {
        self.maps.get(&ns).and_then(|m| m.get(name).copied())
    }

    /// Clear all bindings in a single namespace (used for locals per function).
    pub fn clear_namespace(&mut self, ns: Namespace) {
        if let Some(m) = self.maps.get_mut(&ns) {
            m.clear();
        }
    }
}
