/// Tests for miscellaneous WebAssembly instructions via WAT programs.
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
fn test_f32_copysign() {
    let w = "(module (func (export \"f\") (param f32 f32) (result f32) local.get 0 local.get 1 f32.copysign))";
    for (a, b, exp) in [
        (1.0f32, -1.0f32, -1.0f32),
        (-1.0, 1.0, 1.0),
        (5.0, 5.0, 5.0),
    ] {
        let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F32(a), w1::values::Value::F32(b)]);
        let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F32(a), w2::values::Value::F32(b)]);
        let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F32(a), w3::values::Value::F32(b)]);
        compare_three!(&format!("f32.copysign({},{})", a, b), r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F32(exp)]);
    }
}

#[test]
fn test_f64_copysign() {
    let w = "(module (func (export \"f\") (param f64 f64) (result f64) local.get 0 local.get 1 f64.copysign))";
    for (a, b, exp) in [
        (3.14f64, -1.0f64, -3.14f64),
        (-3.14, 1.0, 3.14),
    ] {
        let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F64(a), w1::values::Value::F64(b)]);
        let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F64(a), w2::values::Value::F64(b)]);
        let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F64(a), w3::values::Value::F64(b)]);
        compare_three!(&format!("f64.copysign({},{})", a, b), r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F64(exp)]);
    }
}

#[test]
fn test_select_i32() {
    let w = "(module (func (export \"sel\") (param i32 i32 i32) (result i32) local.get 0 local.get 1 local.get 2 select))";
    for (a, b, c, exp) in [
        (10i32, 20i32, 1i32, 10i32),
        (10, 20, 0, 20),
        (10, 20, 42, 10),
    ] {
        let r1 = run_wat!(w1, w, "sel", vec![w1::values::Value::I32(a), w1::values::Value::I32(b), w1::values::Value::I32(c)]);
        let r2 = run_wat!(w2, w, "sel", vec![w2::values::Value::I32(a), w2::values::Value::I32(b), w2::values::Value::I32(c)]);
        let r3 = run_wat!(w3, w, "sel", vec![w3::values::Value::I32(a), w3::values::Value::I32(b), w3::values::Value::I32(c)]);
        compare_three!(&format!("select({},{},{})", a, b, c), r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(exp)]);
    }
}

#[test]
fn test_select_f64() {
    let w = "(module (func (export \"sel\") (param f64 f64 i32) (result f64) local.get 0 local.get 1 local.get 2 select))";
    for (a, b, c, exp) in [
        (1.5f64, 2.5f64, 1i32, 1.5f64),
        (1.5, 2.5, 0, 2.5),
    ] {
        let r1 = run_wat!(w1, w, "sel", vec![w1::values::Value::F64(a), w1::values::Value::F64(b), w1::values::Value::I32(c)]);
        let r2 = run_wat!(w2, w, "sel", vec![w2::values::Value::F64(a), w2::values::Value::F64(b), w2::values::Value::I32(c)]);
        let r3 = run_wat!(w3, w, "sel", vec![w3::values::Value::F64(a), w3::values::Value::F64(b), w3::values::Value::I32(c)]);
        compare_three!(&format!("select_f64({},{},{})", a, b, c), r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F64(exp)]);
    }
}

#[test]
fn test_i32_wrap_i64() {
    let w = "(module (func (export \"f\") (param i64) (result i32) local.get 0 i32.wrap_i64))";
    for (input, exp) in [
        (4294967297i64, 1i32),   // 0x100000001 → low 32 bits = 1
        (0i64, 0i32),
        (-1i64, -1i32),          // all 1s → all 1s in i32
    ] {
        let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::I64(input)]);
        let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::I64(input)]);
        let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::I64(input)]);
        compare_three!(&format!("i32.wrap_i64({})", input), r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::I32(exp)]);
    }
}

#[test]
fn test_i64_extend_i32() {
    let ws = "(module (func (export \"f\") (param i32) (result i64) local.get 0 i64.extend_i32_s))";
    let wu = "(module (func (export \"f\") (param i32) (result i64) local.get 0 i64.extend_i32_u))";
    // i64.extend_i32_s(-1) = -1 (sign extends)
    let r1 = run_wat!(w1, ws, "f", vec![w1::values::Value::I32(-1)]);
    let r2 = run_wat!(w2, ws, "f", vec![w2::values::Value::I32(-1)]);
    let r3 = run_wat!(w3, ws, "f", vec![w3::values::Value::I32(-1)]);
    compare_three!("i64.extend_i32_s(-1)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I64(-1)]);
    // i64.extend_i32_u(-1) = 4294967295 (zero extends)
    let r1 = run_wat!(w1, wu, "f", vec![w1::values::Value::I32(-1)]);
    let r2 = run_wat!(w2, wu, "f", vec![w2::values::Value::I32(-1)]);
    let r3 = run_wat!(w3, wu, "f", vec![w3::values::Value::I32(-1)]);
    compare_three!("i64.extend_i32_u(-1)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::I64(4294967295)]);
}

#[test]
fn test_f32_demote_f64() {
    let w = "(module (func (export \"f\") (param f64) (result f32) local.get 0 f32.demote_f64))";
    // 3.141592653589793 → f32 ≈ 3.1415927
    let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F64(std::f64::consts::PI)]);
    let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F64(std::f64::consts::PI)]);
    let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F64(std::f64::consts::PI)]);
    compare_three!("f32.demote_f64(PI)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::F32(std::f64::consts::PI as f32)]);
    // 0.0 → 0.0
    let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F64(0.0)]);
    let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F64(0.0)]);
    let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F64(0.0)]);
    compare_three!("f32.demote_f64(0)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::F32(0.0)]);
    // 1e308 → inf
    let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F64(1.0e308)]);
    let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F64(1.0e308)]);
    let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F64(1.0e308)]);
    compare_three!("f32.demote_f64(1e308)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::F32(f32::INFINITY)]);
}

#[test]
fn test_f64_promote_f32() {
    let w = "(module (func (export \"f\") (param f32) (result f64) local.get 0 f64.promote_f32))";
    let pi32: f32 = 3.14;
    let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F32(pi32)]);
    let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F32(pi32)]);
    let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F32(pi32)]);
    compare_three!("f64.promote_f32(3.14)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::F64(pi32 as f64)]);
    // 0.0 → 0.0
    let r1 = run_wat!(w1, w, "f", vec![w1::values::Value::F32(0.0)]);
    let r2 = run_wat!(w2, w, "f", vec![w2::values::Value::F32(0.0)]);
    let r3 = run_wat!(w3, w, "f", vec![w3::values::Value::F32(0.0)]);
    compare_three!("f64.promote_f32(0)", r1, r2, r3);
    assert_eq!(r1.unwrap(), vec![w1::values::Value::F64(0.0)]);
}
