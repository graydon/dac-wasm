use crate::trap::Trap;

pub const PAGE_SIZE: u32 = 65536;
const MAX_PAGES: u32 = 65536;

/// WebAssembly linear memory.
#[derive(Debug, Clone)]
pub struct Memory {
    pub data: Vec<u8>,
    pub min_pages: u32,
    pub max_pages: Option<u32>,
}

impl Memory {
    pub fn new(min_pages: u32, max_pages: Option<u32>) -> Self {
        let size = min_pages as usize * PAGE_SIZE as usize;
        Memory {
            data: vec![0u8; size],
            min_pages,
            max_pages,
        }
    }

    pub fn page_count(&self) -> u32 {
        (self.data.len() / PAGE_SIZE as usize) as u32
    }

    pub fn grow(&mut self, delta: u32) -> i32 {
        let old = self.page_count();
        let new_pages = old.checked_add(delta);
        let new_pages = match new_pages {
            Some(n) => n,
            None => return -1,
        };
        if new_pages > MAX_PAGES {
            return -1;
        }
        if let Some(max) = self.max_pages {
            if new_pages > max {
                return -1;
            }
        }
        self.data.resize(new_pages as usize * PAGE_SIZE as usize, 0);
        old as i32
    }

    pub fn read_bytes(&self, offset: u32, len: u32) -> Result<&[u8], Trap> {
        let start = offset as usize;
        let end = start.checked_add(len as usize)
            .ok_or(Trap::MemoryAccessOutOfBounds)?;
        if end > self.data.len() {
            return Err(Trap::MemoryAccessOutOfBounds);
        }
        Ok(&self.data[start..end])
    }

    pub fn write_bytes(&mut self, offset: u32, data: &[u8]) -> Result<(), Trap> {
        let start = offset as usize;
        let end = start.checked_add(data.len())
            .ok_or(Trap::MemoryAccessOutOfBounds)?;
        if end > self.data.len() {
            return Err(Trap::MemoryAccessOutOfBounds);
        }
        self.data[start..end].copy_from_slice(data);
        Ok(())
    }

    pub fn read_u8(&self, offset: u32) -> Result<u8, Trap> {
        self.read_bytes(offset, 1).map(|b| b[0])
    }

    pub fn read_i8(&self, offset: u32) -> Result<i8, Trap> {
        self.read_u8(offset).map(|v| v as i8)
    }

    pub fn read_u16_le(&self, offset: u32) -> Result<u16, Trap> {
        let b = self.read_bytes(offset, 2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    pub fn read_i16_le(&self, offset: u32) -> Result<i16, Trap> {
        let b = self.read_bytes(offset, 2)?;
        Ok(i16::from_le_bytes([b[0], b[1]]))
    }

    pub fn read_u32_le(&self, offset: u32) -> Result<u32, Trap> {
        let b = self.read_bytes(offset, 4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_i32_le(&self, offset: u32) -> Result<i32, Trap> {
        let b = self.read_bytes(offset, 4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_u64_le(&self, offset: u32) -> Result<u64, Trap> {
        let b = self.read_bytes(offset, 8)?;
        Ok(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    pub fn read_i64_le(&self, offset: u32) -> Result<i64, Trap> {
        let b = self.read_bytes(offset, 8)?;
        Ok(i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    pub fn read_f32_le(&self, offset: u32) -> Result<f32, Trap> {
        let b = self.read_bytes(offset, 4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_f64_le(&self, offset: u32) -> Result<f64, Trap> {
        let b = self.read_bytes(offset, 8)?;
        Ok(f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    pub fn write_u8(&mut self, offset: u32, value: u8) -> Result<(), Trap> {
        self.write_bytes(offset, &[value])
    }

    pub fn write_i8(&mut self, offset: u32, value: i8) -> Result<(), Trap> {
        self.write_bytes(offset, &[value as u8])
    }

    pub fn write_u16_le(&mut self, offset: u32, value: u16) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_i16_le(&mut self, offset: u32, value: i16) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_u32_le(&mut self, offset: u32, value: u32) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_i32_le(&mut self, offset: u32, value: i32) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_u64_le(&mut self, offset: u32, value: u64) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_i64_le(&mut self, offset: u32, value: i64) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_f32_le(&mut self, offset: u32, value: f32) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }

    pub fn write_f64_le(&mut self, offset: u32, value: f64) -> Result<(), Trap> {
        self.write_bytes(offset, &value.to_le_bytes())
    }
}
