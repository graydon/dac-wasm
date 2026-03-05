/// Differential tests for WAT $name resolution across w1, w2, w3.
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

#[test]
fn test_named_func_call() {
    let wat = r#"(module
  (func $sq (param i32) (result i32) local.get 0 local.get 0 i32.mul)
  (func (result i32) i32.const 9 call $sq)
  (export "f" (func 1))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("named_func_call", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(81)]);
}

#[test]
fn test_named_params() {
    let wat = r#"(module
  (func (param $x i32) (param $y i32) (result i32)
    local.get $x local.get $y i32.sub)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(50), w1::values::Value::I32(8)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(50), w2::values::Value::I32(8)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(50), w3::values::Value::I32(8)]);
    compare_three!("named_params", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(42)]);
}

#[test]
fn test_named_locals() {
    let wat = r#"(module
  (func (param i32) (result i32)
    (local $tmp i32)
    local.get 0 local.get 0 i32.mul local.set $tmp
    local.get $tmp local.get $tmp i32.add)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("named_locals", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(50)]);
}

#[test]
fn test_named_globals() {
    let wat = r#"(module
  (global $g (mut i32) (i32.const 10))
  (func (param i32) (result i32)
    local.get 0 global.get $g i32.add
    global.set $g
    global.get $g)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("named_globals", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(15)]);
}

#[test]
fn test_named_type_call_indirect() {
    let wat = r#"(module
  (type $sig (func (param i32) (result i32)))
  (table 2 funcref)
  (elem 0 (offset i32.const 0) 0 1)
  (func (param i32) (result i32) local.get 0 local.get 0 i32.add)
  (func (param i32) (result i32) local.get 0 i32.const 3 i32.mul)
  (func (param i32 i32) (result i32)
    local.get 0 local.get 1 call_indirect (type $sig))
  (export "dispatch" (func 2))
)"#;
    let r1 = run_wat!(w1, wat, "dispatch", vec![w1::values::Value::I32(7), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "dispatch", vec![w2::values::Value::I32(7), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "dispatch", vec![w3::values::Value::I32(7), w3::values::Value::I32(0)]);
    compare_three!("named_type_double", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(14)]);

    let r1 = run_wat!(w1, wat, "dispatch", vec![w1::values::Value::I32(7), w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "dispatch", vec![w2::values::Value::I32(7), w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "dispatch", vec![w3::values::Value::I32(7), w3::values::Value::I32(1)]);
    compare_three!("named_type_triple", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(21)]);
}

#[test]
fn test_mixed_named_and_numeric() {
    let wat = r#"(module
  (func $helper (param i32) (result i32) local.get 0 i32.const 1 i32.add)
  (func (param $n i32) (result i32)
    local.get $n call $helper
    local.get 0 i32.add)
  (export "f" (func 1))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(20)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(20)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(20)]);
    compare_three!("mixed_named_numeric", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(41)]);
}

#[test]
fn test_multiple_named_funcs_calling_each_other() {
    let wat = r#"(module
  (func $double (param i32) (result i32) local.get 0 i32.const 2 i32.mul)
  (func $inc (param i32) (result i32) local.get 0 i32.const 1 i32.add)
  (func $combo (param i32) (result i32)
    local.get 0 call $double call $inc)
  (export "f" (func 2))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(10)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(10)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(10)]);
    compare_three!("multi_named_funcs", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(21)]);
}

#[test]
fn test_named_params_folded_exprs() {
    let wat = r#"(module
  (func (param $a i32) (param $b i32) (result i32)
    (i32.add (local.get $a) (local.get $b)))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(13), w1::values::Value::I32(29)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(13), w2::values::Value::I32(29)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(13), w3::values::Value::I32(29)]);
    compare_three!("named_params_folded", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(42)]);
}
