/// Represents a pre-resolved import value (store address) for instantiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportValue {
    /// Store address of an imported function.
    Function(u32),
    /// Store address of an imported table.
    Table(u32),
    /// Store address of an imported memory.
    Memory(u32),
    /// Store address of an imported global.
    Global(u32),
}
