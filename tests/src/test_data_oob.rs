/// Tests for data segment out-of-bounds behavior at instantiation time.
use crate::compare_three;

macro_rules! instantiate_wat {
    ($cr:ident, $wat:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module)
    }};
}

/// Data segment of 4 bytes at offset 65532 fits exactly in 1 page (65536 bytes).
#[test]
fn test_data_exact_fit() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 65532)) \"abcd\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_ok(), "w1 should succeed: {:?}", r1);
    assert!(r2.is_ok(), "w2 should succeed: {:?}", r2);
    assert!(r3.is_ok(), "w3 should succeed: {:?}", r3);
    compare_three!("data_exact_fit", r1.is_ok(), r2.is_ok(), r3.is_ok());
}

/// Data segment of 4 bytes at offset 65533 overflows: 65533+4=65537 > 65536.
#[test]
fn test_data_oob_offset_plus_length() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 65533)) \"abcd\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("data_oob_offset_plus_length", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Data segment at offset 65537 (past end of 1-page memory). Should fail.
#[test]
fn test_data_offset_past_end() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 65537)) \"x\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("data_offset_past_end", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Zero-length data segment at offset 65536 (== memory size). Spec says this is OK.
#[test]
fn test_data_zero_length_at_end() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 65536)) \"\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_ok(), "w1 should succeed: {:?}", r1);
    assert!(r2.is_ok(), "w2 should succeed: {:?}", r2);
    assert!(r3.is_ok(), "w3 should succeed: {:?}", r3);
    compare_three!("data_zero_length_at_end", r1.is_ok(), r2.is_ok(), r3.is_ok());
}

/// Two data segments: first fits, second is OOB. Should fail.
#[test]
fn test_data_second_segment_oob() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"hello\")
  (data 0 (offset (i32.const 65535)) \"ab\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("data_second_segment_oob", r1.is_err(), r2.is_err(), r3.is_err());
}

/// Module with a data segment but no memory declaration. Should fail.
#[test]
fn test_data_no_memory_with_data() {
    let wat = "\
(module
  (data 0 (offset (i32.const 0)) \"hello\"))";

    let r1 = instantiate_wat!(w1, wat);
    let r2 = instantiate_wat!(w2, wat);
    let r3 = instantiate_wat!(w3, wat);
    assert!(r1.is_err(), "w1 should fail: {:?}", r1);
    assert!(r2.is_err(), "w2 should fail: {:?}", r2);
    assert!(r3.is_err(), "w3 should fail: {:?}", r3);
    compare_three!("data_no_memory_with_data", r1.is_err(), r2.is_err(), r3.is_err());
}
