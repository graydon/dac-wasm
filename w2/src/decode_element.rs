use crate::binary::BinaryReader;
use crate::decode_init_expr::{decode_init_expr, InitExpr};
use crate::error::DecodeError;

/// A single element segment in the element section.
#[derive(Debug, Clone, PartialEq)]
pub struct ElementSegment {
    pub table_index: u32,
    pub offset: InitExpr,
    pub func_indices: Vec<u32>,
}

/// Decode the element section payload into a vector of element segments.
///
/// Format per entry: table_index (varuint32), offset (init_expr),
/// num_elem (varuint32), then num_elem function indices (varuint32 each).
pub fn decode_element_section(data: &[u8]) -> Result<Vec<ElementSegment>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()?;
    let mut segments = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let table_index = reader.read_varuint32()?;
        let offset = decode_init_expr(&mut reader)?;
        let num_elem = reader.read_varuint32()?;

        let mut func_indices = Vec::with_capacity(num_elem as usize);
        for _ in 0..num_elem {
            func_indices.push(reader.read_varuint32()?);
        }

        segments.push(ElementSegment {
            table_index,
            offset,
            func_indices,
        });
    }

    Ok(segments)
}
