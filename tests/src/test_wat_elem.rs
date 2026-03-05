/// WAT element segment tests — parse modules with (elem ...) and verify via call_indirect.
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
    ($label:expr, $wat:expr, $export:expr, $args:expr) => {
        let r1 = run_wat!(w1, $wat, $export, $args.iter().map(|v| w1::values::Value::I32(*v)).collect());
        let r2 = run_wat!(w2, $wat, $export, $args.iter().map(|v| w2::values::Value::I32(*v)).collect());
        let r3 = run_wat!(w3, $wat, $export, $args.iter().map(|v| w3::values::Value::I32(*v)).collect());
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_elem_basic() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 1)
  (func (result i32) i32.const 10)
  (func (result i32) i32.const 20)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 2)))";
    t!("elem_basic_idx0", wat, "f", &[0i32]);
    t!("elem_basic_idx1", wat, "f", &[1i32]);
}

#[test]
fn test_elem_nonzero_offset() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 4 funcref)
  (elem 0 (offset (i32.const 2)) 0)
  (func (result i32) i32.const 77)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 1)))";
    // Index 2 should succeed (func 0 placed at offset 2)
    t!("elem_nonzero_ok", wat, "f", &[2i32]);
    // Index 0 should trap (null entry)
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0)]);
    assert!(r1.is_err(), "w1 should trap on null elem at index 0");
    assert!(r2.is_err(), "w2 should trap on null elem at index 0");
    assert!(r3.is_err(), "w3 should trap on null elem at index 0");
}

#[test]
fn test_elem_named_funcs() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 1)
  (func $f0 (result i32) i32.const 100)
  (func $f1 (result i32) i32.const 200)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 2)))";
    t!("elem_named_idx0", wat, "f", &[0i32]);
    t!("elem_named_idx1", wat, "f", &[1i32]);
}

#[test]
fn test_elem_multiple_segments() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 4 funcref)
  (elem 0 (offset (i32.const 0)) 0)
  (elem 0 (offset (i32.const 3)) 1)
  (func (result i32) i32.const 11)
  (func (result i32) i32.const 33)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 2)))";
    t!("elem_multi_seg0", wat, "f", &[0i32]);
    t!("elem_multi_seg1", wat, "f", &[3i32]);
}

#[test]
fn test_elem_dispatch_table() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 4 funcref)
  (elem 0 (offset (i32.const 0)) 0 1 2 3)
  (func (result i32) i32.const 1)
  (func (result i32) i32.const 2)
  (func (result i32) i32.const 3)
  (func (result i32) i32.const 4)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 4)))";
    t!("elem_dispatch_0", wat, "f", &[0i32]);
    t!("elem_dispatch_1", wat, "f", &[1i32]);
    t!("elem_dispatch_2", wat, "f", &[2i32]);
    t!("elem_dispatch_3", wat, "f", &[3i32]);
}

#[test]
fn test_elem_oob() {
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0)
  (func (result i32) i32.const 42)
  (func (param i32) (result i32)
    local.get 0 call_indirect (type 0))
  (export \"f\" (func 1)))";
    // Index 10 is beyond table size, should trap
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(10)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(10)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(10)]);
    assert!(r1.is_err(), "w1 should trap on oob call_indirect");
    assert!(r2.is_err(), "w2 should trap on oob call_indirect");
    assert!(r3.is_err(), "w3 should trap on oob call_indirect");
}
