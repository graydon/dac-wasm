/// Tests for reinterpret instructions and float-int bit-level conversions via WAT.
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
fn test_f32_reinterpret_i32() {
    let wat = "(module
  (func (export \"go\") (param i32) (result f32)
    local.get 0 f32.reinterpret_i32)
)";
    for (input, _label) in [(0i32, "zero"), (1065353216, "1.0"), (-1082130432, "-1.0")] {
        let args = vec![w1::values::Value::I32(input)];
        let r1 = run_wat!(w1, wat, "go", args.clone());
        let args = vec![w2::values::Value::I32(input)];
        let r2 = run_wat!(w2, wat, "go", args.clone());
        let args = vec![w3::values::Value::I32(input)];
        let r3 = run_wat!(w3, wat, "go", args.clone());
        compare_three!(&format!("f32_reinterpret_i32({})", input), r1, r2, r3);
    }
}

#[test]
fn test_i32_reinterpret_f32() {
    let wat = "(module
  (func (export \"go\") (param f32) (result i32)
    local.get 0 i32.reinterpret_f32)
)";
    for (input, _label) in [(0.0f32, "0.0"), (1.0, "1.0"), (-1.0, "-1.0")] {
        let args = vec![w1::values::Value::F32(input)];
        let r1 = run_wat!(w1, wat, "go", args.clone());
        let args = vec![w2::values::Value::F32(input)];
        let r2 = run_wat!(w2, wat, "go", args.clone());
        let args = vec![w3::values::Value::F32(input)];
        let r3 = run_wat!(w3, wat, "go", args.clone());
        compare_three!(&format!("i32_reinterpret_f32({})", input), r1, r2, r3);
    }
}

#[test]
fn test_f64_reinterpret_i64() {
    let wat = "(module
  (func (export \"go\") (param i64) (result f64)
    local.get 0 f64.reinterpret_i64)
)";
    for (input, _label) in [(0i64, "zero"), (4607182418800017408, "1.0")] {
        let args = vec![w1::values::Value::I64(input)];
        let r1 = run_wat!(w1, wat, "go", args.clone());
        let args = vec![w2::values::Value::I64(input)];
        let r2 = run_wat!(w2, wat, "go", args.clone());
        let args = vec![w3::values::Value::I64(input)];
        let r3 = run_wat!(w3, wat, "go", args.clone());
        compare_three!(&format!("f64_reinterpret_i64({})", input), r1, r2, r3);
    }
}

#[test]
fn test_i64_reinterpret_f64() {
    let wat = "(module
  (func (export \"go\") (param f64) (result i64)
    local.get 0 i64.reinterpret_f64)
)";
    for (input, _label) in [(0.0f64, "0.0"), (1.0, "1.0")] {
        let args = vec![w1::values::Value::F64(input)];
        let r1 = run_wat!(w1, wat, "go", args.clone());
        let args = vec![w2::values::Value::F64(input)];
        let r2 = run_wat!(w2, wat, "go", args.clone());
        let args = vec![w3::values::Value::F64(input)];
        let r3 = run_wat!(w3, wat, "go", args.clone());
        compare_three!(&format!("i64_reinterpret_f64({})", input), r1, r2, r3);
    }
}

#[test]
fn test_reinterpret_roundtrip_f32() {
    let wat = "(module
  (func (export \"roundtrip\") (param f32) (result f32)
    local.get 0 i32.reinterpret_f32 f32.reinterpret_i32)
)";
    let v: f32 = 3.14;
    let args1 = vec![w1::values::Value::F32(v)];
    let r1 = run_wat!(w1, wat, "roundtrip", args1);
    let args2 = vec![w2::values::Value::F32(v)];
    let r2 = run_wat!(w2, wat, "roundtrip", args2);
    let args3 = vec![w3::values::Value::F32(v)];
    let r3 = run_wat!(w3, wat, "roundtrip", args3);
    compare_three!("roundtrip_f32", r1, r2, r3);
}

#[test]
fn test_reinterpret_roundtrip_f64() {
    let wat = "(module
  (func (export \"roundtrip\") (param f64) (result f64)
    local.get 0 i64.reinterpret_f64 f64.reinterpret_i64)
)";
    let v: f64 = 2.718;
    let args1 = vec![w1::values::Value::F64(v)];
    let r1 = run_wat!(w1, wat, "roundtrip", args1);
    let args2 = vec![w2::values::Value::F64(v)];
    let r2 = run_wat!(w2, wat, "roundtrip", args2);
    let args3 = vec![w3::values::Value::F64(v)];
    let r3 = run_wat!(w3, wat, "roundtrip", args3);
    compare_three!("roundtrip_f64", r1, r2, r3);
}

#[test]
fn test_reinterpret_neg_zero_f32() {
    // f32.reinterpret_i32(0x80000000) should be -0.0
    let wat_to_f32 = "(module
  (func (export \"go\") (param i32) (result f32)
    local.get 0 f32.reinterpret_i32)
)";
    let args = vec![w1::values::Value::I32(-2147483648i32)]; // 0x80000000
    let r1 = run_wat!(w1, wat_to_f32, "go", args.clone());
    let args = vec![w2::values::Value::I32(-2147483648i32)];
    let r2 = run_wat!(w2, wat_to_f32, "go", args.clone());
    let args = vec![w3::values::Value::I32(-2147483648i32)];
    let r3 = run_wat!(w3, wat_to_f32, "go", args.clone());
    compare_three!("neg_zero_reinterpret", r1, r2, r3);

    // i32.reinterpret_f32(-0.0) should be 0x80000000 = -2147483648
    let wat_to_i32 = "(module
  (func (export \"go\") (result i32)
    f32.const -0.0 i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat_to_i32, "go", vec![]);
    let r2 = run_wat!(w2, wat_to_i32, "go", vec![]);
    let r3 = run_wat!(w3, wat_to_i32, "go", vec![]);
    compare_three!("neg_zero_to_i32", r1, r2, r3);
}

#[test]
fn test_reinterpret_nan_bits() {
    // f32.reinterpret_i32(0x7FC00000) is canonical NaN; roundtrip should preserve bits
    // 0x7FC00000 = 2143289344
    let wat = "(module
  (func (export \"go\") (param i32) (result i32)
    local.get 0 f32.reinterpret_i32 i32.reinterpret_f32)
)";
    let nan_bits: i32 = 0x7FC00000u32 as i32; // 2143289344
    let args1 = vec![w1::values::Value::I32(nan_bits)];
    let r1 = run_wat!(w1, wat, "go", args1);
    let args2 = vec![w2::values::Value::I32(nan_bits)];
    let r2 = run_wat!(w2, wat, "go", args2);
    let args3 = vec![w3::values::Value::I32(nan_bits)];
    let r3 = run_wat!(w3, wat, "go", args3);
    compare_three!("nan_bits_roundtrip", r1, r2, r3);
}
