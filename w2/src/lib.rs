// WebAssembly interpreter implementation 2

pub mod binary;
pub mod decode_code;
pub mod decode_data;
pub mod decode_element;
pub mod decode_export;
pub mod decode_function;
pub mod decode_global;
pub mod decode_import;
pub mod decode_init_expr;
pub mod decode_memory;
pub mod decode_start;
pub mod decode_table;
pub mod decode_type;
pub mod error;
pub mod module_header;
pub mod types;
pub mod values;
pub mod instruction;
pub mod module;
pub mod opcode;
pub mod sections;
pub mod table;
pub mod trap;
pub mod memory;
pub mod global;
