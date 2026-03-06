/// Tests for element segment out-of-bounds behavior at instantiation time.
use crate::compare_three;

macro_rules! instantiate_wat {
    ($cr:ident, $wat:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module)
    }};
}

/// Table of size 3. Element segment at offset 1 with 2 function refs.
/// Offset(1) + count(2) = 3 = table size. Should succeed.
#[test]
fn test_elem_exact_fit() {
    let wat = "\
(module
  (table 3 funcref)
  (func $a)
  (func $b)
  (elem 0 (offset (i32.const 1)) 0 1))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_ok(), "w1 should succeed: {:?}", r1);
    assert!(r2.is_ok(), "w2 should succeed: {:?}", r2);
    assert!(r3.is_ok(), "w3 should succeed: {:?}", r3);
    compare_three!("elem_exact_fit", r1.is_ok(), r2.is_ok(), r3.is_ok());
}

/// Table of size 3. Element at offset 2 with 2 refs (2+2=4 > 3). Should fail.
#[test]
fn test_elem_oob_offset_plus_count() {
    let wat = "\
(module
  (table 3 funcref)
  (func $a)
  (func $b)
  (elem 0 (offset (i32.const 2)) 0 1))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("elem_oob_offset_plus_count", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Table of size 2. Element at offset 5 with 1 ref. Should fail.
#[test]
fn test_elem_offset_past_end() {
    let wat = "\
(module
  (table 2 funcref)
  (func $a)
  (elem 0 (offset (i32.const 5)) 0))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("elem_offset_past_end", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Table of size 2. Element at offset 2 with 0 refs. Zero-length at boundary — should succeed.
#[test]
fn test_elem_zero_count_at_end() {
    let wat = "\
(module
  (table 2 funcref)
  (elem 0 (offset (i32.const 2))))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_ok(), "w1 should succeed: {:?}", r1);
    assert!(r2.is_ok(), "w2 should succeed: {:?}", r2);
    assert!(r3.is_ok(), "w3 should succeed: {:?}", r3);
    compare_three!("elem_zero_count_at_end", r1.is_ok(), r2.is_ok(), r3.is_ok());
}

/// Two element segments: first fits, second is OOB.
#[test]
fn test_elem_second_segment_oob() {
    let wat = "\
(module
  (table 3 funcref)
  (func $a)
  (func $b)
  (elem 0 (offset (i32.const 0)) 0 1)
  (elem 0 (offset (i32.const 2)) 0 1))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("elem_second_segment_oob", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Element segment but no table declared. Should fail.
#[test]
fn test_elem_no_table_with_elem() {
    let wat = "\
(module
  (func $a)
  (elem 0 (offset (i32.const 0)) 0))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("elem_no_table_with_elem", r1.is_err(), r2.is_err(), r3.is_err());
}
