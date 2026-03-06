/// Tests for f32/f64 comparison operators via WAT programs.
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

macro_rules! assert_i32 {
    ($cr:ident, $wat:expr, $export:expr, $expected:expr) => {{
        let r = run_wat!($cr, $wat, $export, vec![]);
        assert_eq!(r, Ok(vec![$cr::values::Value::I32($expected)]));
    }};
}

macro_rules! cmp3 {
    ($wat:expr, $export:expr, $expected:expr) => {{
        assert_i32!(w1, $wat, $export, $expected);
        assert_i32!(w2, $wat, $export, $expected);
        assert_i32!(w3, $wat, $export, $expected);
    }};
}

#[test]
fn test_f32_eq_ne() {
    let eq_tt = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 1.0 f32.eq))";
    let eq_tf = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.eq))";
    let ne_tf = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.ne))";
    let ne_tt = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 1.0 f32.ne))";
    let eq_nan = "(module (func (export \"f\") (result i32) f32.const nan f32.const nan f32.eq))";
    let ne_nan = "(module (func (export \"f\") (result i32) f32.const nan f32.const nan f32.ne))";
    cmp3!(eq_tt, "f", 1);
    cmp3!(eq_tf, "f", 0);
    cmp3!(ne_tf, "f", 1);
    cmp3!(ne_tt, "f", 0);
    cmp3!(eq_nan, "f", 0);
    cmp3!(ne_nan, "f", 1);
}

#[test]
fn test_f32_lt_gt() {
    let lt1 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.lt))";
    let lt2 = "(module (func (export \"f\") (result i32) f32.const 2.0 f32.const 1.0 f32.lt))";
    let lt3 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 1.0 f32.lt))";
    let gt1 = "(module (func (export \"f\") (result i32) f32.const 2.0 f32.const 1.0 f32.gt))";
    let gt2 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.gt))";
    let lt_nan = "(module (func (export \"f\") (result i32) f32.const nan f32.const 1.0 f32.lt))";
    let gt_nan = "(module (func (export \"f\") (result i32) f32.const nan f32.const 1.0 f32.gt))";
    cmp3!(lt1, "f", 1);
    cmp3!(lt2, "f", 0);
    cmp3!(lt3, "f", 0);
    cmp3!(gt1, "f", 1);
    cmp3!(gt2, "f", 0);
    cmp3!(lt_nan, "f", 0);
    cmp3!(gt_nan, "f", 0);
}

#[test]
fn test_f32_le_ge() {
    let le1 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.le))";
    let le2 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 1.0 f32.le))";
    let le3 = "(module (func (export \"f\") (result i32) f32.const 2.0 f32.const 1.0 f32.le))";
    let ge1 = "(module (func (export \"f\") (result i32) f32.const 2.0 f32.const 1.0 f32.ge))";
    let ge2 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 1.0 f32.ge))";
    let ge3 = "(module (func (export \"f\") (result i32) f32.const 1.0 f32.const 2.0 f32.ge))";
    cmp3!(le1, "f", 1);
    cmp3!(le2, "f", 1);
    cmp3!(le3, "f", 0);
    cmp3!(ge1, "f", 1);
    cmp3!(ge2, "f", 1);
    cmp3!(ge3, "f", 0);
}

#[test]
fn test_f64_eq_ne() {
    let eq_tt = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 1.0 f64.eq))";
    let eq_nan = "(module (func (export \"f\") (result i32) f64.const nan f64.const nan f64.eq))";
    let ne_nan = "(module (func (export \"f\") (result i32) f64.const nan f64.const nan f64.ne))";
    let ne_ff = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 1.0 f64.ne))";
    cmp3!(eq_tt, "f", 1);
    cmp3!(eq_nan, "f", 0);
    cmp3!(ne_nan, "f", 1);
    cmp3!(ne_ff, "f", 0);
}

#[test]
fn test_f64_lt_gt() {
    let lt1 = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 2.0 f64.lt))";
    let lt2 = "(module (func (export \"f\") (result i32) f64.const 2.0 f64.const 1.0 f64.lt))";
    let gt1 = "(module (func (export \"f\") (result i32) f64.const 2.0 f64.const 1.0 f64.gt))";
    let lt_nan = "(module (func (export \"f\") (result i32) f64.const nan f64.const 1.0 f64.lt))";
    let gt_nan = "(module (func (export \"f\") (result i32) f64.const nan f64.const 1.0 f64.gt))";
    cmp3!(lt1, "f", 1);
    cmp3!(lt2, "f", 0);
    cmp3!(gt1, "f", 1);
    cmp3!(lt_nan, "f", 0);
    cmp3!(gt_nan, "f", 0);
}

#[test]
fn test_f64_le_ge() {
    let le1 = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 2.0 f64.le))";
    let le2 = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 1.0 f64.le))";
    let le3 = "(module (func (export \"f\") (result i32) f64.const 2.0 f64.const 1.0 f64.le))";
    let ge1 = "(module (func (export \"f\") (result i32) f64.const 2.0 f64.const 1.0 f64.ge))";
    let ge2 = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 1.0 f64.ge))";
    let ge3 = "(module (func (export \"f\") (result i32) f64.const 1.0 f64.const 2.0 f64.ge))";
    cmp3!(le1, "f", 1);
    cmp3!(le2, "f", 1);
    cmp3!(le3, "f", 0);
    cmp3!(ge1, "f", 1);
    cmp3!(ge2, "f", 1);
    cmp3!(ge3, "f", 0);
}

#[test]
fn test_f32_nan_comparisons() {
    let eq = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.eq))";
    let ne = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.ne))";
    let lt = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.lt))";
    let gt = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.gt))";
    let le = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.le))";
    let ge = "(module (func (export \"f\") (result i32) f32.const nan f32.const 0.0 f32.ge))";
    cmp3!(eq, "f", 0);
    cmp3!(ne, "f", 1);
    cmp3!(lt, "f", 0);
    cmp3!(gt, "f", 0);
    cmp3!(le, "f", 0);
    cmp3!(ge, "f", 0);
}

#[test]
fn test_f64_neg_zero_cmp() {
    let eq = "(module (func (export \"f\") (result i32) f64.const -0.0 f64.const 0.0 f64.eq))";
    let lt = "(module (func (export \"f\") (result i32) f64.const -0.0 f64.const 0.0 f64.lt))";
    let gt = "(module (func (export \"f\") (result i32) f64.const -0.0 f64.const 0.0 f64.gt))";
    cmp3!(eq, "f", 1);
    cmp3!(lt, "f", 0);
    cmp3!(gt, "f", 0);
}
