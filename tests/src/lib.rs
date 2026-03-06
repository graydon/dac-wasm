// Differential tests comparing w1, w2, w3

pub mod helpers;

#[cfg(test)]
mod test_value_type;
#[cfg(test)]
mod test_values;
#[cfg(test)]
mod test_opcode;
#[cfg(test)]
mod test_external_kind;
#[cfg(test)]
mod test_leb128;
#[cfg(test)]
mod test_module_header;
#[cfg(test)]
mod test_sections;
#[cfg(test)]
mod test_decode_type;
#[cfg(test)]
mod test_decode_function;
#[cfg(test)]
mod test_decode_import;
#[cfg(test)]
mod test_decode_table;
#[cfg(test)]
mod test_decode_memory;
#[cfg(test)]
mod test_decode_export;
#[cfg(test)]
mod test_decode_start;
#[cfg(test)]
mod test_decode_init_expr;
#[cfg(test)]
mod test_decode_global;
#[cfg(test)]
mod test_decode_element;
#[cfg(test)]
mod test_decode_code;
#[cfg(test)]
mod test_decode_data;
#[cfg(test)]
mod test_instruction;
#[cfg(test)]
mod test_module;
#[cfg(test)]
mod test_trap;
#[cfg(test)]
mod test_memory;
#[cfg(test)]
mod test_global;
#[cfg(test)]
mod test_table;
#[cfg(test)]
mod test_store;
#[cfg(test)]
mod test_module_instance;
#[cfg(test)]
mod test_instantiate;
#[cfg(test)]
mod test_import;
#[cfg(test)]
mod test_import_mem;
#[cfg(test)]
mod test_exec;
#[cfg(test)]
mod test_exec_i32;
#[cfg(test)]
mod test_exec_i64;
#[cfg(test)]
mod test_exec_f32;
#[cfg(test)]
mod test_exec_f64;
#[cfg(test)]
mod test_exec_conv;
#[cfg(test)]
mod test_exec_mem;
#[cfg(test)]
mod test_exec_control;
#[cfg(test)]
mod test_exec_call;
#[cfg(test)]
mod test_exec_runtime;
#[cfg(test)]
mod test_host_func;
#[cfg(test)]
mod test_multi_module;
#[cfg(test)]
mod test_fuzz_int;
#[cfg(test)]
mod test_fuzz_float;
#[cfg(test)]
mod test_fuzz_memory;
#[cfg(test)]
mod test_wat_lexer;
#[cfg(test)]
mod test_wat_parse_types;
#[cfg(test)]
mod test_wat_parse_instr;
#[cfg(test)]
mod test_wat_parse_module;
#[cfg(test)]
mod test_wat_exec;
#[cfg(test)]
mod test_wat_exec_ext;
#[cfg(test)]
mod test_wat_call_indirect;
#[cfg(test)]
mod test_wat_folded;
#[cfg(test)]
mod test_wat_names;
#[cfg(test)]
mod test_wat_labels;
#[cfg(test)]
mod test_wat_inline_export;
#[cfg(test)]
mod test_wat_inline_import;
#[cfg(test)]
mod test_wat_elem;
#[cfg(test)]
mod test_wat_data;
#[cfg(test)]
mod test_wat_stress;
#[cfg(test)]
mod test_wat_comments_hex;
#[cfg(test)]
mod test_wat_integration;
#[cfg(test)]
mod test_wat_linking;
#[cfg(test)]
mod test_wat_named_exports;
#[cfg(test)]
mod test_wat_host_func;
#[cfg(test)]
mod test_trunc_boundary;
#[cfg(test)]
mod test_wat_errors;
#[cfg(test)]
mod test_br_table_edge;
#[cfg(test)]
mod test_data_oob;
#[cfg(test)]
mod test_elem_oob;
#[cfg(test)]
mod test_call_indirect_edge;
#[cfg(test)]
mod test_trap_edge;
#[cfg(test)]
mod test_memory_grow_edge;
#[cfg(test)]
mod test_float_special;
#[cfg(test)]
mod test_float_mem;
#[cfg(test)]
mod test_conv_edge;
#[cfg(test)]
mod test_conv_trap;
#[cfg(test)]
mod test_misc_edge;
#[cfg(test)]
mod test_misc_instr;
#[cfg(test)]
mod test_i64_wat;
#[cfg(test)]
mod test_i64_bitwise;
#[cfg(test)]
mod test_bitwise;
#[cfg(test)]
mod test_i32_cmp;
#[cfg(test)]
mod test_i64_cmp;
#[cfg(test)]
mod test_programs;
#[cfg(test)]
mod test_programs2;
#[cfg(test)]
mod test_programs3;
#[cfg(test)]
mod test_global_wat;
#[cfg(test)]
mod test_control_flow;
#[cfg(test)]
mod test_br_table;
#[cfg(test)]
mod test_i32_arith_wat;
#[cfg(test)]
mod test_i64_arith_edge;
#[cfg(test)]
mod test_float_arith_wat;
#[cfg(test)]
mod test_float_cmp;
#[cfg(test)]
mod test_mem_width;
#[cfg(test)]
mod test_mem_oob;
#[cfg(test)]
mod test_random_stress;
#[cfg(test)]
mod test_random_stress2;
#[cfg(test)]
mod test_random_stress3;
#[cfg(test)]
mod test_table_dispatch;
#[cfg(test)]
mod test_linking2;
#[cfg(test)]
mod test_reinterpret;
#[cfg(test)]
mod test_multi_export;
#[cfg(test)]
mod test_data_segment_wat;
#[cfg(test)]
mod test_f32_compute;
#[cfg(test)]
mod test_f64_compute;
#[cfg(test)]
mod test_stack_expr;
#[cfg(test)]
mod test_inline_wat;
#[cfg(test)]
mod test_nan_propagation;
#[cfg(test)]
mod test_nested_loops;