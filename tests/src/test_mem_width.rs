/// Differential tests for partial-width memory load/store operations.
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

const I32_LOAD8_U_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 0 i32.const 255 i32.store8 i32.const 0 i32.load8_u))";

const I32_LOAD8_S_WAT: &str = "(module (memory 1) (func (export \"neg\") (result i32) i32.const 0 i32.const 255 i32.store8 i32.const 0 i32.load8_s) (func (export \"pos\") (result i32) i32.const 0 i32.const 127 i32.store8 i32.const 0 i32.load8_s))";

const I32_LOAD16_U_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 0 i32.const 65535 i32.store16 i32.const 0 i32.load16_u))";

const I32_LOAD16_S_WAT: &str = "(module (memory 1) (func (export \"neg\") (result i32) i32.const 0 i32.const 65535 i32.store16 i32.const 0 i32.load16_s) (func (export \"pos\") (result i32) i32.const 0 i32.const 32767 i32.store16 i32.const 0 i32.load16_s))";

const I32_STORE8_TRUNC_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 0 i32.const 305419896 i32.store8 i32.const 0 i32.load8_u))";

const I32_STORE16_TRUNC_WAT: &str = "(module (memory 1) (func (export \"f\") (result i32) i32.const 0 i32.const 305419896 i32.store16 i32.const 0 i32.load16_u))";

const I64_LOAD8_WAT: &str = "(module (memory 1) (func (export \"load_u\") (result i64) i32.const 0 i64.const 200 i64.store8 i32.const 0 i64.load8_u) (func (export \"load_s\") (result i64) i32.const 0 i64.const 200 i64.store8 i32.const 0 i64.load8_s))";

const I64_LOAD16_32_WAT: &str = "(module (memory 1) (func (export \"l16u\") (result i64) i32.const 0 i64.const 50000 i64.store16 i32.const 0 i64.load16_u) (func (export \"l32u\") (result i64) i32.const 0 i64.const 3000000000 i64.store32 i32.const 0 i64.load32_u) (func (export \"l32s\") (result i64) i32.const 0 i64.const 3000000000 i64.store32 i32.const 0 i64.load32_s))";

#[test]
fn test_i32_load8_u() {
    let r1 = run_wat!(w1, I32_LOAD8_U_WAT, "f", vec![]);
    let r2 = run_wat!(w2, I32_LOAD8_U_WAT, "f", vec![]);
    let r3 = run_wat!(w3, I32_LOAD8_U_WAT, "f", vec![]);
    compare_three!("i32_load8_u", r1, r2, r3);
}

#[test]
fn test_i32_load8_s() {
    // 255 sign-extended from 8-bit → -1
    let r1 = run_wat!(w1, I32_LOAD8_S_WAT, "neg", vec![]);
    let r2 = run_wat!(w2, I32_LOAD8_S_WAT, "neg", vec![]);
    let r3 = run_wat!(w3, I32_LOAD8_S_WAT, "neg", vec![]);
    compare_three!("i32_load8_s_neg", r1, r2, r3);
    // 127 sign-extended from 8-bit → 127
    let r1 = run_wat!(w1, I32_LOAD8_S_WAT, "pos", vec![]);
    let r2 = run_wat!(w2, I32_LOAD8_S_WAT, "pos", vec![]);
    let r3 = run_wat!(w3, I32_LOAD8_S_WAT, "pos", vec![]);
    compare_three!("i32_load8_s_pos", r1, r2, r3);
}

#[test]
fn test_i32_load16_u() {
    let r1 = run_wat!(w1, I32_LOAD16_U_WAT, "f", vec![]);
    let r2 = run_wat!(w2, I32_LOAD16_U_WAT, "f", vec![]);
    let r3 = run_wat!(w3, I32_LOAD16_U_WAT, "f", vec![]);
    compare_three!("i32_load16_u", r1, r2, r3);
}

#[test]
fn test_i32_load16_s() {
    // 65535 sign-extended from 16-bit → -1
    let r1 = run_wat!(w1, I32_LOAD16_S_WAT, "neg", vec![]);
    let r2 = run_wat!(w2, I32_LOAD16_S_WAT, "neg", vec![]);
    let r3 = run_wat!(w3, I32_LOAD16_S_WAT, "neg", vec![]);
    compare_three!("i32_load16_s_neg", r1, r2, r3);
    // 32767 sign-extended from 16-bit → 32767
    let r1 = run_wat!(w1, I32_LOAD16_S_WAT, "pos", vec![]);
    let r2 = run_wat!(w2, I32_LOAD16_S_WAT, "pos", vec![]);
    let r3 = run_wat!(w3, I32_LOAD16_S_WAT, "pos", vec![]);
    compare_three!("i32_load16_s_pos", r1, r2, r3);
}

#[test]
fn test_i32_store8_truncate() {
    // 0x12345678 store8 → low byte 0x78 = 120
    let r1 = run_wat!(w1, I32_STORE8_TRUNC_WAT, "f", vec![]);
    let r2 = run_wat!(w2, I32_STORE8_TRUNC_WAT, "f", vec![]);
    let r3 = run_wat!(w3, I32_STORE8_TRUNC_WAT, "f", vec![]);
    compare_three!("i32_store8_trunc", r1, r2, r3);
}

#[test]
fn test_i32_store16_truncate() {
    // 0x12345678 store16 → low 16 bits 0x5678 = 22136
    let r1 = run_wat!(w1, I32_STORE16_TRUNC_WAT, "f", vec![]);
    let r2 = run_wat!(w2, I32_STORE16_TRUNC_WAT, "f", vec![]);
    let r3 = run_wat!(w3, I32_STORE16_TRUNC_WAT, "f", vec![]);
    compare_three!("i32_store16_trunc", r1, r2, r3);
}

#[test]
fn test_i64_load8_s_u() {
    // 200 zero-extended → 200
    let r1 = run_wat!(w1, I64_LOAD8_WAT, "load_u", vec![]);
    let r2 = run_wat!(w2, I64_LOAD8_WAT, "load_u", vec![]);
    let r3 = run_wat!(w3, I64_LOAD8_WAT, "load_u", vec![]);
    compare_three!("i64_load8_u", r1, r2, r3);
    // 200 (0xC8) sign-extended from 8-bit → -56
    let r1 = run_wat!(w1, I64_LOAD8_WAT, "load_s", vec![]);
    let r2 = run_wat!(w2, I64_LOAD8_WAT, "load_s", vec![]);
    let r3 = run_wat!(w3, I64_LOAD8_WAT, "load_s", vec![]);
    compare_three!("i64_load8_s", r1, r2, r3);
}

#[test]
fn test_i64_load16_32() {
    // i64.store16 50000 → i64.load16_u = 50000
    let r1 = run_wat!(w1, I64_LOAD16_32_WAT, "l16u", vec![]);
    let r2 = run_wat!(w2, I64_LOAD16_32_WAT, "l16u", vec![]);
    let r3 = run_wat!(w3, I64_LOAD16_32_WAT, "l16u", vec![]);
    compare_three!("i64_load16_u", r1, r2, r3);
    // i64.store32 3000000000 → i64.load32_u = 3000000000
    let r1 = run_wat!(w1, I64_LOAD16_32_WAT, "l32u", vec![]);
    let r2 = run_wat!(w2, I64_LOAD16_32_WAT, "l32u", vec![]);
    let r3 = run_wat!(w3, I64_LOAD16_32_WAT, "l32u", vec![]);
    compare_three!("i64_load32_u", r1, r2, r3);
    // i64.store32 3000000000 → i64.load32_s = -1294967296
    let r1 = run_wat!(w1, I64_LOAD16_32_WAT, "l32s", vec![]);
    let r2 = run_wat!(w2, I64_LOAD16_32_WAT, "l32s", vec![]);
    let r3 = run_wat!(w3, I64_LOAD16_32_WAT, "l32s", vec![]);
    compare_three!("i64_load32_s", r1, r2, r3);
}
