use std::fmt;

/// Errors that can occur when decoding a WebAssembly binary module.
#[derive(Debug, Clone, PartialEq)]
pub enum DecodeError {
    UnexpectedEof,
    InvalidMagic,
    InvalidVersion,
    InvalidLeb128,
    InvalidUtf8,
    InvalidSectionId(u8),
    SectionTooLarge,
    InvalidValueType(u8),
    InvalidOpcode(u8),
    Other(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::UnexpectedEof => write!(f, "unexpected end of input"),
            DecodeError::InvalidMagic => write!(f, "invalid magic number"),
            DecodeError::InvalidVersion => write!(f, "invalid version number"),
            DecodeError::InvalidLeb128 => write!(f, "invalid LEB128 encoding"),
            DecodeError::InvalidUtf8 => write!(f, "invalid UTF-8 string"),
            DecodeError::InvalidSectionId(id) => write!(f, "invalid section id: {}", id),
            DecodeError::SectionTooLarge => write!(f, "section too large"),
            DecodeError::InvalidValueType(ty) => write!(f, "invalid value type: 0x{:02x}", ty),
            DecodeError::InvalidOpcode(op) => write!(f, "invalid opcode: 0x{:02x}", op),
            DecodeError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for DecodeError {}
