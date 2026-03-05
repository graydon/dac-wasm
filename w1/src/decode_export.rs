use crate::binary::BinaryReader;
use crate::decode_import::read_string;
use crate::error::DecodeError;
use crate::types::ExternalKind;

/// A single export entry from the export section.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportEntry {
    pub name: String,
    pub kind: ExternalKind,
    pub index: u32,
}

/// Decodes the export section payload into a vector of `ExportEntry`.
pub fn decode_export_section(data: &[u8]) -> Result<Vec<ExportEntry>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut entries = Vec::with_capacity(count);

    for _ in 0..count {
        let name = read_string(&mut reader)?;
        let kind_byte = reader.read_byte()?;
        let kind = ExternalKind::from_byte(kind_byte).ok_or(DecodeError::Other(format!(
            "invalid external kind: {}",
            kind_byte
        )))?;
        let index = reader.read_varuint32()?;

        entries.push(ExportEntry { name, kind, index });
    }

    Ok(entries)
}
