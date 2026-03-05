use std::fmt;

/// Runtime errors (traps) that can occur during WebAssembly execution.
#[derive(Debug, Clone, PartialEq)]
pub enum Trap {
    Unreachable,
    IntegerOverflow,
    IntegerDivideByZero,
    InvalidConversionToInteger,
    UndefinedElement,
    UninitializedElement,
    IndirectCallTypeMismatch,
    MemoryAccessOutOfBounds,
    UndefinedMemory,
    CallStackExhausted,
    Other(String),
}

impl fmt::Display for Trap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Trap::Unreachable => write!(f, "unreachable instruction executed"),
            Trap::IntegerOverflow => write!(f, "integer overflow"),
            Trap::IntegerDivideByZero => write!(f, "integer divide by zero"),
            Trap::InvalidConversionToInteger => write!(f, "invalid conversion to integer"),
            Trap::UndefinedElement => write!(f, "undefined element"),
            Trap::UninitializedElement => write!(f, "uninitialized element"),
            Trap::IndirectCallTypeMismatch => write!(f, "indirect call type mismatch"),
            Trap::MemoryAccessOutOfBounds => write!(f, "out of bounds memory access"),
            Trap::UndefinedMemory => write!(f, "undefined memory"),
            Trap::CallStackExhausted => write!(f, "call stack exhausted"),
            Trap::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for Trap {}
