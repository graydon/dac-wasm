/// WAT data segment tests — parse modules with (data ...) and verify memory init.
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

/// Load 3 ASCII bytes from offset 0 ("hello"), combine: b0 | (b1<<8) | (b2<<16)
#[test]
fn test_data_simple_ascii() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"hello\")
  (func (result i32)
    i32.const 0 i32.load8_u
    i32.const 1 i32.load8_u
    i32.const 8 i32.shl
    i32.or
    i32.const 2 i32.load8_u
    i32.const 16 i32.shl
    i32.or)
  (export \"f\" (func 0)))";
    t!("data_simple_ascii", wat, "f");
}

/// Data at offset 100 with "AB"; load bytes at 100 and 101, combine.
#[test]
fn test_data_nonzero_offset() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 100)) \"AB\")
  (func (result i32)
    i32.const 100 i32.load8_u
    i32.const 101 i32.load8_u
    i32.const 8 i32.shl
    i32.or)
  (export \"f\" (func 0)))";
    t!("data_nonzero_offset", wat, "f");
}

/// Two data segments at different offsets, verify both are initialized.
#[test]
fn test_data_multiple_segments() {
    // Segment 1: "XY" at offset 0, Segment 2: "ZW" at offset 200
    // func: load8_u(0) + load8_u(200)
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"XY\")
  (data 0 (offset (i32.const 200)) \"ZW\")
  (func (result i32)
    i32.const 0 i32.load8_u
    i32.const 200 i32.load8_u
    i32.add)
  (export \"f\" (func 0)))";
    t!("data_multiple_segments", wat, "f");
}

/// Data with hex escape sequences: \00\ff\42, load individual bytes.
#[test]
fn test_data_hex_escapes() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\00\\ff\\42\")
  (func (result i32)
    i32.const 0 i32.load8_u
    i32.const 1 i32.load8_u
    i32.const 8 i32.shl
    i32.or
    i32.const 2 i32.load8_u
    i32.const 16 i32.shl
    i32.or)
  (export \"f\" (func 0)))";
    t!("data_hex_escapes", wat, "f");
}

/// 4-byte data segment, read as full i32.load (little-endian).
#[test]
fn test_data_i32_load() {
    // bytes: 0x01, 0x02, 0x03, 0x04 => LE i32 = 0x04030201
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\01\\02\\03\\04\")
  (func (result i32)
    i32.const 0 i32.load)
  (export \"f\" (func 0)))";
    t!("data_i32_load", wat, "f");
}

/// Overlapping data segments — the later segment overwrites.
/// Seg1: "ABCD" at offset 0, Seg2: "XY" at offset 1.
/// Expected memory: A(65) X(88) Y(89) D(68).
/// Read i32.load at 0 => LE = 0x44_59_58_41
#[test]
fn test_data_overlap() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"ABCD\")
  (data 0 (offset (i32.const 1)) \"XY\")
  (func (result i32)
    i32.const 0 i32.load)
  (export \"f\" (func 0)))";
    t!("data_overlap", wat, "f");
}
