/// End-to-end tests: parse WAT -> instantiate -> execute -> compare results.
use crate::compare_three;

/// Parse WAT, add to Vm, invoke exported function, return result.
macro_rules! run_wat {
    ($cr:ident, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export($export)
            .expect(&format!("export '{}' not found", $export));
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

#[test]
fn test_wat_exec_i32_const() {
    let wat = "(module (func (result i32) i32.const 42) (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("i32_const", r1, r2, r3);
}

#[test]
fn test_wat_exec_i32_add() {
    let wat = "(module (func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add) (export \"add\" (func 0)))";
    let r1 = run_wat!(w1, wat, "add", vec![w1::values::Value::I32(10), w1::values::Value::I32(32)]);
    let r2 = run_wat!(w2, wat, "add", vec![w2::values::Value::I32(10), w2::values::Value::I32(32)]);
    let r3 = run_wat!(w3, wat, "add", vec![w3::values::Value::I32(10), w3::values::Value::I32(32)]);
    compare_three!("i32_add", r1, r2, r3);
}

#[test]
fn test_wat_exec_i64_mul() {
    let wat = "(module (func (param i64 i64) (result i64) local.get 0 local.get 1 i64.mul) (export \"mul\" (func 0)))";
    let r1 = run_wat!(w1, wat, "mul", vec![w1::values::Value::I64(7), w1::values::Value::I64(6)]);
    let r2 = run_wat!(w2, wat, "mul", vec![w2::values::Value::I64(7), w2::values::Value::I64(6)]);
    let r3 = run_wat!(w3, wat, "mul", vec![w3::values::Value::I64(7), w3::values::Value::I64(6)]);
    compare_three!("i64_mul", r1, r2, r3);
}

#[test]
fn test_wat_exec_local_vars() {
    let wat = "(module (func (result i32) (local i32) i32.const 5 local.set 0 local.get 0 local.get 0 i32.mul) (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("local_vars", r1, r2, r3);
}

#[test]
fn test_wat_exec_if_else() {
    let wat = "\
(module
  (func (param i32) (result i32)
    local.get 0
    i32.const 0
    i32.lt_s
    if (result i32)
      i32.const 0
      local.get 0
      i32.sub
    else
      local.get 0
    end)
  (export \"abs\" (func 0)))";
    let r1 = run_wat!(w1, wat, "abs", vec![w1::values::Value::I32(-5)]);
    let r2 = run_wat!(w2, wat, "abs", vec![w2::values::Value::I32(-5)]);
    let r3 = run_wat!(w3, wat, "abs", vec![w3::values::Value::I32(-5)]);
    compare_three!("abs_neg", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "abs", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "abs", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "abs", vec![w3::values::Value::I32(5)]);
    compare_three!("abs_pos", r1, r2, r3);
}

#[test]
fn test_wat_exec_loop_sum() {
    let wat = "\
(module
  (func (result i32)
    (local i32 i32)
    i32.const 0 local.set 0
    i32.const 1 local.set 1
    block loop
      local.get 0 local.get 1 i32.add local.set 0
      local.get 1 i32.const 1 i32.add local.set 1
      local.get 1 i32.const 11 i32.lt_u br_if 0
    end end
    local.get 0)
  (export \"sum10\" (func 0)))";
    let r1 = run_wat!(w1, wat, "sum10", vec![]);
    let r2 = run_wat!(w2, wat, "sum10", vec![]);
    let r3 = run_wat!(w3, wat, "sum10", vec![]);
    compare_three!("sum10", r1, r2, r3);
}

#[test]
fn test_wat_exec_call() {
    let wat = "\
(module
  (func (param i32) (result i32)
    local.get 0 local.get 0 i32.add)
  (func (param i32) (result i32)
    local.get 0 call 0 call 0)
  (export \"quad\" (func 1)))";
    let r1 = run_wat!(w1, wat, "quad", vec![w1::values::Value::I32(3)]);
    let r2 = run_wat!(w2, wat, "quad", vec![w2::values::Value::I32(3)]);
    let r3 = run_wat!(w3, wat, "quad", vec![w3::values::Value::I32(3)]);
    compare_three!("quad", r1, r2, r3);
}

#[test]
fn test_wat_exec_global() {
    let wat = "\
(module
  (global (mut i32) i32.const 0)
  (func (result i32)
    global.get 0 i32.const 1 i32.add global.set 0 global.get 0)
  (export \"inc\" (func 0)))";
    let r1 = run_wat!(w1, wat, "inc", vec![]);
    let r2 = run_wat!(w2, wat, "inc", vec![]);
    let r3 = run_wat!(w3, wat, "inc", vec![]);
    compare_three!("global_inc", r1, r2, r3);
}

#[test]
fn test_wat_exec_memory() {
    let wat = "\
(module
  (memory 1)
  (func (result i32)
    i32.const 0 i32.const 42 i32.store
    i32.const 0 i32.load)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("store_load", r1, r2, r3);
}

#[test]
fn test_wat_exec_f64() {
    let wat = "\
(module
  (func (param f64) (result f64)
    local.get 0 local.get 0 f64.mul f64.const 3.14159265358979 f64.mul)
  (export \"area\" (func 0)))";
    let r1 = run_wat!(w1, wat, "area", vec![w1::values::Value::F64(2.0)]);
    let r2 = run_wat!(w2, wat, "area", vec![w2::values::Value::F64(2.0)]);
    let r3 = run_wat!(w3, wat, "area", vec![w3::values::Value::F64(2.0)]);
    compare_three!("f64_area", r1, r2, r3);
}
