use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::module_header::validate_header;

/// Identifies which section a given chunk of a WebAssembly module belongs to.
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
    /// Convert a raw byte into a `SectionId`, returning `None` for unrecognised values.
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

    /// Convert this `SectionId` back to its raw byte representation.
    pub fn to_byte(&self) -> u8 {
        *self as u8
    }
}

/// A raw, unparsed section from a WebAssembly binary module.
#[derive(Debug, Clone, PartialEq)]
pub struct RawSection {
    pub id: SectionId,
    pub payload: Vec<u8>,
}

/// Parse all sections from a `BinaryReader` that is already positioned past the
/// 8-byte module header.
///
/// Known sections (ids 1–11) must appear in strictly ascending order with no
/// duplicates. Custom sections (id 0) may appear anywhere and any number of
/// times.
pub fn parse_sections(reader: &mut BinaryReader) -> Result<Vec<RawSection>, DecodeError> {
    let mut sections = Vec::new();
    // Track the id of the last known (non-custom) section we saw, so we can
    // enforce ascending order.
    let mut last_known_id: Option<u8> = None;

    while !reader.is_empty() {
        let id_byte = reader.read_byte()?;
        let id = SectionId::from_byte(id_byte)
            .ok_or(DecodeError::InvalidSectionId(id_byte))?;

        // Enforce ordering for known sections (1–11).
        if id != SectionId::Custom {
            let id_val = id.to_byte();
            if let Some(last) = last_known_id {
                if id_val <= last {
                    return Err(DecodeError::Other(format!(
                        "sections out of order: section {} after section {}",
                        id_val, last
                    )));
                }
            }
            last_known_id = Some(id_val);
        }

        let payload_len = reader.read_varuint32()? as usize;
        let payload = reader.read_bytes(payload_len)?.to_vec();

        sections.push(RawSection { id, payload });
    }

    Ok(sections)
}

/// Convenience function: parse a complete WebAssembly binary (header + sections).
pub fn parse_module(data: &[u8]) -> Result<Vec<RawSection>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    validate_header(&mut reader)?;
    parse_sections(&mut reader)
}
