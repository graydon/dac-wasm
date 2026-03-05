/// WAT inline import parse tests.
use crate::compare_three;

macro_rules! parse_wat {
    ($cr:ident, $wat:expr) => {{
        $cr::wat_parse_module::parse_wat($wat)
    }};
}

macro_rules! t {
    ($label:expr, $wat:expr) => {
        let r1 = parse_wat!(w1, $wat);
        let r2 = parse_wat!(w2, $wat);
        let r3 = parse_wat!(w3, $wat);
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_inline_import_func() {
    let wat = r#"(module
  (func (import "env" "f") (param i32) (result i32))
)"#;
    t!("inline_import_func", wat);
}

#[test]
fn test_inline_import_memory() {
    let wat = r#"(module
  (memory (import "env" "m") 1)
)"#;
    t!("inline_import_memory", wat);
}

#[test]
fn test_inline_import_table() {
    let wat = r#"(module
  (table (import "env" "t") 1 funcref)
)"#;
    t!("inline_import_table", wat);
}

#[test]
fn test_inline_import_global() {
    let wat = r#"(module
  (global (import "env" "g") i32)
)"#;
    t!("inline_import_global", wat);
}

#[test]
fn test_inline_import_with_name() {
    let wat = r#"(module
  (func $f (import "env" "f") (param i32) (result i32))
)"#;
    t!("inline_import_with_name", wat);
}

#[test]
fn test_inline_import_mixed() {
    let wat = r#"(module
  (func (import "env" "f") (param i32) (result i32))
  (func (export "double") (param i32) (result i32)
    local.get 0 i32.const 2 i32.mul)
)"#;
    t!("inline_import_mixed", wat);
}

#[test]
fn test_inline_import_with_export() {
    let wat = r#"(module
  (func (export "f") (import "env" "f") (param i32) (result i32))
)"#;
    t!("inline_import_with_export", wat);
}

#[test]
fn test_inline_import_multiple() {
    let wat = r#"(module
  (func (import "env" "f1") (param i32) (result i32))
  (func (import "env" "f2") (param i32 i32) (result i32))
  (memory (import "env" "mem") 1)
  (global (import "env" "g") i32)
  (table (import "env" "tbl") 2 funcref)
)"#;
    t!("inline_import_multiple", wat);
}
