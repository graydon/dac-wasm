/// WAT call_indirect end-to-end tests via table + elem dispatch.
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
fn test_call_indirect_basic() {
    let wat = "\
(module
  (type (func (param i32) (result i32)))
  (table 2 funcref)
  (elem 0 (offset i32.const 0) 0 1)
  (func (param i32) (result i32)
    local.get 0 local.get 0 i32.add)
  (func (param i32) (result i32)
    local.get 0 i32.const 3 i32.mul)
  (func (param i32 i32) (result i32)
    local.get 0 local.get 1 call_indirect (type 0))
  (export \"dispatch\" (func 2)))";
    // Call func 0 (double): 5 -> 10
    let r1 = run_wat!(w1, wat, "dispatch", vec![w1::values::Value::I32(5), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "dispatch", vec![w2::values::Value::I32(5), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "dispatch", vec![w3::values::Value::I32(5), w3::values::Value::I32(0)]);
    compare_three!("indirect_double", r1, r2, r3);

    // Call func 1 (triple): 5 -> 15
    let r1 = run_wat!(w1, wat, "dispatch", vec![w1::values::Value::I32(5), w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "dispatch", vec![w2::values::Value::I32(5), w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "dispatch", vec![w3::values::Value::I32(5), w3::values::Value::I32(1)]);
    compare_three!("indirect_triple", r1, r2, r3);
}

#[test]
fn test_call_indirect_oob() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (result i32) i32.const 42)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 1)))";
    // Index 5 is out of bounds
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    assert!(r1.is_err());
    assert!(r2.is_err());
    assert!(r3.is_err());
}

#[test]
fn test_call_indirect_dispatch_table() {
    // 4-function dispatch table
    let wat = "\
(module
  (type (func (param i32 i32) (result i32)))
  (table 4 funcref)
  (elem 0 (offset i32.const 0) 0 1 2 3)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.sub)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.mul)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.div_s)
  (func (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 local.get 2 call_indirect (type 0))
  (export \"op\" (func 4)))";
    // add(10,3)=13, sub(10,3)=7, mul(10,3)=30, div(10,3)=3
    for (label, op, expected) in [("add",0,13), ("sub",1,7), ("mul",2,30), ("div",3,3)] {
        let r1 = run_wat!(w1, wat, "op", vec![w1::values::Value::I32(10), w1::values::Value::I32(3), w1::values::Value::I32(op)]);
        let r2 = run_wat!(w2, wat, "op", vec![w2::values::Value::I32(10), w2::values::Value::I32(3), w2::values::Value::I32(op)]);
        let r3 = run_wat!(w3, wat, "op", vec![w3::values::Value::I32(10), w3::values::Value::I32(3), w3::values::Value::I32(op)]);
        compare_three!(label, r1, r2, r3);
        // Also verify correctness
        assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(expected)], "op={}", label);
    }
}

#[test]
fn test_call_indirect_recursive() {
    // Fibonacci via indirect call
    let wat = "\
(module
  (type (func (param i32) (result i32)))
  (table 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (param i32) (result i32)
    local.get 0 i32.const 2 i32.lt_s
    if (result i32)
      local.get 0
    else
      local.get 0 i32.const 1 i32.sub i32.const 0 call_indirect (type 0)
      local.get 0 i32.const 2 i32.sub i32.const 0 call_indirect (type 0)
      i32.add
    end)
  (export \"fib\" (func 0)))";
    let r1 = run_wat!(w1, wat, "fib", vec![w1::values::Value::I32(10)]);
    let r2 = run_wat!(w2, wat, "fib", vec![w2::values::Value::I32(10)]);
    let r3 = run_wat!(w3, wat, "fib", vec![w3::values::Value::I32(10)]);
    compare_three!("fib_10", r1, r2, r3);
    // Verify: fib(10) = 55
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(55)]);
}

#[test]
fn test_call_indirect_void() {
    // call_indirect with void function type
    let wat = "\
(module
  (type (func))
  (global (mut i32) i32.const 0)
  (table 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func global.get 0 i32.const 1 i32.add global.set 0)
  (func (result i32)
    i32.const 0 call_indirect (type 0)
    i32.const 0 call_indirect (type 0)
    global.get 0)
  (export \"f\" (func 1)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("indirect_void", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(2)]);
}
