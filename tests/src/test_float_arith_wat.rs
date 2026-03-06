/// Tests for f32/f64 arithmetic operations via WAT programs.
/// Constants are embedded directly in WAT to avoid cross-crate Value issues.
use crate::compare_three;

macro_rules! run_wat {
    ($cr:ident, $wat:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export("go").expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, vec![])
    }};
}

macro_rules! check {
    ($label:expr, $wat:expr, f32 $expected:expr) => {{
        let r1 = run_wat!(w1, $wat);
        let r2 = run_wat!(w2, $wat);
        let r3 = run_wat!(w3, $wat);
        compare_three!($label, r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F32($expected)], "{}", $label);
    }};
    ($label:expr, $wat:expr, f64 $expected:expr) => {{
        let r1 = run_wat!(w1, $wat);
        let r2 = run_wat!(w2, $wat);
        let r3 = run_wat!(w3, $wat);
        compare_three!($label, r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F64($expected)], "{}", $label);
    }};
}

fn bin32(op: &str, a: &str, b: &str) -> String {
    format!("(module (func (export \"go\") (result f32) f32.const {a} f32.const {b} {op}))")
}
fn un32(op: &str, a: &str) -> String {
    format!("(module (func (export \"go\") (result f32) f32.const {a} {op}))")
}
fn bin64(op: &str, a: &str, b: &str) -> String {
    format!("(module (func (export \"go\") (result f64) f64.const {a} f64.const {b} {op}))")
}
fn un64(op: &str, a: &str) -> String {
    format!("(module (func (export \"go\") (result f64) f64.const {a} {op}))")
}

#[test]
fn test_f32_add_sub() {
    check!("f32_add_1.5_2.5",  &bin32("f32.add","1.5","2.5"),  f32 4.0);
    check!("f32_sub_10_3.5",   &bin32("f32.sub","10.0","3.5"), f32 6.5);
    check!("f32_add_neg1_1",   &bin32("f32.add","-1.0","1.0"), f32 0.0);
}

#[test]
fn test_f32_mul_div() {
    check!("f32_mul_3_4",    &bin32("f32.mul","3.0","4.0"),   f32 12.0);
    check!("f32_div_10_4",   &bin32("f32.div","10.0","4.0"),  f32 2.5);
    check!("f32_mul_n2_3",   &bin32("f32.mul","-2.0","3.0"),  f32 -6.0);
}

#[test]
fn test_f32_min_max() {
    check!("f32_min_1_2",    &bin32("f32.min","1.0","2.0"),   f32 1.0);
    check!("f32_max_1_2",    &bin32("f32.max","1.0","2.0"),   f32 2.0);
    check!("f32_min_n1_1",   &bin32("f32.min","-1.0","1.0"),  f32 -1.0);
}

#[test]
fn test_f32_abs_neg_sqrt_ceil_floor() {
    check!("f32_abs_n3",   &un32("f32.abs","-3.0"),   f32 3.0);
    check!("f32_neg_5",    &un32("f32.neg","5.0"),     f32 -5.0);
    check!("f32_sqrt_4",   &un32("f32.sqrt","4.0"),    f32 2.0);
    check!("f32_ceil_1.5", &un32("f32.ceil","1.5"),    f32 2.0);
    check!("f32_floor_1.5",&un32("f32.floor","1.5"),   f32 1.0);
}

#[test]
fn test_f64_add_sub() {
    check!("f64_add_1.5_2.5",  &bin64("f64.add","1.5","2.5"),    f64 4.0);
    check!("f64_sub_100_0.5",  &bin64("f64.sub","100.0","0.5"),  f64 99.5);
}

#[test]
fn test_f64_mul_div() {
    check!("f64_mul_3_4",  &bin64("f64.mul","3.0","4.0"),  f64 12.0);
    check!("f64_div_7_2",  &bin64("f64.div","7.0","2.0"),  f64 3.5);
}

#[test]
fn test_f64_min_max() {
    check!("f64_min_1_2",   &bin64("f64.min","1.0","2.0"),   f64 1.0);
    check!("f64_max_1_2",   &bin64("f64.max","1.0","2.0"),   f64 2.0);
    check!("f64_min_n1_1",  &bin64("f64.min","-1.0","1.0"),  f64 -1.0);
}

#[test]
fn test_f64_unary_ops() {
    check!("f64_abs_n3.14",    &un64("f64.abs","-3.14"),     f64 3.14);
    check!("f64_neg_2.718",    &un64("f64.neg","2.718"),      f64 -2.718);
    check!("f64_sqrt_9",       &un64("f64.sqrt","9.0"),       f64 3.0);
    check!("f64_ceil_2.3",     &un64("f64.ceil","2.3"),       f64 3.0);
    check!("f64_floor_2.7",    &un64("f64.floor","2.7"),      f64 2.0);
    check!("f64_trunc_2.7",    &un64("f64.trunc","2.7"),      f64 2.0);
    check!("f64_nearest_2.5",  &un64("f64.nearest","2.5"),    f64 2.0);
    check!("f64_nearest_3.5",  &un64("f64.nearest","3.5"),    f64 4.0);
}
