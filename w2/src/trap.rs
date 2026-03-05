//! Runtime trap (error) types for WebAssembly execution.

use std::fmt;

/// Runtime errors that can occur during WebAssembly execution.
#[derive(Debug, Clone, PartialEq)]
pub enum Trap {
    /// Executed an `unreachable` instruction.
    Unreachable,
    /// Integer overflow during arithmetic.
    IntegerOverflow,
    /// Integer division by zero.
    IntegerDivideByZero,
    /// Invalid conversion to integer (e.g. NaN → i32).
    InvalidConversionToInteger,
    /// Table index out of bounds (undefined element).
    UndefinedElement,
    /// Table element is uninitialized (null function reference).
    UninitializedElement,
    /// Indirect call signature mismatch.
    IndirectCallTypeMismatch,
    /// Linear memory access out of bounds.
    MemoryAccessOutOfBounds,
    /// Referenced a memory that does not exist.
    UndefinedMemory,
    /// Call stack depth exceeded.
    CallStackExhausted,
    /// A catch-all for other runtime errors.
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
