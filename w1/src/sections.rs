use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::module_header::validate_header;

/// Identifies the type of a WebAssembly section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SectionId {
    Custom = 0,
    Type = 1,
    Import = 2,
    Function = 3,
    Table = 4,
    Memory = 5,
    Global = 6,
    Export = 7,
    Start = 8,
    Element = 9,
    Code = 10,
    Data = 11,
}

impl SectionId {
    /// Converts a raw byte to a `SectionId`, returning `None` for unknown ids.
    pub fn from_byte(b: u8) -> Option<SectionId> {
        match b {
            0 => Some(SectionId::Custom),
            1 => Some(SectionId::Type),
            2 => Some(SectionId::Import),
            3 => Some(SectionId::Function),
            4 => Some(SectionId::Table),
            5 => Some(SectionId::Memory),
            6 => Some(SectionId::Global),
            7 => Some(SectionId::Export),
            8 => Some(SectionId::Start),
            9 => Some(SectionId::Element),
            10 => Some(SectionId::Code),
            11 => Some(SectionId::Data),
            _ => None,
        }
    }

    /// Converts this `SectionId` back to its raw byte representation.
    pub fn to_byte(&self) -> u8 {
        *self as u8
    }
}

/// A raw, unparsed WebAssembly section consisting of its id and payload bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct RawSection {
    pub id: SectionId,
    pub payload: Vec<u8>,
}

/// Reads all sections from the given reader (which should be positioned just
/// past the module header) until EOF.
///
/// Known sections (id 1–11) must appear in strictly ascending order with no
/// duplicates. Custom sections (id 0) may appear anywhere and any number of
/// times.
pub fn parse_sections(reader: &mut BinaryReader) -> Result<Vec<RawSection>, DecodeError> {
    let mut sections = Vec::new();
    // Tracks the id of the last known (non-custom) section we saw, so we can
    // enforce ascending order.
    let mut last_known_id: Option<u8> = None;

    while !reader.is_empty() {
        let id_byte = reader.read_byte()?;

        let id = SectionId::from_byte(id_byte)
            .ok_or(DecodeError::InvalidSectionId(id_byte))?;

        // Enforce ordering for known (non-custom) sections.
        if id != SectionId::Custom {
            let raw = id.to_byte();
            if let Some(last) = last_known_id {
                if raw <= last {
                    return Err(DecodeError::InvalidSectionId(raw));
                }
            }
            last_known_id = Some(raw);
        }

        let payload_len = reader.read_varuint32()? as usize;
        let payload = reader.read_bytes(payload_len)?.to_vec();

        sections.push(RawSection { id, payload });
    }

    Ok(sections)
}

/// Convenience function: validates the module header and then parses all
/// sections from the remaining bytes.
pub fn parse_module(data: &[u8]) -> Result<Vec<RawSection>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    validate_header(&mut reader)?;
    parse_sections(&mut reader)
}
