/// Tests for WAT modules with multiple exports, start functions, and complex structures.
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
fn test_many_exports() {
    let wat = "(module
  (func (export \"e1\") (result i32) i32.const 1)
  (func (export \"e2\") (result i32) i32.const 2)
  (func (export \"e3\") (result i32) i32.const 3)
  (func (export \"e4\") (result i32) i32.const 4)
  (func (export \"e5\") (result i32) i32.const 5))";
    for (name, expected) in [("e1",1),("e2",2),("e3",3),("e4",4),("e5",5)] {
        let r1 = run_wat!(w1, wat, name, vec![]);
        let r2 = run_wat!(w2, wat, name, vec![]);
        let r3 = run_wat!(w3, wat, name, vec![]);
        compare_three!(name, r1, r2, r3);
        assert_eq!(format!("{:?}", r1), format!("Ok([I32({})])", expected));
    }
}

#[test]
fn test_export_memory() {
    let wat = "(module
  (memory (export \"mem\") 1)
  (func (export \"write\") (param i32 i32) local.get 0 local.get 1 i32.store)
  (func (export \"read\") (param i32) (result i32) local.get 0 i32.load))";
    macro_rules! go { ($cr:ident) => {{
        let module = $cr::wat_parse_module::parse_wat(wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, wi) = mi.find_export("write").unwrap();
        let wa = mi.func_addr(wi).unwrap();
        let (_, ri) = mi.find_export("read").unwrap();
        let ra = mi.func_addr(ri).unwrap();
        vm.invoke(wa, vec![$cr::values::Value::I32(0), $cr::values::Value::I32(42)]).unwrap();
        let v1 = vm.invoke(ra, vec![$cr::values::Value::I32(0)]);
        vm.invoke(wa, vec![$cr::values::Value::I32(4), $cr::values::Value::I32(99)]).unwrap();
        let v2 = vm.invoke(ra, vec![$cr::values::Value::I32(4)]);
        (v1, v2)
    }};}
    let (a1, a2) = go!(w1);
    let (b1, b2) = go!(w2);
    let (c1, c2) = go!(w3);
    compare_three!("read(0)", a1, b1, c1);
    compare_three!("read(4)", a2, b2, c2);
}

#[test]
fn test_export_global() {
    let wat = "(module
  (global (export \"val\") (mut i32) (i32.const 0))
  (func (export \"get\") (result i32) global.get 0)
  (func (export \"set\") (param i32) local.get 0 global.set 0))";
    macro_rules! go { ($cr:ident) => {{
        let module = $cr::wat_parse_module::parse_wat(wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, gi) = mi.find_export("get").unwrap();
        let ga = mi.func_addr(gi).unwrap();
        let (_, si) = mi.find_export("set").unwrap();
        let sa = mi.func_addr(si).unwrap();
        let v0 = vm.invoke(ga, vec![]);
        vm.invoke(sa, vec![$cr::values::Value::I32(55)]).unwrap();
        let v1 = vm.invoke(ga, vec![]);
        (v0, v1)
    }};}
    let (a0, a1) = go!(w1);
    let (b0, b1) = go!(w2);
    let (c0, c1) = go!(w3);
    compare_three!("get_init", a0, b0, c0);
    compare_three!("get_after_set", a1, b1, c1);
}

#[test]
fn test_export_table() {
    let wat = "(module
  (type (func (result i32)))
  (func (type 0) i32.const 42)
  (table (export \"tbl\") 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (export \"call_tbl\") (result i32) i32.const 0 call_indirect (type 0)))";
    let r1 = run_wat!(w1, wat, "call_tbl", vec![]);
    let r2 = run_wat!(w2, wat, "call_tbl", vec![]);
    let r3 = run_wat!(w3, wat, "call_tbl", vec![]);
    compare_three!("call_tbl", r1, r2, r3);
    assert_eq!(format!("{:?}", r1), "Ok([I32(42)])");
}

#[test]
fn test_start_initializes_global() {
    let wat = "\
(module
  (global (mut i32) i32.const 0)
  (func i32.const 100 global.set 0)
  (func (result i32) global.get 0)
  (start 0)
  (export \"get\" (func 1)))";
    let r1 = run_wat!(w1, wat, "get", vec![]);
    let r2 = run_wat!(w2, wat, "get", vec![]);
    let r3 = run_wat!(w3, wat, "get", vec![]);
    compare_three!("start_global", r1, r2, r3);
}

#[test]
fn test_start_initializes_memory() {
    let wat = "\
(module
  (memory 1)
  (func i32.const 0 i32.const 42 i32.store)
  (func (result i32) i32.const 0 i32.load)
  (start 0)
  (export \"read\" (func 1)))";
    let r1 = run_wat!(w1, wat, "read", vec![]);
    let r2 = run_wat!(w2, wat, "read", vec![]);
    let r3 = run_wat!(w3, wat, "read", vec![]);
    compare_three!("start_mem", r1, r2, r3);
}

#[test]
fn test_mixed_param_types() {
    let wat = "(module
  (func (export \"mixed\") (param i32 i64 f32 f64) (result f64)
    local.get 0 f64.convert_i32_s
    local.get 1 f64.convert_i64_s f64.add
    local.get 2 f64.promote_f32 f64.add
    local.get 3 f64.add))";
    let r1 = run_wat!(w1, wat, "mixed", vec![
        w1::values::Value::I32(1), w1::values::Value::I64(2),
        w1::values::Value::F32(3.0f32), w1::values::Value::F64(4.0f64)]);
    let r2 = run_wat!(w2, wat, "mixed", vec![
        w2::values::Value::I32(1), w2::values::Value::I64(2),
        w2::values::Value::F32(3.0f32), w2::values::Value::F64(4.0f64)]);
    let r3 = run_wat!(w3, wat, "mixed", vec![
        w3::values::Value::I32(1), w3::values::Value::I64(2),
        w3::values::Value::F32(3.0f32), w3::values::Value::F64(4.0f64)]);
    compare_three!("mixed", r1, r2, r3);
    assert_eq!(format!("{:?}", r1), "Ok([F64(10.0)])");
}

#[test]
fn test_many_locals() {
    let wat = "(module
  (func (export \"f\") (result i32) (local i32 i32 i32 i32 i32 i32 i32 i32 i32 i32)
    i32.const 1 local.set 0
    i32.const 2 local.set 1
    i32.const 3 local.set 2
    i32.const 4 local.set 3
    i32.const 5 local.set 4
    i32.const 6 local.set 5
    i32.const 7 local.set 6
    i32.const 8 local.set 7
    i32.const 9 local.set 8
    i32.const 10 local.set 9
    local.get 0 local.get 1 i32.add
    local.get 2 i32.add local.get 3 i32.add
    local.get 4 i32.add local.get 5 i32.add
    local.get 6 i32.add local.get 7 i32.add
    local.get 8 i32.add local.get 9 i32.add))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("many_locals", r1, r2, r3);
    assert_eq!(format!("{:?}", r1), "Ok([I32(55)])");
}
