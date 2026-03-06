/// Tests for NaN propagation through f32/f64 arithmetic chains.
/// Verifies all 3 impls agree on NaN bit patterns via reinterpret.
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
fn test_f32_nan_add() {
    let wat = "(module (func (export \"f\") (result i32)
    i32.const 0x7FC00000 f32.reinterpret_i32  ;; canonical NaN
    f32.const 1.0 f32.add
    i32.reinterpret_f32))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f32_nan_add", r1, r2, r3);
}

#[test]
fn test_f64_nan_add() {
    let wat = "(module (func (export \"f\") (result i64)
    i64.const 0x7FF8000000000000 f64.reinterpret_i64  ;; canonical NaN
    f64.const 1.0 f64.add
    i64.reinterpret_f64))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f64_nan_add", r1, r2, r3);
}

#[test]
fn test_f32_nan_mul() {
    let wat = "(module (func (export \"f\") (result i32)
    i32.const 0x7FC00000 f32.reinterpret_i32  ;; NaN
    f32.const 2.0 f32.mul
    f32.const 3.0 f32.mul
    i32.reinterpret_f32))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f32_nan_mul_chain", r1, r2, r3);
}

#[test]
fn test_f64_nan_chain() {
    let wat = "(module (func (export \"f\") (result i64)
    i64.const 0x7FF8000000000000 f64.reinterpret_i64  ;; NaN
    f64.const 1.0 f64.add
    f64.const 2.0 f64.sub
    f64.const 3.0 f64.mul
    f64.const 4.0 f64.div
    i64.reinterpret_f64))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f64_nan_chain", r1, r2, r3);
}

#[test]
fn test_f32_nan_sqrt() {
    let wat = "(module (func (export \"f\") (result i32)
    i32.const 0x7FC00000 f32.reinterpret_i32
    f32.sqrt
    i32.reinterpret_f32))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f32_nan_sqrt", r1, r2, r3);
}

#[test]
fn test_f32_nan_min_max() {
    let wat_min = "(module (func (export \"f\") (result i32)
    i32.const 0x7FC00000 f32.reinterpret_i32
    f32.const 1.0 f32.min
    i32.reinterpret_f32))";
    let wat_max = "(module (func (export \"f\") (result i32)
    i32.const 0x7FC00000 f32.reinterpret_i32
    f32.const 1.0 f32.max
    i32.reinterpret_f32))";
    // min(NaN, 1.0)
    let r1 = run_wat!(w1, wat_min, "f", vec![]);
    let r2 = run_wat!(w2, wat_min, "f", vec![]);
    let r3 = run_wat!(w3, wat_min, "f", vec![]);
    compare_three!("f32_nan_min", r1, r2, r3);
    // max(NaN, 1.0)
    let r1 = run_wat!(w1, wat_max, "f", vec![]);
    let r2 = run_wat!(w2, wat_max, "f", vec![]);
    let r3 = run_wat!(w3, wat_max, "f", vec![]);
    compare_three!("f32_nan_max", r1, r2, r3);
}

#[test]
fn test_f64_nan_neg_abs() {
    let wat_neg = "(module (func (export \"f\") (result i64)
    i64.const 0x7FF8000000000000 f64.reinterpret_i64
    f64.neg
    i64.reinterpret_f64))";
    let wat_abs = "(module (func (export \"f\") (result i64)
    i64.const 0x7FF8000000000000 f64.reinterpret_i64
    f64.abs
    i64.reinterpret_f64))";
    // neg(NaN)
    let r1 = run_wat!(w1, wat_neg, "f", vec![]);
    let r2 = run_wat!(w2, wat_neg, "f", vec![]);
    let r3 = run_wat!(w3, wat_neg, "f", vec![]);
    compare_three!("f64_nan_neg", r1, r2, r3);
    // abs(NaN)
    let r1 = run_wat!(w1, wat_abs, "f", vec![]);
    let r2 = run_wat!(w2, wat_abs, "f", vec![]);
    let r3 = run_wat!(w3, wat_abs, "f", vec![]);
    compare_three!("f64_nan_abs", r1, r2, r3);
}

#[test]
fn test_f32_nan_from_div_zero() {
    let wat = "(module (func (export \"f\") (result i32)
    f32.const 0.0 f32.const 0.0 f32.div  ;; 0/0 = NaN
    f32.const 5.0 f32.add
    f32.const 3.0 f32.sub
    f32.const 2.0 f32.mul
    i32.reinterpret_f32))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("f32_nan_from_div_zero_chain", r1, r2, r3);
}
