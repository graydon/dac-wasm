use crate::error::DecodeError;

/// A cursor-based reader over a byte slice for decoding WebAssembly binary data.
pub struct BinaryReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinaryReader<'a> {
    /// Creates a new `BinaryReader` wrapping the given byte slice.
    pub fn new(data: &'a [u8]) -> Self {
        BinaryReader { data, pos: 0 }
    }

    /// Returns the current byte position in the data.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Returns the number of bytes remaining after the current position.
    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    /// Returns `true` if there are no remaining bytes to read.
    pub fn is_empty(&self) -> bool {
        self.remaining() == 0
    }

    /// Reads a single byte, advancing the position by 1.
    pub fn read_byte(&mut self) -> Result<u8, DecodeError> {
        if self.pos >= self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let byte = self.data[self.pos];
        self.pos += 1;
        Ok(byte)
    }

    /// Reads `n` bytes as a sub-slice, advancing the position by `n`.
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        if self.pos + n > self.data.len() {
            return Err(DecodeError::UnexpectedEof);
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    /// Reads a little-endian `u32`, advancing the position by 4.
    pub fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads an unsigned LEB128 value limited to 7 bits (single byte, value 0–127).
    pub fn read_varuint7(&mut self) -> Result<u8, DecodeError> {
        let byte = self.read_byte()?;
        if byte & 0x80 != 0 {
            return Err(DecodeError::InvalidLeb128);
        }
        Ok(byte)
    }

    /// Reads an unsigned LEB128 value limited to 1 bit (single byte, value 0 or 1).
    pub fn read_varuint1(&mut self) -> Result<bool, DecodeError> {
        let byte = self.read_byte()?;
        if byte & 0x80 != 0 {
            return Err(DecodeError::InvalidLeb128);
        }
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::InvalidLeb128),
        }
    }

    /// Reads an unsigned LEB128 value limited to 32 bits (at most 5 bytes).
    pub fn read_varuint32(&mut self) -> Result<u32, DecodeError> {
        let mut result: u32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as u32;

            // For the 5th byte (i == 4), only the lowest 4 bits may be set
            // because 4 * 7 = 28 bits already consumed, and 32 - 28 = 4 bits remain.
            if i == 4 && (byte & 0xF0) != 0 {
                return Err(DecodeError::InvalidLeb128);
            }

            result |= low_bits << shift;

            if byte & 0x80 == 0 {
                return Ok(result);
            }

            shift += 7;
        }

        // If we consumed 5 bytes and never saw a terminating byte, it's invalid.
        Err(DecodeError::InvalidLeb128)
    }

    /// Reads a signed LEB128 value limited to 32 bits (at most 5 bytes).
    pub fn read_varint32(&mut self) -> Result<i32, DecodeError> {
        let mut result: i32 = 0;
        let mut shift: u32 = 0;

        for i in 0..5 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as i32;

            result |= low_bits << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                // Sign-extend if the sign bit of the current byte is set.
                if shift < 32 && (byte & 0x40) != 0 {
                    result |= !0i32 << shift;
                }

                // For the 5th byte (i == 4, shift == 35), validate that the
                // upper bits are consistent with the sign. The byte contributes
                // bits 28–31; the valid patterns are:
                //   positive/zero: byte must be 0x00..=0x07
                //   negative:      byte must be 0x78..=0x7F
                if i == 4 {
                    if byte & 0x40 == 0 {
                        // positive: upper bits must be zero
                        if byte & 0x70 != 0 {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    } else {
                        // negative: upper bits must all be one (in the 7-bit field)
                        if byte | 0x8F != 0xFF {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    }
                }

                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }

    /// Reads a signed LEB128 value limited to 64 bits (at most 10 bytes).
    pub fn read_varint64(&mut self) -> Result<i64, DecodeError> {
        let mut result: i64 = 0;
        let mut shift: u32 = 0;

        for i in 0..10 {
            let byte = self.read_byte()?;
            let low_bits = (byte & 0x7F) as i64;

            result |= low_bits << shift;
            shift += 7;

            if byte & 0x80 == 0 {
                // Sign-extend if the sign bit of the current byte is set.
                if shift < 64 && (byte & 0x40) != 0 {
                    result |= !0i64 << shift;
                }

                // For the 10th byte (i == 9, shift == 70), only bit 0 is valid
                // (since 9 * 7 = 63, we need 1 more bit for the 64th bit).
                // The valid values are 0x00 (positive) or 0x7F (negative, but
                // really only the sign bit and its repetition).
                if i == 9 {
                    if byte & 0x40 == 0 {
                        // positive: the byte must be exactly 0x00 or 0x01
                        if byte > 0x01 {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    } else {
                        // negative: the byte must be exactly 0x7E or 0x7F
                        if byte < 0x7E {
                            return Err(DecodeError::InvalidLeb128);
                        }
                    }
                }

                return Ok(result);
            }
        }

        Err(DecodeError::InvalidLeb128)
    }
}
