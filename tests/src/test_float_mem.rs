/// Tests for f32/f64 memory load/store and related operations via WAT.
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
fn test_f32_store_load() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 0 f32.const 3.14 f32.store
    i32.const 0 f32.load i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_store_load", r1, r2, r3);
}

#[test]
fn test_f64_store_load() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i64)
    i32.const 0 f64.const 2.718281828 f64.store
    i32.const 0 f64.load i64.reinterpret_f64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_store_load", r1, r2, r3);
}

#[test]
fn test_f32_nan_store_load() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 0 f32.const nan f32.store
    i32.const 0 f32.load i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_nan_store_load", r1, r2, r3);
}

#[test]
fn test_f64_neg_zero_store_load() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i64)
    i32.const 0 f64.const -0.0 f64.store
    i32.const 0 f64.load i64.reinterpret_f64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_neg_zero_store_load", r1, r2, r3);
}

#[test]
fn test_f32_store_at_offset() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 8 f32.const 1.5 f32.store
    i32.const 8 f32.load i32.reinterpret_f32)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_store_at_offset", r1, r2, r3);
}

#[test]
fn test_mixed_int_float_mem() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 0 i32.const 42 i32.store
    i32.const 4 f32.const 1.5 f32.store
    i32.const 0 i32.load
    i32.const 4 f32.load i32.reinterpret_f32
    i32.add)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("mixed_int_float_mem", r1, r2, r3);
}

#[test]
fn test_f64_store_load_inf() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i64)
    i32.const 0 f64.const inf f64.store
    i32.const 0 f64.load i64.reinterpret_f64)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f64_store_load_inf", r1, r2, r3);
}

#[test]
fn test_f32_array_in_memory() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result f32)
    i32.const 0 f32.const 1.0 f32.store
    i32.const 4 f32.const 2.0 f32.store
    i32.const 8 f32.const 3.0 f32.store
    i32.const 12 f32.const 4.0 f32.store
    i32.const 0 f32.load
    i32.const 4 f32.load f32.add
    i32.const 8 f32.load f32.add
    i32.const 12 f32.load f32.add)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("f32_array_in_memory", r1, r2, r3);
}
