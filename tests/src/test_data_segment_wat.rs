/// Differential tests for data segments with various patterns, endianness, and overlaps via WAT.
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

macro_rules! run_i32_arg {
    ($cr:ident, $wat:expr, $export:expr, $a:expr) => {
        run_wat!($cr, $wat, $export, vec![$cr::values::Value::I32($a)])
    };
}

macro_rules! run_no_args {
    ($cr:ident, $wat:expr, $export:expr) => {
        run_wat!($cr, $wat, $export, vec![])
    };
}

const BASIC_BYTES: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"\\01\\02\\03\\04\")\n  (func (export \"get_byte\") (param i32) (result i32) local.get 0 i32.load8_u))";

const I32_LE: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"\\01\\02\\03\\04\")\n  (func (export \"get\") (result i32) i32.const 0 i32.load))";

const AT_OFFSET: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 100)) \"\\ff\\00\\ff\\00\")\n  (func (export \"get\") (result i32) i32.const 100 i32.load))";

const TWO_SEGS: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"\\0a\\00\\00\\00\")\n  (data 0 (offset (i32.const 8)) \"\\14\\00\\00\\00\")\n  (func (export \"first\") (result i32) i32.const 0 i32.load)\n  (func (export \"second\") (result i32) i32.const 8 i32.load))";

const OVERLAP: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"\\01\\02\\03\\04\\05\\06\\07\\08\")\n  (data 0 (offset (i32.const 2)) \"\\aa\\bb\")\n  (func (export \"get_byte\") (param i32) (result i32) local.get 0 i32.load8_u))";

const STRING: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"Hello\")\n  (func (export \"char_at\") (param i32) (result i32) local.get 0 i32.load8_u))";

const EMPTY: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 0)) \"\")\n  (func (export \"read\") (result i32) i32.const 0 i32.load8_u))";

const NEAR_END: &str = "(module\n  (memory 1)\n  (data 0 (offset (i32.const 65532)) \"\\de\\ad\\be\\ef\")\n  (func (export \"get\") (result i32) i32.const 65532 i32.load))";

#[test]
fn test_data_basic_bytes() {
    for i in 0..4i32 {
        let r1 = run_i32_arg!(w1, BASIC_BYTES, "get_byte", i);
        let r2 = run_i32_arg!(w2, BASIC_BYTES, "get_byte", i);
        let r3 = run_i32_arg!(w3, BASIC_BYTES, "get_byte", i);
        compare_three!(&format!("basic_byte_{}", i), r1, r2, r3);
    }
}

#[test]
fn test_data_i32_little_endian() {
    let r1 = run_no_args!(w1, I32_LE, "get");
    let r2 = run_no_args!(w2, I32_LE, "get");
    let r3 = run_no_args!(w3, I32_LE, "get");
    compare_three!("i32_le", r1, r2, r3);
}

#[test]
fn test_data_at_offset() {
    let r1 = run_no_args!(w1, AT_OFFSET, "get");
    let r2 = run_no_args!(w2, AT_OFFSET, "get");
    let r3 = run_no_args!(w3, AT_OFFSET, "get");
    compare_three!("at_offset", r1, r2, r3);
}

#[test]
fn test_two_data_segments() {
    let r1 = run_no_args!(w1, TWO_SEGS, "first");
    let r2 = run_no_args!(w2, TWO_SEGS, "first");
    let r3 = run_no_args!(w3, TWO_SEGS, "first");
    compare_three!("two_seg_first", r1, r2, r3);
    let r1 = run_no_args!(w1, TWO_SEGS, "second");
    let r2 = run_no_args!(w2, TWO_SEGS, "second");
    let r3 = run_no_args!(w3, TWO_SEGS, "second");
    compare_three!("two_seg_second", r1, r2, r3);
}

#[test]
fn test_data_overlapping() {
    let expected: [(i32, i32); 5] = [(0, 0x01), (1, 0x02), (2, 0xAA), (3, 0xBB), (4, 0x05)];
    for (idx, _exp) in &expected {
        let r1 = run_i32_arg!(w1, OVERLAP, "get_byte", *idx);
        let r2 = run_i32_arg!(w2, OVERLAP, "get_byte", *idx);
        let r3 = run_i32_arg!(w3, OVERLAP, "get_byte", *idx);
        compare_three!(&format!("overlap_byte_{}", idx), r1, r2, r3);
    }
}

#[test]
fn test_data_string() {
    let checks: [(i32, i32); 3] = [(0, 72), (1, 101), (4, 111)];
    for (idx, _exp) in &checks {
        let r1 = run_i32_arg!(w1, STRING, "char_at", *idx);
        let r2 = run_i32_arg!(w2, STRING, "char_at", *idx);
        let r3 = run_i32_arg!(w3, STRING, "char_at", *idx);
        compare_three!(&format!("string_char_{}", idx), r1, r2, r3);
    }
}

#[test]
fn test_data_empty() {
    let r1 = run_no_args!(w1, EMPTY, "read");
    let r2 = run_no_args!(w2, EMPTY, "read");
    let r3 = run_no_args!(w3, EMPTY, "read");
    compare_three!("empty_data", r1, r2, r3);
}

#[test]
fn test_data_near_page_end() {
    let r1 = run_no_args!(w1, NEAR_END, "get");
    let r2 = run_no_args!(w2, NEAR_END, "get");
    let r3 = run_no_args!(w3, NEAR_END, "get");
    compare_three!("near_page_end", r1, r2, r3);
}
