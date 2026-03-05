use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub enum Namespace {
    Types,
    Funcs,
    Globals,
    Memories,
    Tables,
    Locals,
}

#[derive(Debug, Default)]
pub struct NameContext {
    types: HashMap<String, u32>,
    funcs: HashMap<String, u32>,
    globals: HashMap<String, u32>,
    memories: HashMap<String, u32>,
    tables: HashMap<String, u32>,
    locals: HashMap<String, u32>,
}

impl NameContext {
    pub fn new() -> Self { Self::default() }

    pub fn bind(&mut self, ns: Namespace, name: String, index: u32) {
        self.map_mut(ns).insert(name, index);
    }

    pub fn resolve(&self, ns: Namespace, name: &str) -> Option<u32> {
        self.map_ref(ns).get(name).copied()
    }

    pub fn clear_locals(&mut self) {
        self.locals.clear();
    }

    fn map_mut(&mut self, ns: Namespace) -> &mut HashMap<String, u32> {
        match ns {
            Namespace::Types => &mut self.types,
            Namespace::Funcs => &mut self.funcs,
            Namespace::Globals => &mut self.globals,
            Namespace::Memories => &mut self.memories,
            Namespace::Tables => &mut self.tables,
            Namespace::Locals => &mut self.locals,
        }
    }

    fn map_ref(&self, ns: Namespace) -> &HashMap<String, u32> {
        match ns {
            Namespace::Types => &self.types,
            Namespace::Funcs => &self.funcs,
            Namespace::Globals => &self.globals,
            Namespace::Memories => &self.memories,
            Namespace::Tables => &self.tables,
            Namespace::Locals => &self.locals,
        }
    }
}
