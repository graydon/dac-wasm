/// Core WebAssembly MVP types.

/// Value types available in the MVP.
/// Binary encoding: i32=0x7f, i64=0x7e, f32=0x7d, f64=0x7c
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    I32,
    I64,
    F32,
    F64,
}

impl ValueType {
    /// Decode from the binary format byte.
    pub fn from_byte(b: u8) -> Option<ValueType> {
        match b {
            0x7f => Some(ValueType::I32),
            0x7e => Some(ValueType::I64),
            0x7d => Some(ValueType::F32),
            0x7c => Some(ValueType::F64),
            _ => None,
        }
    }

    /// Encode to the binary format byte.
    pub fn to_byte(self) -> u8 {
        match self {
            ValueType::I32 => 0x7f,
            ValueType::I64 => 0x7e,
            ValueType::F32 => 0x7d,
            ValueType::F64 => 0x7c,
        }
    }
}

/// Block signature type — either empty or a single value type.
/// Binary encoding: 0x40 for empty, or a value_type byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockType {
    Empty,
    Value(ValueType),
}

impl BlockType {
    pub fn from_byte(b: u8) -> Option<BlockType> {
        if b == 0x40 {
            Some(BlockType::Empty)
        } else {
            ValueType::from_byte(b).map(BlockType::Value)
        }
    }

    /// Number of result values: 0 for Empty, 1 for Value(_).
    pub fn arity(&self) -> usize {
        match self {
            BlockType::Empty => 0,
            BlockType::Value(_) => 1,
        }
    }
}

/// Function signature: parameter types and result types.
#[derive(Debug, Clone, PartialEq)]
pub struct FuncType {
    pub params: Vec<ValueType>,
    pub results: Vec<ValueType>,
}

/// Resizable limits (used by memories and tables).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub min: u32,
    pub max: Option<u32>,
}

/// Memory type, wrapping resizable limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryType {
    pub limits: Limits,
}

/// Element type for tables. In the MVP only `FuncRef` (anyfunc) exists.
/// Binary encoding: 0x70
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElemType {
    FuncRef,
}

impl ElemType {
    pub fn from_byte(b: u8) -> Option<ElemType> {
        match b {
            0x70 => Some(ElemType::FuncRef),
            _ => None,
        }
    }

    pub fn to_byte(self) -> u8 {
        match self {
            ElemType::FuncRef => 0x70,
        }
    }
}

/// Table type: element type + resizable limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableType {
    pub element_type: ElemType,
    pub limits: Limits,
}

/// Global type: value type + mutability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalType {
    pub value_type: ValueType,
    pub mutable_: bool,
}

/// External kind — the kind of an import or export entry.
/// Binary encoding: Function=0, Table=1, Memory=2, Global=3
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalKind {
    Function,
    Table,
    Memory,
    Global,
}

impl ExternalKind {
    pub fn from_byte(b: u8) -> Option<ExternalKind> {
        match b {
            0 => Some(ExternalKind::Function),
            1 => Some(ExternalKind::Table),
            2 => Some(ExternalKind::Memory),
            3 => Some(ExternalKind::Global),
            _ => None,
        }
    }

    pub fn to_byte(self) -> u8 {
        match self {
            ExternalKind::Function => 0,
            ExternalKind::Table => 1,
            ExternalKind::Memory => 2,
            ExternalKind::Global => 3,
        }
    }
}
