use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::{ElemType, ExternalKind, GlobalType, Limits, MemoryType, TableType, ValueType};

#[derive(Debug, Clone, PartialEq)]
pub enum ImportKind {
    Function(u32),
    Table(TableType),
    Memory(MemoryType),
    Global(GlobalType),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportEntry {
    pub module: String,
    pub field: String,
    pub kind: ImportKind,
}

/// Read a length-prefixed UTF-8 string: varuint32 length, then that many bytes.
pub fn read_string(reader: &mut BinaryReader) -> Result<String, DecodeError> {
    let len = reader.read_varuint32()? as usize;
    let bytes = reader.read_bytes(len)?;
    String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidUtf8)
}

/// Decode resizable limits: flags varuint1, min varuint32, optional max varuint32.
pub fn decode_limits(reader: &mut BinaryReader) -> Result<Limits, DecodeError> {
    let flags = reader.read_varuint7()?;
    let min = reader.read_varuint32()?;
    let max = if flags & 0x01 != 0 {
        Some(reader.read_varuint32()?)
    } else {
        None
    };
    Ok(Limits { min, max })
}

/// Decode a table type: element_type varuint7 (must be 0x70 = FuncRef), then limits.
pub fn decode_table_type(reader: &mut BinaryReader) -> Result<TableType, DecodeError> {
    let elem_byte = reader.read_varuint7()?;
    if elem_byte != 0x70 {
        return Err(DecodeError::Other(format!(
            "invalid table element type: 0x{:02x}",
            elem_byte
        )));
    }
    let limits = decode_limits(reader)?;
    Ok(TableType {
        element_type: ElemType::FuncRef,
        limits,
    })
}

/// Decode a memory type: just limits.
pub fn decode_memory_type(reader: &mut BinaryReader) -> Result<MemoryType, DecodeError> {
    let limits = decode_limits(reader)?;
    Ok(MemoryType { limits })
}

/// Decode a global type: value_type varuint7, mutability varuint1.
pub fn decode_global_type(reader: &mut BinaryReader) -> Result<GlobalType, DecodeError> {
    let vt_byte = reader.read_varuint7()?;
    let value_type =
        ValueType::from_byte(vt_byte).ok_or(DecodeError::InvalidValueType(vt_byte))?;
    let mutability = reader.read_varuint7()?;
    Ok(GlobalType {
        value_type,
        mutable_: mutability != 0,
    })
}

/// Decode the full import section payload into a vector of import entries.
pub fn decode_import_section(data: &[u8]) -> Result<Vec<ImportEntry>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut entries = Vec::with_capacity(count);

    for _ in 0..count {
        let module = read_string(&mut reader)?;
        let field = read_string(&mut reader)?;
        let kind_byte = reader.read_varuint7()?;
        let ext_kind = ExternalKind::from_byte(kind_byte)
            .ok_or_else(|| DecodeError::Other(format!("invalid external kind: {}", kind_byte)))?;

        let kind = match ext_kind {
            ExternalKind::Function => {
                let type_index = reader.read_varuint32()?;
                ImportKind::Function(type_index)
            }
            ExternalKind::Table => ImportKind::Table(decode_table_type(&mut reader)?),
            ExternalKind::Memory => ImportKind::Memory(decode_memory_type(&mut reader)?),
            ExternalKind::Global => ImportKind::Global(decode_global_type(&mut reader)?),
        };

        entries.push(ImportEntry {
            module,
            field,
            kind,
        });
    }

    Ok(entries)
}
