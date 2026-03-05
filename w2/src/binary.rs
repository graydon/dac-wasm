use crate::error::DecodeError;

/// A cursor-style reader over a byte slice for decoding WebAssembly binary format.
pub struct BinaryReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> BinaryReader<'a> {
    /// Create a new `BinaryReader` wrapping the given byte slice.
    pub fn new(data: &'a [u8]) -> Self {
        BinaryReader { data, position: 0 }
    }

    /// Returns the current byte position in the underlying data.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Returns the number of bytes remaining to be read.
    pub fn remaining(&self) -> usize {
        self.data.len() - self.position
    }

    /// Returns `true` if there are no more bytes to read.
    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    /// Read a single byte, advancing the position by 1.
    pub fn read_byte(&mut self) -> Result<u8, DecodeError> {
        if self.position >= self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let byte = self.data[self.position];
        self.position += 1;
        Ok(byte)
    }

    /// Read `n` bytes as a slice, advancing the position by `n`.
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.position + n > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let bytes = &self.data[self.position..self.position + n];
        self.position += n;
        Ok(bytes)
    }

    /// Read a little-endian `u32`, advancing the position by 4.
    pub fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Read an unsigned LEB128 value limited to 7 bits (single byte, value 0–127).
    pub fn read_varuint7(&mut self) -> Result<u8, DecodeError> {
        let byte = self.read_byte()?;
        if byte & 0x80 != 0 {
            return Err(DecodeError::InvalidLeb128);
        }
        Ok(byte)
    }

    /// Read an unsigned LEB128 value limited to 32 bits (at most 5 bytes).
    pub fn read_varuint32(&mut self) -> Result<u32, DecodeError> {
        let mut result: u32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as u32;

            // For the 5th byte (i == 4), only the lower 4 bits may be set
            // (since 4 * 7 = 28, and we need at most 32 bits total).
            if i == 4 && (byte & 0xF0) != 0 {
                return Err(DecodeError::InvalidLeb128);
            }

            result |= low_bits << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }

        Err(DecodeError::InvalidLeb128)
    }

    /// Read a signed LEB128 value limited to 32 bits (at most 5 bytes).
    pub fn read_varint32(&mut self) -> Result<i32, DecodeError> {
        let mut result: i32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as i32;

            result |= low_bits << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                // Sign extend if the sign bit of the current byte is set.
                if shift < 32 && (byte & 0x40) != 0 {
                    result |= !0i32 << shift;
                }

                // Validate the 5th byte: upper bits must be a valid sign extension.
                if i == 4 {
                    let sign_bit = (byte & 0x40) != 0;
                    if sign_bit {
                        // All upper bits must be 1 → byte must be 0x7F or a valid
                        // continuation. For a terminal byte the valid values with
                        // the sign bit set are 0x70..=0x7F.
                        if byte & 0x70 != 0x70 {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    } else {
                        // All upper bits must be 0 → upper nibble must be 0.
                        if byte & 0x70 != 0x00 {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    }
                }

                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }

    /// Read a signed LEB128 value limited to 64 bits (at most 10 bytes).
    pub fn read_varint64(&mut self) -> Result<i64, DecodeError> {
        let mut result: i64 = 0;
        let mut shift: u32 = 0;

        for i in 0..10 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as i64;

            result |= low_bits << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                // Sign extend if the sign bit of the current byte is set.
                if shift < 64 && (byte & 0x40) != 0 {
                    result |= !0i64 << shift;
                }

                // Validate the 10th byte (i == 9): shift is 63, so only
                // bit 0 carries data and bit 6 is the sign bit.
                if i == 9 {
                    let sign_and_unused = byte & 0x7E;
                    if (byte & 0x40) != 0 {
                        // Negative: bits 1-6 must all be 1 → 0x7E
                        if sign_and_unused != 0x7E {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    } else {
                        // Positive: bits 1-6 must all be 0 → 0x00
                        if sign_and_unused != 0x00 {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    }
                }

                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }

    /// Read an unsigned LEB128 boolean (single byte, value 0 or 1).
    pub fn read_varuint1(&mut self) -> Result<bool, DecodeError> {
        let byte = self.read_byte()?;
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::InvalidLeb128),
        }
    }
}
