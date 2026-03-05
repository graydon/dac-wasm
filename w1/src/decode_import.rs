use crate::binary::BinaryReader;
use crate::error::DecodeError;
use crate::types::{
    ExternalKind, GlobalType, Limits, MemoryType, TableType, ValueType,
};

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

/// Reads a length-prefixed UTF-8 string (varuint32 length + bytes).
pub fn read_string(reader: &mut BinaryReader) -> Result<String, DecodeError> {
    let len = reader.read_varuint32()? as usize;
    let bytes = reader.read_bytes(len)?;
    String::from_utf8(bytes.to_vec()).map_err(|_| DecodeError::InvalidUtf8)
}

/// Decodes resizable_limits: flags varuint1, min varuint32, optional max varuint32.
pub fn decode_limits(reader: &mut BinaryReader) -> Result<Limits, DecodeError> {
    let has_max = reader.read_varuint1()?;
    let min = reader.read_varuint32()?;
    let max = if has_max {
        Some(reader.read_varuint32()?)
    } else {
        None
    };
    Ok(Limits { min, max })
}

/// Decodes a table_type: elem_type (must be 0x70 = FuncRef) + limits.
pub fn decode_table_type(reader: &mut BinaryReader) -> Result<TableType, DecodeError> {
    let elem = reader.read_varuint7()?;
    if elem != 0x70 {
        return Err(DecodeError::Other(format!(
            "invalid elem_type: 0x{:02x}",
            elem
        )));
    }
    let limits = decode_limits(reader)?;
    Ok(TableType {
        element_type: crate::types::ElemType::FuncRef,
        limits,
    })
}

/// Decodes a memory_type: just limits.
pub fn decode_memory_type(reader: &mut BinaryReader) -> Result<MemoryType, DecodeError> {
    let limits = decode_limits(reader)?;
    Ok(MemoryType { limits })
}

/// Decodes a global_type: value_type varuint7 + mutability varuint1.
pub fn decode_global_type(reader: &mut BinaryReader) -> Result<GlobalType, DecodeError> {
    let vt_byte = reader.read_varuint7()?;
    let value_type =
        ValueType::from_byte(vt_byte).ok_or(DecodeError::InvalidValueType(vt_byte))?;
    let mutable_ = reader.read_varuint1()?;
    Ok(GlobalType {
        value_type,
        mutable_,
    })
}

/// Decodes a complete import section payload into a vector of `ImportEntry`.
pub fn decode_import_section(data: &[u8]) -> Result<Vec<ImportEntry>, DecodeError> {
    let mut reader = BinaryReader::new(data);
    let count = reader.read_varuint32()? as usize;
    let mut entries = Vec::with_capacity(count);

    for _ in 0..count {
        let module = read_string(&mut reader)?;
        let field = read_string(&mut reader)?;

        let kind_byte = reader.read_byte()?;
        let ext_kind =
            ExternalKind::from_byte(kind_byte).ok_or(DecodeError::Other(format!(
                "invalid external_kind: 0x{:02x}",
                kind_byte
            )))?;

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
