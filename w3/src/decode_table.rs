use crate::binary::BinaryReader;
use crate::decode_import::decode_table_type;
use crate::error::DecodeError;
use crate::types::TableType;

/// Decodes the table section payload into a vector of table types.
pub fn decode_table_section(data: &[u8]) -> Result<Vec<TableType>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut tables = Vec::with_capacity(count);

    for _ in 0..count {
        tables.push(decode_table_type(&mut reader)?);
    }

    Ok(tables)
}
