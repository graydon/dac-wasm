/// WAT named export and start tests.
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
}

macro_rules! parse_t {
    ($label:expr, $wat:expr) => {
        let r1 = w1::wat_parse_module::parse_wat($wat);
        let r2 = w2::wat_parse_module::parse_wat($wat);
        let r3 = w3::wat_parse_module::parse_wat($wat);
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_export_func_by_name() {
    let wat = r#"(module
  (func $f (result i32) i32.const 42)
  (export "f" (func $f))
)"#;
    t!("export_func_by_name", wat, "f");
}

#[test]
fn test_export_multiple_funcs_by_name() {
    let wat = r#"(module
  (func $add (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
  (func $sub (param i32 i32) (result i32) local.get 0 local.get 1 i32.sub)
  (export "add" (func $add))
  (export "sub" (func $sub))
)"#;
    {
        let r1 = run_wat!(w1, wat, "add", vec![w1::values::Value::I32(10), w1::values::Value::I32(3)]);
        let r2 = run_wat!(w2, wat, "add", vec![w2::values::Value::I32(10), w2::values::Value::I32(3)]);
        let r3 = run_wat!(w3, wat, "add", vec![w3::values::Value::I32(10), w3::values::Value::I32(3)]);
        compare_three!("multi_export_add", r1, r2, r3);
    }
    {
        let r1 = run_wat!(w1, wat, "sub", vec![w1::values::Value::I32(10), w1::values::Value::I32(3)]);
        let r2 = run_wat!(w2, wat, "sub", vec![w2::values::Value::I32(10), w2::values::Value::I32(3)]);
        let r3 = run_wat!(w3, wat, "sub", vec![w3::values::Value::I32(10), w3::values::Value::I32(3)]);
        compare_three!("multi_export_sub", r1, r2, r3);
    }
}

#[test]
fn test_export_memory_by_name() {
    let wat = r#"(module
  (memory $mem 1)
  (export "mem" (memory $mem))
)"#;
    parse_t!("export_memory_by_name", wat);
}

#[test]
fn test_export_global_by_name() {
    let wat = r#"(module
  (global $g i32 (i32.const 99))
  (export "g" (global $g))
)"#;
    parse_t!("export_global_by_name", wat);
}

#[test]
fn test_start_by_name() {
    let wat = r#"(module
  (global $counter (mut i32) (i32.const 0))
  (func $init
    i32.const 1 global.set 0)
  (start $init)
  (func $get (result i32) global.get 0)
  (export "get" (func $get))
)"#;
    t!("start_by_name", wat, "get");
}

#[test]
fn test_mixed_named_numeric_exports() {
    let wat = r#"(module
  (func $a (result i32) i32.const 1)
  (func $b (result i32) i32.const 2)
  (func $c (result i32) i32.const 3)
  (export "a" (func $a))
  (export "b" (func 1))
  (export "c" (func $c))
)"#;
    t!("mixed_named_a", wat, "a");
    t!("mixed_numeric_b", wat, "b");
    t!("mixed_named_c", wat, "c");
}
