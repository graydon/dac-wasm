use crate::binary::BinaryReader;
use crate::decode_code::{decode_code_section, FunctionBody};
use crate::decode_data::{decode_data_section, DataSegment};
use crate::decode_element::{decode_element_section, ElementSegment};
use crate::decode_export::{decode_export_section, ExportEntry};
use crate::decode_function::decode_function_section;
use crate::decode_global::{decode_global_section, GlobalEntry};
use crate::decode_import::{decode_import_section, ImportEntry};
use crate::decode_memory::decode_memory_section;
use crate::decode_start::decode_start_section;
use crate::decode_table::decode_table_section;
use crate::decode_type::decode_type_section;
use crate::error::DecodeError;
use crate::module_header::validate_header;
use crate::sections::{parse_sections, SectionId};
use crate::types::{FuncType, MemoryType, TableType};

/// A decoded WebAssembly module containing all MVP sections.
#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub types: Vec<FuncType>,
    pub imports: Vec<ImportEntry>,
    pub functions: Vec<u32>,
    pub tables: Vec<TableType>,
    pub memories: Vec<MemoryType>,
    pub globals: Vec<GlobalEntry>,
    pub exports: Vec<ExportEntry>,
    pub start: Option<u32>,
    pub elements: Vec<ElementSegment>,
    pub code: Vec<FunctionBody>,
    pub data: Vec<DataSegment>,
}

/// Decode a complete WebAssembly binary into a `Module`.
///
/// Validates the 8-byte header, parses raw sections, then dispatches each
/// known section to the appropriate decoder. Custom sections (id 0) are
/// silently skipped.
pub fn decode_module(bytes: &[u8]) -> Result<Module, DecodeError> {
    let mut reader = BinaryReader::new(bytes);
    validate_header(&mut reader)?;
    let sections = parse_sections(&mut reader)?;

    let mut module = Module {
        types: Vec::new(),
        imports: Vec::new(),
        functions: Vec::new(),
        tables: Vec::new(),
        memories: Vec::new(),
        globals: Vec::new(),
        exports: Vec::new(),
        start: None,
        elements: Vec::new(),
        code: Vec::new(),
        data: Vec::new(),
    };

    for section in &sections {
        match section.id {
            SectionId::Custom => { /* skip */ }
            SectionId::Type => {
                module.types = decode_type_section(&section.payload)?;
            }
            SectionId::Import => {
                module.imports = decode_import_section(&section.payload)?;
            }
            SectionId::Function => {
                module.functions = decode_function_section(&section.payload)?;
            }
            SectionId::Table => {
                module.tables = decode_table_section(&section.payload)?;
            }
            SectionId::Memory => {
                module.memories = decode_memory_section(&section.payload)?;
            }
            SectionId::Global => {
                module.globals = decode_global_section(&section.payload)?;
            }
            SectionId::Export => {
                module.exports = decode_export_section(&section.payload)?;
            }
            SectionId::Start => {
                module.start = Some(decode_start_section(&section.payload)?);
            }
            SectionId::Element => {
                module.elements = decode_element_section(&section.payload)?;
            }
            SectionId::Code => {
                module.code = decode_code_section(&section.payload)?;
            }
            SectionId::Data => {
                module.data = decode_data_section(&section.payload)?;
            }
        }
    }

    Ok(module)
}
