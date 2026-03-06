/// Tests for float NaN propagation, infinity, negative zero, and special value handling.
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
fn test_nan_add() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const nan f32.const 1.0 f32.add i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("nan_add", r1, r2, r3);
}

#[test]
fn test_nan_mul() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const nan f32.const 0.0 f32.mul i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("nan_mul", r1, r2, r3);
}

#[test]
fn test_inf_add() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const inf f32.const inf f32.add i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("inf_add", r1, r2, r3);
}

#[test]
fn test_inf_minus_inf() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const inf f32.const -inf f32.add i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("inf_minus_inf", r1, r2, r3);
}

#[test]
fn test_neg_zero_f32() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const -0.0 i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("neg_zero_f32", r1, r2, r3);
}

#[test]
fn test_f64_nan_propagation() {
    let wat = "(module
  (func (export \"go\") (result i64)
    f64.const nan f64.const 42.0 f64.add i64.reinterpret_f64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_nan_propagation", r1, r2, r3);
}

#[test]
fn test_f32_copysign_neg_zero() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const 1.0 f32.const -0.0 f32.copysign i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_copysign_neg_zero", r1, r2, r3);
}

#[test]
fn test_f32_min_nan() {
    let wat = "(module
  (func (export \"go\") (result i32)
    f32.const nan f32.const 1.0 f32.min i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_min_nan", r1, r2, r3);
}
