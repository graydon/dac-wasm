/// Runtime instance for a WebAssembly global variable.

use crate::trap::Trap;
use crate::types::ValueType;
use crate::values::Value;

/// A runtime WebAssembly global variable instance.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalInstance {
    value: Value,
    mutable_: bool,
}

impl GlobalInstance {
    /// Create a new global instance with the given initial value and mutability.
    pub fn new(value: Value, mutable_: bool) -> Self {
        Self { value, mutable_ }
    }

    /// Get the current value of this global.
    pub fn get(&self) -> Value {
        self.value.clone()
    }

    /// Set the value of this global.
    ///
    /// Returns `Err(Trap)` if the global is immutable or if the new value's
    /// type does not match the global's declared type.
    pub fn set(&mut self, val: Value) -> Result<(), Trap> {
        if !self.mutable_ {
            return Err(Trap::Other("attempt to set immutable global".into()));
        }
        if val.value_type() != self.value.value_type() {
            return Err(Trap::Other("global type mismatch".into()));
        }
        self.value = val;
        Ok(())
    }

    /// Returns whether this global is mutable.
    pub fn is_mutable(&self) -> bool {
        self.mutable_
    }

    /// Returns the value type of this global.
    pub fn value_type(&self) -> ValueType {
        self.value.value_type()
    }
}
