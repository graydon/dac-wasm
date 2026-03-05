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
pub mod store;
pub mod func_instance;
pub mod module_instance;
pub mod instantiate;
pub mod exec;
pub mod exec_control;

/// Re-export the host function callback type for convenience.
pub use exec::HostFunc;
pub mod exec_i32;
pub mod exec_i64;
pub mod exec_f32;
pub mod exec_f64;
pub mod exec_conv;
pub mod exec_mem;
pub mod wat_lex_helpers;
pub mod wat_lexer;
pub mod wat_parse_types;
pub mod wat_parse_instr_num;
pub mod wat_parse_instr;
