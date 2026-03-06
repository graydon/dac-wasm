/// Edge-case tests for call_indirect: type mismatch, OOB, null entry, etc.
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
fn test_call_indirect_type_mismatch() {
    // Table index 1 has type $t1 (i32,i32)->i32, but call_indirect uses type $t0 (i32)->i32.
    let wat = "\
(module
  (type $t0 (func (param i32) (result i32)))
  (type $t1 (func (param i32 i32) (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 1)
  (func $f0 (type $t0) local.get 0 i32.const 1 i32.add)
  (func $f1 (type $t1) local.get 0 local.get 1 i32.add)
  (func (export \"go\") (result i32)
    i32.const 5
    i32.const 1
    call_indirect (type $t0))
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on type mismatch: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap on type mismatch: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap on type mismatch: {:?}", r3);
    compare_three!("type_mismatch", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_call_indirect_oob_index() {
    // Table size 2, calling index 5 — out of bounds.
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 0)
  (func (result i32) i32.const 99)
  (func (export \"go\") (result i32)
    i32.const 5 call_indirect (type 0))
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB index: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap on OOB index: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap on OOB index: {:?}", r3);
    compare_three!("oob_index", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_call_indirect_null_entry() {
    // Table size 3 but only index 0 is filled. Index 2 is uninitialized (null).
    let wat = "\
(module
  (type (func (result i32)))
  (table 3 funcref)
  (elem 0 (offset (i32.const 0)) 0)
  (func (type 0) i32.const 42)
  (func (export \"go\") (result i32)
    i32.const 2 call_indirect (type 0))
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on null entry: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap on null entry: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap on null entry: {:?}", r3);
    compare_three!("null_entry", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_call_indirect_correct_type_works() {
    // Two different-typed funcs in table. Calling func 0 with correct type succeeds.
    let wat = "\
(module
  (type $t0 (func (param i32) (result i32)))
  (type $t1 (func (param i32 i32) (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 1)
  (func (type $t0) local.get 0 i32.const 10 i32.add)
  (func (type $t1) local.get 0 local.get 1 i32.mul)
  (func (export \"go\") (result i32)
    i32.const 7
    i32.const 0
    call_indirect (type $t0))
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("correct_type", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(17)]);
}

#[test]
fn test_call_indirect_same_sig_different_func() {
    // Two funcs with same signature. Index 0 returns 100, index 1 returns 200.
    let wat = "\
(module
  (type (func (result i32)))
  (table 2 funcref)
  (elem 0 (offset (i32.const 0)) 0 1)
  (func (type 0) i32.const 100)
  (func (type 0) i32.const 200)
  (func (export \"call0\") (result i32)
    i32.const 0 call_indirect (type 0))
  (func (export \"call1\") (result i32)
    i32.const 1 call_indirect (type 0))
)";
    // Call index 0 -> 100
    let r1 = run_wat!(w1, wat, "call0", vec![]);
    let r2 = run_wat!(w2, wat, "call0", vec![]);
    let r3 = run_wat!(w3, wat, "call0", vec![]);
    compare_three!("same_sig_idx0", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(100)]);

    // Call index 1 -> 200
    let r1 = run_wat!(w1, wat, "call1", vec![]);
    let r2 = run_wat!(w2, wat, "call1", vec![]);
    let r3 = run_wat!(w3, wat, "call1", vec![]);
    compare_three!("same_sig_idx1", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(200)]);
}

#[test]
fn test_call_indirect_type_mismatch_void_vs_result() {
    // Type 0: ()->void, Type 1: ()->i32. Func 0 has type 1 (returns i32).
    // Calling with type 0 (void) should trap because return types differ.
    let wat = "\
(module
  (type $void (func))
  (type $ret (func (result i32)))
  (table 1 funcref)
  (elem 0 (offset (i32.const 0)) 0)
  (func (type $ret) i32.const 42)
  (func (export \"go\")
    i32.const 0 call_indirect (type $void))
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap void vs result mismatch: {:?}", r1);
    assert!(r2.is_err(), "w2 should trap void vs result mismatch: {:?}", r2);
    assert!(r3.is_err(), "w3 should trap void vs result mismatch: {:?}", r3);
    compare_three!("void_vs_result", r1.is_err(), r2.is_err(), r3.is_err());
}
