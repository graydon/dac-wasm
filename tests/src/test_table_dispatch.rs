/// Tests for table-based function dispatch (call_indirect) via WAT programs.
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
fn test_table_dispatch_basic() {
    // funcs 0=add1, 1=mul2, 2=zero; func 3=dispatch
    let wat = "\
(module
  (type (func (param i32) (result i32)))
  (table 3 funcref)
  (elem 0 (offset i32.const 0) 0 1 2)
  (func (param i32) (result i32) local.get 0 i32.const 1 i32.add)
  (func (param i32) (result i32) local.get 0 i32.const 2 i32.mul)
  (func (param i32) (result i32) i32.const 0)
  (func (param i32 i32) (result i32)
    local.get 0 local.get 1 call_indirect (type 0))
  (export \"dispatch\" (func 3)))";
    for (label, val, idx) in [("add1", 10i32, 0i32), ("mul2", 10, 1), ("zero", 10, 2)] {
        let r1 = run_wat!(w1, wat, "dispatch", vec![w1::values::Value::I32(val), w1::values::Value::I32(idx)]);
        let r2 = run_wat!(w2, wat, "dispatch", vec![w2::values::Value::I32(val), w2::values::Value::I32(idx)]);
        let r3 = run_wat!(w3, wat, "dispatch", vec![w3::values::Value::I32(val), w3::values::Value::I32(idx)]);
        compare_three!(label, r1, r2, r3);
    }
}

#[test]
fn test_table_computed_dispatch() {
    // funcs 0=add, 1=sub, 2=mul, 3=and; func 4=compute
    let wat = "\
(module
  (type (func (param i32 i32) (result i32)))
  (table 4 funcref)
  (elem 0 (offset i32.const 0) 0 1 2 3)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.sub)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.mul)
  (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.and)
  (func (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 local.get 2 call_indirect (type 0))
  (export \"compute\" (func 4)))";
    for (label, a, b, op) in [("add",10i32,3i32,0i32), ("sub",10,3,1), ("mul",10,3,2), ("and",15,7,3)] {
        let r1 = run_wat!(w1, wat, "compute", vec![w1::values::Value::I32(a), w1::values::Value::I32(b), w1::values::Value::I32(op)]);
        let r2 = run_wat!(w2, wat, "compute", vec![w2::values::Value::I32(a), w2::values::Value::I32(b), w2::values::Value::I32(op)]);
        let r3 = run_wat!(w3, wat, "compute", vec![w3::values::Value::I32(a), w3::values::Value::I32(b), w3::values::Value::I32(op)]);
        compare_three!(label, r1, r2, r3);
    }
}

#[test]
fn test_table_offset() {
    // funcs 0=a, 1=b placed at table offset 2; func 2=call_at
    let wat = "\
(module
  (type (func (result i32)))
  (table 5 funcref)
  (elem 0 (offset i32.const 2) 0 1)
  (func (result i32) i32.const 100)
  (func (result i32) i32.const 200)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"call_at\" (func 2)))";
    for (label, idx) in [("at2", 2i32), ("at3", 3)] {
        let r1 = run_wat!(w1, wat, "call_at", vec![w1::values::Value::I32(idx)]);
        let r2 = run_wat!(w2, wat, "call_at", vec![w2::values::Value::I32(idx)]);
        let r3 = run_wat!(w3, wat, "call_at", vec![w3::values::Value::I32(idx)]);
        compare_three!(label, r1, r2, r3);
    }
}

#[test]
fn test_table_loop_sum() {
    // funcs 0..4 return 10,20,30,40,50; func 5=sum_all loops calling each
    let wat = "\
(module
  (type (func (result i32)))
  (table 5 funcref)
  (elem 0 (offset i32.const 0) 0 1 2 3 4)
  (func (result i32) i32.const 10)
  (func (result i32) i32.const 20)
  (func (result i32) i32.const 30)
  (func (result i32) i32.const 40)
  (func (result i32) i32.const 50)
  (func (result i32) (local i32 i32)
    i32.const 0 local.set 0
    i32.const 0 local.set 1
    block
      loop
        local.get 1 i32.const 5 i32.ge_u br_if 1
        local.get 0 local.get 1 call_indirect (type 0) i32.add local.set 0
        local.get 1 i32.const 1 i32.add local.set 1
        br 0
      end
    end
    local.get 0)
  (export \"sum_all\" (func 5)))";
    let r1 = run_wat!(w1, wat, "sum_all", vec![]);
    let r2 = run_wat!(w2, wat, "sum_all", vec![]);
    let r3 = run_wat!(w3, wat, "sum_all", vec![]);
    compare_three!("loop_sum", r1, r2, r3);
}

#[test]
fn test_table_null_trap() {
    // func 0 at index 0; indices 1,2 uninitialized; func 1=call_null calls index 2
    let wat = "\
(module
  (type (func (result i32)))
  (table 3 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (result i32) i32.const 1)
  (func (result i32)
    i32.const 2 call_indirect (type 0))
  (export \"call_null\" (func 1)))";
    let r1 = run_wat!(w1, wat, "call_null", vec![]);
    let r2 = run_wat!(w2, wat, "call_null", vec![]);
    let r3 = run_wat!(w3, wat, "call_null", vec![]);
    assert!(r1.is_err(), "w1 should trap on null table entry: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap on null table entry: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap on null table entry: {:?}", r3);
    compare_three!("null_trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_table_oob_trap() {
    // func 0 at index 0; func 1=call_oob calls index 5 (table size 2)
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset i32.const 0) 0)
  (func (result i32) i32.const 1)
  (func (result i32)
    i32.const 5 call_indirect (type 0))
  (export \"call_oob\" (func 1)))";
    let r1 = run_wat!(w1, wat, "call_oob", vec![]);
    let r2 = run_wat!(w2, wat, "call_oob", vec![]);
    let r3 = run_wat!(w3, wat, "call_oob", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB table index: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap on OOB table index: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap on OOB table index: {:?}", r3);
    compare_three!("oob_trap", r1.is_err(), r2.is_err(), r3.is_err());
}
