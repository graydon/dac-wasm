//! Runtime table for WebAssembly indirect calls.

use crate::trap::Trap;

/// A runtime WebAssembly table holding optional function indices.
#[derive(Debug, Clone)]
pub struct Table {
    elements: Vec<Option<u32>>,
    min: u32,
    max: Option<u32>,
}

impl Table {
    /// Creates a new table with `min` slots, all initialized to `None`.
    pub fn new(min: u32, max: Option<u32>) -> Self {
        Self {
            elements: vec![None; min as usize],
            min,
            max,
        }
    }

    /// Returns the current number of elements in the table.
    pub fn size(&self) -> u32 {
        self.elements.len() as u32
    }

    /// Returns the element at `index`, or `Trap::UndefinedElement` if out of bounds.
    pub fn get(&self, index: u32) -> Result<Option<u32>, Trap> {
        self.elements
            .get(index as usize)
            .copied()
            .ok_or(Trap::UndefinedElement)
    }

    /// Sets the element at `index`, or returns `Trap::UndefinedElement` if out of bounds.
    pub fn set(&mut self, index: u32, value: Option<u32>) -> Result<(), Trap> {
        let slot = self
            .elements
            .get_mut(index as usize)
            .ok_or(Trap::UndefinedElement)?;
        *slot = value;
        Ok(())
    }

    /// Tries to grow the table by `delta` elements initialized to `init`.
    /// Returns the old size on success, or -1 on failure (respects max).
    pub fn grow(&mut self, delta: u32, init: Option<u32>) -> i32 {
        let old_size = self.size();
        let new_size = match old_size.checked_add(delta) {
            Some(n) => n,
            None => return -1,
        };
        if let Some(max) = self.max {
            if new_size > max {
                return -1;
            }
        }
        self.elements.resize(new_size as usize, init);
        old_size as i32
    }
}
