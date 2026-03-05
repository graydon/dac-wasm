/// Tests for WAT inline export abbreviations.
use crate::compare_three;

macro_rules! run_wat {
    ($cr:ident, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export($export)
            .expect(&format!("export '{}' not found", $export));
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

macro_rules! t {
    ($label:expr, $wat:expr, $export:expr) => {
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
    };
    ($label:expr, $wat:expr, $export:expr, $a1:expr, $a2:expr, $a3:expr) => {
        let r1 = run_wat!(w1, $wat, $export, $a1);
        let r2 = run_wat!(w2, $wat, $export, $a2);
        let r3 = run_wat!(w3, $wat, $export, $a3);
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_simple_inline_export_func() {
    let wat = r#"(module
  (func (export "add") (param i32 i32) (result i32)
    local.get 0 local.get 1 i32.add)
)"#;
    t!("inline_add", wat, "add",
        vec![w1::values::Value::I32(3), w1::values::Value::I32(4)],
        vec![w2::values::Value::I32(3), w2::values::Value::I32(4)],
        vec![w3::values::Value::I32(3), w3::values::Value::I32(4)]);
}

#[test]
fn test_inline_export_with_name() {
    let wat = r#"(module
  (func $add (export "add") (param i32 i32) (result i32)
    local.get 0 local.get 1 i32.add)
)"#;
    t!("inline_named", wat, "add",
        vec![w1::values::Value::I32(10), w1::values::Value::I32(20)],
        vec![w2::values::Value::I32(10), w2::values::Value::I32(20)],
        vec![w3::values::Value::I32(10), w3::values::Value::I32(20)]);
}

#[test]
fn test_multiple_funcs_inline_exports() {
    let wat = r#"(module
  (func (export "double") (param i32) (result i32)
    local.get 0 i32.const 2 i32.mul)
  (func (export "negate") (param i32) (result i32)
    i32.const 0 local.get 0 i32.sub)
)"#;
    t!("inline_double", wat, "double",
        vec![w1::values::Value::I32(21)],
        vec![w2::values::Value::I32(21)],
        vec![w3::values::Value::I32(21)]);
    t!("inline_negate", wat, "negate",
        vec![w1::values::Value::I32(5)],
        vec![w2::values::Value::I32(5)],
        vec![w3::values::Value::I32(5)]);
}

#[test]
fn test_inline_export_memory() {
    let wat = r#"(module
  (memory (export "mem") 1)
  (func (export "f") (result i32)
    i32.const 0 i32.const 99 i32.store
    i32.const 0 i32.load)
)"#;
    t!("inline_mem", wat, "f");
}

#[test]
fn test_inline_export_global() {
    let wat = r#"(module
  (global (export "g") (mut i32) (i32.const 0))
  (func (export "inc") (result i32)
    global.get 0 i32.const 1 i32.add global.set 0 global.get 0)
)"#;
    t!("inline_global", wat, "inc");
}

#[test]
fn test_multiple_inline_exports_same_func() {
    let wat = r#"(module
  (func (export "a") (export "b") (result i32)
    i32.const 77)
)"#;
    t!("multi_export_a", wat, "a");
    t!("multi_export_b", wat, "b");
}

#[test]
fn test_inline_export_folded() {
    let wat = r#"(module
  (func (export "calc") (param i32 i32) (result i32)
    (i32.add (i32.mul (local.get 0) (i32.const 2))
             (local.get 1)))
)"#;
    t!("inline_folded", wat, "calc",
        vec![w1::values::Value::I32(5), w1::values::Value::I32(3)],
        vec![w2::values::Value::I32(5), w2::values::Value::I32(3)],
        vec![w3::values::Value::I32(5), w3::values::Value::I32(3)]);
}

#[test]
fn test_mix_inline_and_separate_exports() {
    let wat = r#"(module
  (func (export "inline_fn") (result i32)
    i32.const 10)
  (func (result i32)
    i32.const 20)
  (export "separate_fn" (func 1))
)"#;
    t!("mix_inline", wat, "inline_fn");
    t!("mix_separate", wat, "separate_fn");
}
