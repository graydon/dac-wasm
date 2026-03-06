/// Misc edge-case tests: local.tee, deep recursion, select, nop, drop.
use crate::compare_three;

macro_rules! run_wat {
    ($cr:ident, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export($export).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

#[test]
fn test_local_tee_basic() {
    let wat = "(module (func (export \"go\") (result i32) (local i32)
        i32.const 42 local.tee 0 local.get 0 i32.add))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("local_tee_basic", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(84)]));
}

#[test]
fn test_local_tee_chain() {
    let wat = "(module (func (export \"go\") (result i32) (local i32 i32)
        i32.const 10 local.tee 0
        i32.const 5 i32.add
        local.tee 1
        local.get 0
        i32.add))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("local_tee_chain", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(25)]));
}

#[test]
fn test_deep_recursion_trap() {
    let wat = "(module
        (func $recurse (call $recurse))
        (func (export \"go\") (call $recurse)))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on infinite recursion");
    assert!(r2.is_err(), "w2 should trap on infinite recursion");
    assert!(r3.is_err(), "w3 should trap on infinite recursion");
}

#[test]
fn test_recursion_with_depth() {
    let wat = "\
(module
  (func $count (param i32) (result i32)
    local.get 0
    i32.eqz
    if (result i32)
      i32.const 0
    else
      local.get 0
      i32.const 1
      i32.sub
      call $count
      local.get 0
      i32.add
    end)
  (func (export \"go\") (param i32) (result i32)
    local.get 0 call $count))";
    // n=10 → 55
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(10)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(10)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(10)]);
    compare_three!("recursion_depth_10", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(55)]));
    // n=0 → 0
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(0)]);
    compare_three!("recursion_depth_0", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(0)]));
}

#[test]
fn test_select_basic() {
    let wat = "(module (func (export \"go\") (param i32) (result i32)
        i32.const 10 i32.const 20 local.get 0 select))";
    // condition=1 → first operand (10)
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(1)]);
    compare_three!("select_true", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(10)]));
    // condition=0 → second operand (20)
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(0)]);
    compare_three!("select_false", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(20)]));
}

#[test]
fn test_select_with_neg_condition() {
    let wat = "(module (func (export \"go\") (param i32) (result i32)
        i32.const 10 i32.const 20 local.get 0 select))";
    // condition=-1 (nonzero) → first operand (10)
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(-1i32 as i32)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(-1i32 as i32)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(-1i32 as i32)]);
    compare_three!("select_neg", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(10)]));
}

#[test]
fn test_nop_does_nothing() {
    let wat = "(module (func (export \"go\") (result i32)
        nop i32.const 42 nop nop nop i32.const 1 nop i32.add))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("nop_does_nothing", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(43)]));
}

#[test]
fn test_drop_discards() {
    let wat = "(module (func (export \"go\") (result i32)
        i32.const 99 i32.const 42 drop))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("drop_discards", r1, r2, r3);
    assert_eq!(format!("{:?}", r1.unwrap()), format!("{:?}", vec![w1::values::Value::I32(99)]));
}
