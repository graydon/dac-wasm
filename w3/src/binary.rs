use crate::error::DecodeError;

/// A cursor over a byte slice for reading binary WebAssembly data.
pub struct BinaryReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> BinaryReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        BinaryReader { data, position: 0 }
    }

    /// Returns the current byte offset within the input.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Returns the number of bytes remaining.
    pub fn remaining(&self) -> usize {
        self.data.len() - self.position
    }

    /// Returns true when all bytes have been consumed.
    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    /// Reads a single byte, advancing the position by one.
    pub fn read_byte(&mut self) -> Result<u8, DecodeError> {
        if self.position >= self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let byte = self.data[self.position];
        self.position += 1;
        Ok(byte)
    }

    /// Reads exactly `n` bytes as a sub-slice, advancing the position by `n`.
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.position + n > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let slice = &self.data[self.position..self.position + n];
        self.position += n;
        Ok(slice)
    }

    /// Reads a fixed-size little-endian `u32` (4 bytes).
    pub fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads an unsigned LEB128 value limited to 1 bit (boolean).
    /// The encoded byte must be `0x00` or `0x01`.
    pub fn read_varuint1(&mut self) -> Result<bool, DecodeError> {
        let byte = self.read_byte()?;
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::InvalidLeb128),
        }
    }

    /// Reads an unsigned LEB128 value limited to 7 bits (single byte, 0–127).
    pub fn read_varuint7(&mut self) -> Result<u8, DecodeError> {
        let byte = self.read_byte()?;
        if byte & 0x80 != 0 {
            return Err(DecodeError::InvalidLeb128);
        }
        Ok(byte)
    }

    /// Reads an unsigned LEB128 value limited to 32 bits.
    /// At most 5 bytes are consumed. The fifth byte must contribute at most
    /// 4 bits (i.e. its value must be ≤ 0x0F) and its high bit must be clear.
    pub fn read_varuint32(&mut self) -> Result<u32, DecodeError> {
        let mut result: u32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;

            if i == 4 {
                // 5th byte: high bit must be clear and only lower 4 bits may be set.
                if byte > 0x0F {
                    return Err(DecodeError::InvalidLeb128);
                }
                result |= (byte as u32) << shift;
                return Ok(result);
            }

            result |= ((byte & 0x7F) as u32) << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }

        // Unreachable due to loop structure, but satisfy the compiler.
        Err(DecodeError::InvalidLeb128)
    }

    /// Reads a signed LEB128 value limited to 32 bits.
    /// At most 5 bytes are consumed.
    pub fn read_varint32(&mut self) -> Result<i32, DecodeError> {
        let mut result: i32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;

            if i == 4 {
                // 5th byte: high bit must be clear. Only the lower 4 bits
                // contribute; they must sign-extend correctly.
                if byte & 0x80 != 0 {
                    return Err(DecodeError::InvalidLeb128);
                }
                // Valid 5th bytes: 0x00–0x07 (positive), 0x78–0x7F (negative sign-ext)
                // Check bits [4..6] are consistent with the sign bit (bit 3).
                let sign_and_unused = byte & 0x70;
                if sign_and_unused != 0 && sign_and_unused != 0x70 {
                    return Err(DecodeError::InvalidLeb128);
                }
                result |= (byte as i32) << shift;
                // Sign extend from bit 31 (already in place since shift == 28)
                return Ok(result);
            }

            result |= ((byte & 0x7F) as i32) << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                // Sign extend if the sign bit of the final byte is set.
                if shift < 32 && (byte & 0x40) != 0 {
                    result |= !0i32 << shift;
                }
                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }

    /// Reads a signed LEB128 value limited to 64 bits.
    /// At most 10 bytes are consumed.
    pub fn read_varint64(&mut self) -> Result<i64, DecodeError> {
        let mut result: i64 = 0;
        let mut shift: u32 = 0;

        for i in 0..10 {
            let byte = self.read_byte()?;

            if i == 9 {
                // 10th byte: high bit must be clear. Only the lowest bit
                // contributes (bit 63). Valid values: 0x00 or 0x7F
                // (for positive / negative respectively) but more precisely
                // all 7 low bits must agree with the sign.
                if byte & 0x80 != 0 {
                    return Err(DecodeError::InvalidLeb128);
                }
                let sign_and_unused = byte & 0x7E;
                if sign_and_unused != 0 && sign_and_unused != 0x7E {
                    return Err(DecodeError::InvalidLeb128);
                }
                result |= (byte as i64) << shift;
                return Ok(result);
            }

            result |= ((byte & 0x7F) as i64) << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                if shift < 64 && (byte & 0x40) != 0 {
                    result |= !0i64 << shift;
                }
                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }
}
