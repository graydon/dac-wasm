/// Tests for WAT inline import/export syntax and name resolution edge cases.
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

// 1. Inline export func returning 42
#[test]
fn test_inline_export_func() {
    let wat = r#"(module
  (func (export "f") (result i32) i32.const 42)
)"#;
    t!("inline_func_42", wat, "f");
}

// 2. Inline export memory — store then load
#[test]
fn test_inline_export_memory() {
    let wat = r#"(module
  (memory (export "mem") 1)
  (func (export "f") (result i32)
    i32.const 8 i32.const 7777 i32.store
    i32.const 8 i32.load)
)"#;
    t!("inline_mem_store_load", wat, "f");
}

// 3. Inline export global — immutable global read = 55
#[test]
fn test_inline_export_global() {
    let wat = r#"(module
  (global (export "g") i32 (i32.const 55))
  (func (export "f") (result i32) global.get 0)
)"#;
    t!("inline_global_55", wat, "f");
}

// 4. Inline export table — use table with call_indirect
#[test]
fn test_inline_export_table() {
    let wat = r#"(module
  (type (func (result i32)))
  (table (export "t") 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (result i32) i32.const 99)
  (func (export "f") (result i32) i32.const 0 call_indirect (type 0))
)"#;
    t!("inline_table_call", wat, "f");
}

// 5. Named parameters — use $x and $y
#[test]
fn test_named_params() {
    let wat = r#"(module
  (func (export "f") (param $x i32) (param $y i32) (result i32)
    local.get $x local.get $y i32.mul)
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(6), w1::values::Value::I32(7)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(6), w2::values::Value::I32(7)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(6), w3::values::Value::I32(7)]);
    compare_three!("named_params_mul", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(42)]);
}

// 6. Named locals — set and get $temp
#[test]
fn test_named_locals() {
    let wat = r#"(module
  (func (export "f") (param i32) (result i32)
    (local $temp i32)
    local.get 0 i32.const 10 i32.add local.set $temp
    local.get $temp local.get $temp i32.mul)
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(3)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(3)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(3)]);
    compare_three!("named_locals_sq", r1, r2, r3);
    // (3+10)^2 = 169
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(169)]);
}

// 7. Export 3 functions with different string names
#[test]
fn test_export_different_names() {
    let wat = r#"(module
  (func (export "add_two") (param i32) (result i32)
    local.get 0 i32.const 2 i32.add)
  (func (export "sub_one") (param i32) (result i32)
    local.get 0 i32.const 1 i32.sub)
  (func (export "mul_three") (param i32) (result i32)
    local.get 0 i32.const 3 i32.mul)
)"#;
    let v = 10i32;
    let r1 = run_wat!(w1, wat, "add_two", vec![w1::values::Value::I32(v)]);
    let r2 = run_wat!(w2, wat, "add_two", vec![w2::values::Value::I32(v)]);
    let r3 = run_wat!(w3, wat, "add_two", vec![w3::values::Value::I32(v)]);
    compare_three!("add_two", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(12)]);

    let r1 = run_wat!(w1, wat, "sub_one", vec![w1::values::Value::I32(v)]);
    let r2 = run_wat!(w2, wat, "sub_one", vec![w2::values::Value::I32(v)]);
    let r3 = run_wat!(w3, wat, "sub_one", vec![w3::values::Value::I32(v)]);
    compare_three!("sub_one", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(9)]);

    let r1 = run_wat!(w1, wat, "mul_three", vec![w1::values::Value::I32(v)]);
    let r2 = run_wat!(w2, wat, "mul_three", vec![w2::values::Value::I32(v)]);
    let r3 = run_wat!(w3, wat, "mul_three", vec![w3::values::Value::I32(v)]);
    compare_three!("mul_three", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(30)]);
}

// 8. Named type used with call_indirect
#[test]
fn test_type_use_named() {
    let wat = r#"(module
  (type $sig (func (param i32) (result i32)))
  (table 2 funcref)
  (elem 0 (offset i32.const 0) 0 1)
  (func (param i32) (result i32) local.get 0 i32.const 2 i32.mul)
  (func (param i32) (result i32) local.get 0 i32.const 5 i32.add)
  (func (export "f") (param i32 i32) (result i32)
    local.get 0 local.get 1 call_indirect (type $sig))
)"#;
    // dispatch to func 0 (double): 8 -> 16
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(8), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(8), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(8), w3::values::Value::I32(0)]);
    compare_three!("type_named_double", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(16)]);

    // dispatch to func 1 (add5): 8 -> 13
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(8), w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(8), w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(8), w3::values::Value::I32(1)]);
    compare_three!("type_named_add5", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(13)]);
}
