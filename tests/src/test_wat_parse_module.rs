use crate::compare_three;

macro_rules! wat_module {
    ($label:expr, $input:expr) => {{
        let r1 = w1::wat_parse_module::parse_wat($input);
        let r2 = w2::wat_parse_module::parse_wat($input);
        let r3 = w3::wat_parse_module::parse_wat($input);
        compare_three!($label, r1, r2, r3);
    }};
}

#[test]
fn test_empty_module() {
    wat_module!("empty", "(module)");
}

#[test]
fn test_module_with_id() {
    wat_module!("with_id", "(module $foo)");
}

#[test]
fn test_single_type() {
    wat_module!("type_void", "(module (type (func)))");
    wat_module!("type_i32_i32",
        "(module (type (func (param i32) (result i32))))");
    wat_module!("type_multi_param",
        "(module (type (func (param i32 i64) (result f32))))");
}

#[test]
fn test_multiple_types() {
    wat_module!("two_types",
        "(module (type (func)) (type (func (param i32) (result i32))))");
}

#[test]
fn test_import_func() {
    wat_module!("import_func",
        "(module (type (func (param i32))) (import \"env\" \"f\" (func (type 0))))");
}

#[test]
fn test_import_memory() {
    wat_module!("import_mem",
        "(module (import \"env\" \"mem\" (memory 1)))");
    wat_module!("import_mem_max",
        "(module (import \"env\" \"mem\" (memory 1 4)))");
}

#[test]
fn test_import_table() {
    wat_module!("import_table",
        "(module (import \"env\" \"tbl\" (table 1 funcref)))");
    wat_module!("import_table_max",
        "(module (import \"env\" \"tbl\" (table 1 10 funcref)))");
}

#[test]
fn test_import_global() {
    wat_module!("import_global",
        "(module (import \"env\" \"g\" (global i32)))");
    wat_module!("import_global_mut",
        "(module (import \"env\" \"g\" (global (mut i32))))");
}

#[test]
fn test_func_with_type() {
    wat_module!("func_typed",
        "(module (type (func)) (func (type 0)))");
    wat_module!("func_typed_param",
        "(module (type (func (param i32) (result i32))) (func (type 0)))");
}

#[test]
fn test_func_inline_type() {
    wat_module!("func_inline_void", "(module (func))");
    wat_module!("func_inline_param",
        "(module (func (param i32) (result i32)))");
}

#[test]
fn test_func_with_locals() {
    wat_module!("func_locals",
        "(module (func (local i32) (local i64)))");
    wat_module!("func_multi_local",
        "(module (func (local i32 i64 f32)))");
}

#[test]
fn test_table() {
    wat_module!("table_min",
        "(module (table 1 funcref))");
    wat_module!("table_min_max",
        "(module (table 1 10 funcref))");
}

#[test]
fn test_memory() {
    wat_module!("memory_min", "(module (memory 1))");
    wat_module!("memory_min_max", "(module (memory 1 4))");
}

#[test]
fn test_global_i32() {
    wat_module!("global_i32",
        "(module (global i32 i32.const 42))");
}

#[test]
fn test_global_i64() {
    wat_module!("global_i64",
        "(module (global i64 i64.const 100))");
}

#[test]
fn test_global_mut() {
    wat_module!("global_mut",
        "(module (global (mut i32) i32.const 0))");
}

#[test]
fn test_export_func() {
    wat_module!("export_func",
        "(module (type (func)) (func (type 0)) (export \"f\" (func 0)))");
}

#[test]
fn test_export_memory() {
    wat_module!("export_mem",
        "(module (memory 1) (export \"m\" (memory 0)))");
}

#[test]
fn test_export_table() {
    wat_module!("export_tbl",
        "(module (table 1 funcref) (export \"t\" (table 0)))");
}

#[test]
fn test_export_global() {
    wat_module!("export_global",
        "(module (global i32 i32.const 0) (export \"g\" (global 0)))");
}

#[test]
fn test_start() {
    wat_module!("start",
        "(module (type (func)) (func (type 0)) (start 0))");
}

#[test]
fn test_elem_segment() {
    wat_module!("elem",
        "(module (type (func)) (table 1 funcref) (func (type 0)) (elem 0 (offset i32.const 0) 0))");
}

#[test]
fn test_data_segment() {
    wat_module!("data",
        "(module (memory 1) (data 0 (offset i32.const 0) \"hello\"))");
}

#[test]
fn test_complex_module() {
    let wat = "\
(module
  (type (func (param i32) (result i32)))
  (type (func))
  (import \"env\" \"add\" (func (type 0)))
  (func (type 1))
  (table 1 funcref)
  (memory 1)
  (global i32 i32.const 99)
  (export \"main\" (func 1))
  (export \"mem\" (memory 0))
  (start 1)
)";
    wat_module!("complex", wat);
}
