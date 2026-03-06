/// Tests for conversion instruction edge cases via WAT.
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
fn test_i32_wrap_i64() {
    let wat = "(module
  (func (export \"go\") (result i32)
    i64.const 4294967297
    i32.wrap_i64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i32_wrap_i64", r1, r2, r3);
}

#[test]
fn test_i64_extend_i32_s() {
    let wat = "(module
  (func (export \"go\") (result i64)
    i32.const -1
    i64.extend_i32_s)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i64_extend_i32_s", r1, r2, r3);
}

#[test]
fn test_i64_extend_i32_u() {
    let wat = "(module
  (func (export \"go\") (result i64)
    i32.const -1
    i64.extend_i32_u)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i64_extend_i32_u", r1, r2, r3);
}

#[test]
fn test_f32_convert_i32_s() {
    let wat = "(module
  (func (export \"min\") (result f32) i32.const -2147483648 f32.convert_i32_s)
  (func (export \"max\") (result f32) i32.const 2147483647 f32.convert_i32_s)
)";
    let r1_min = run_wat!(w1, wat, "min", vec![]);
    let r2_min = run_wat!(w2, wat, "min", vec![]);
    let r3_min = run_wat!(w3, wat, "min", vec![]);
    compare_three!("f32_convert_i32_s min", r1_min, r2_min, r3_min);

    let r1_max = run_wat!(w1, wat, "max", vec![]);
    let r2_max = run_wat!(w2, wat, "max", vec![]);
    let r3_max = run_wat!(w3, wat, "max", vec![]);
    compare_three!("f32_convert_i32_s max", r1_max, r2_max, r3_max);
}

#[test]
fn test_f64_convert_i64_s() {
    let wat = "(module
  (func (export \"go\") (result f64)
    i64.const -9223372036854775807
    f64.convert_i64_s)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_convert_i64_s", r1, r2, r3);
}

#[test]
fn test_i32_reinterpret_f32_roundtrip() {
    let wat = "(module
  (func (export \"go\") (result f32)
    f32.const 3.14
    i32.reinterpret_f32
    f32.reinterpret_i32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i32_reinterpret_f32_roundtrip", r1, r2, r3);
}

#[test]
fn test_f64_promote_f32() {
    let wat = "(module
  (func (export \"go\") (result i64)
    f32.const 1.5
    f64.promote_f32
    i64.reinterpret_f64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_promote_f32", r1, r2, r3);
}

#[test]
fn test_f32_demote_f64() {
    let wat = "(module
  (func (export \"exact\") (result i32)
    f64.const 1.5
    f32.demote_f64
    i32.reinterpret_f32)
  (func (export \"lossy\") (result i32)
    f64.const 1.0000000000000002
    f32.demote_f64
    i32.reinterpret_f32)
)";
    let r1_exact = run_wat!(w1, wat, "exact", vec![]);
    let r2_exact = run_wat!(w2, wat, "exact", vec![]);
    let r3_exact = run_wat!(w3, wat, "exact", vec![]);
    compare_three!("f32_demote_f64 exact", r1_exact, r2_exact, r3_exact);

    let r1_lossy = run_wat!(w1, wat, "lossy", vec![]);
    let r2_lossy = run_wat!(w2, wat, "lossy", vec![]);
    let r3_lossy = run_wat!(w3, wat, "lossy", vec![]);
    compare_three!("f32_demote_f64 lossy", r1_lossy, r2_lossy, r3_lossy);
}
