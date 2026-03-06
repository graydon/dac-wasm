/// Differential tests for memory out-of-bounds access and boundary conditions.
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

// Store 42 at address 65532 (last valid 4-byte aligned addr), then load it back.
const LOAD_BOUNDARY_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 65532 i32.const 42 i32.store i32.const 65532 i32.load))";

// i32.load at address 65533 — needs bytes 65533..65536, but max offset is 65535. Trap.
const LOAD_OOB_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 65533 i32.load))";

// i32.store at address 65533. Trap.
const STORE_OOB_WAT: &str = "(module (memory 1) (func (export \"f\") i32.const 65533 i32.const 1 i32.store))";

// i32.load8_u at address 65535 (last byte). Should succeed (memory is zeroed).
const LOAD8_LAST_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 65535 i32.load8_u))";

// i32.load8_u at address 65536. Trap.
const LOAD8_OOB_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 65536 i32.load8_u))";

// Test i32.load with offset. load_ok: base 65528 + offset 4 = 65532 (ok).
// load_oob: base 65529 + offset 4 = 65533 (oob for 4-byte load).
const LOAD_OFFSET_WAT: &str = "(module (memory 1) (func (export \"load_ok\") (result i32) i32.const 65528 i32.load offset=4) (func (export \"load_oob\") (result i32) i32.const 65529 i32.load offset=4))";

// i64.load needs 8 bytes. Last valid address = 65528.
const I64_BOUNDARY_WAT: &str = "(module (memory 1) (func (export \"ok\") (result i64) i32.const 65528 i64.load) (func (export \"oob\") (result i64) i32.const 65529 i64.load))";

// Store and load at address 0 with explicit offset=0.
const ZERO_OFFSET_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 0 i32.const 99 i32.store offset=0 i32.const 0 i32.load offset=0))";

#[test]
fn test_load_at_boundary() {
    let r1 = run_wat!(w1, LOAD_BOUNDARY_WAT, "f", vec![]);
    let r2 = run_wat!(w2, LOAD_BOUNDARY_WAT, "f", vec![]);
    let r3 = run_wat!(w3, LOAD_BOUNDARY_WAT, "f", vec![]);
    compare_three!("load_at_boundary", r1, r2, r3);
}

#[test]
fn test_load_oob_by_one() {
    let r1 = run_wat!(w1, LOAD_OOB_WAT, "f", vec![]);
    let r2 = run_wat!(w2, LOAD_OOB_WAT, "f", vec![]);
    let r3 = run_wat!(w3, LOAD_OOB_WAT, "f", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB i32.load");
    assert!(r2.is_err(), "w2 should trap on OOB i32.load");
    assert!(r3.is_err(), "w3 should trap on OOB i32.load");
}

#[test]
fn test_store_oob() {
    let r1 = run_wat!(w1, STORE_OOB_WAT, "f", vec![]);
    let r2 = run_wat!(w2, STORE_OOB_WAT, "f", vec![]);
    let r3 = run_wat!(w3, STORE_OOB_WAT, "f", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB i32.store");
    assert!(r2.is_err(), "w2 should trap on OOB i32.store");
    assert!(r3.is_err(), "w3 should trap on OOB i32.store");
}

#[test]
fn test_load8_at_last_byte() {
    let r1 = run_wat!(w1, LOAD8_LAST_WAT, "f", vec![]);
    let r2 = run_wat!(w2, LOAD8_LAST_WAT, "f", vec![]);
    let r3 = run_wat!(w3, LOAD8_LAST_WAT, "f", vec![]);
    compare_three!("load8_at_last_byte", r1, r2, r3);
}

#[test]
fn test_load8_oob() {
    let r1 = run_wat!(w1, LOAD8_OOB_WAT, "f", vec![]);
    let r2 = run_wat!(w2, LOAD8_OOB_WAT, "f", vec![]);
    let r3 = run_wat!(w3, LOAD8_OOB_WAT, "f", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB i32.load8_u");
    assert!(r2.is_err(), "w2 should trap on OOB i32.load8_u");
    assert!(r3.is_err(), "w3 should trap on OOB i32.load8_u");
}

#[test]
fn test_load_with_offset() {
    // base 65528 + offset 4 = 65532 → valid
    let r1 = run_wat!(w1, LOAD_OFFSET_WAT, "load_ok", vec![]);
    let r2 = run_wat!(w2, LOAD_OFFSET_WAT, "load_ok", vec![]);
    let r3 = run_wat!(w3, LOAD_OFFSET_WAT, "load_ok", vec![]);
    compare_three!("load_offset_ok", r1, r2, r3);

    // base 65529 + offset 4 = 65533 → OOB
    let r1 = run_wat!(w1, LOAD_OFFSET_WAT, "load_oob", vec![]);
    let r2 = run_wat!(w2, LOAD_OFFSET_WAT, "load_oob", vec![]);
    let r3 = run_wat!(w3, LOAD_OFFSET_WAT, "load_oob", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB offset load");
    assert!(r2.is_err(), "w2 should trap on OOB offset load");
    assert!(r3.is_err(), "w3 should trap on OOB offset load");
}

#[test]
fn test_i64_load_boundary() {
    // i64.load at 65528 (8 bytes: 65528..65535) → valid
    let r1 = run_wat!(w1, I64_BOUNDARY_WAT, "ok", vec![]);
    let r2 = run_wat!(w2, I64_BOUNDARY_WAT, "ok", vec![]);
    let r3 = run_wat!(w3, I64_BOUNDARY_WAT, "ok", vec![]);
    compare_three!("i64_load_boundary_ok", r1, r2, r3);

    // i64.load at 65529 → OOB
    let r1 = run_wat!(w1, I64_BOUNDARY_WAT, "oob", vec![]);
    let r2 = run_wat!(w2, I64_BOUNDARY_WAT, "oob", vec![]);
    let r3 = run_wat!(w3, I64_BOUNDARY_WAT, "oob", vec![]);
    assert!(r1.is_err(), "w1 should trap on OOB i64.load");
    assert!(r2.is_err(), "w2 should trap on OOB i64.load");
    assert!(r3.is_err(), "w3 should trap on OOB i64.load");
}

#[test]
fn test_store_and_load_zero_offset() {
    let r1 = run_wat!(w1, ZERO_OFFSET_WAT, "f", vec![]);
    let r2 = run_wat!(w2, ZERO_OFFSET_WAT, "f", vec![]);
    let r3 = run_wat!(w3, ZERO_OFFSET_WAT, "f", vec![]);
    compare_three!("store_load_zero_offset", r1, r2, r3);
}
