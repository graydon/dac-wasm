/// Tests for WAT folded s-expression parsing and execution.
use crate::compare_three;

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
fn test_folded_simple_add() {
    let wat = r#"(module
  (func (result i32) (i32.add (i32.const 10) (i32.const 32)))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_add", r1, r2, r3);
}

#[test]
fn test_folded_nested_arithmetic() {
    // (10 + 20) * (3 + 4) = 30 * 7 = 210
    let wat = r#"(module
  (func (result i32)
    (i32.mul
      (i32.add (i32.const 10) (i32.const 20))
      (i32.add (i32.const 3) (i32.const 4))))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_nested", r1, r2, r3);
}

#[test]
fn test_folded_local_get() {
    let wat = r#"(module
  (func (param i32 i32) (result i32)
    (i32.sub (local.get 0) (local.get 1)))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(100), w1::values::Value::I32(58)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(100), w2::values::Value::I32(58)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(100), w3::values::Value::I32(58)]);
    compare_three!("folded_local_get", r1, r2, r3);
}

#[test]
fn test_folded_call() {
    let wat = r#"(module
  (func (param i32) (result i32) (i32.mul (local.get 0) (local.get 0)))
  (func (result i32) (call 0 (i32.const 7)))
  (export "f" (func 1))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_call", r1, r2, r3);
}

#[test]
fn test_folded_block() {
    let wat = r#"(module
  (func (result i32)
    (block (result i32)
      i32.const 99
      br 0))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_block", r1, r2, r3);
}

#[test]
fn test_folded_loop() {
    // Sum 1..5 using a loop
    let wat = r#"(module
  (func (result i32)
    (local i32 i32)
    i32.const 0 local.set 0
    i32.const 1 local.set 1
    (block (loop
      local.get 1
      i32.const 6
      i32.ge_u
      br_if 1
      local.get 0
      local.get 1
      i32.add
      local.set 0
      local.get 1
      i32.const 1
      i32.add
      local.set 1
      br 0
    ))
    local.get 0)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_loop", r1, r2, r3);
}

#[test]
fn test_folded_if_then_else() {
    let wat = r#"(module
  (func (param i32) (result i32)
    (if (result i32) (local.get 0)
      (then (i32.const 10))
      (else (i32.const 20))))
  (export "f" (func 0))
)"#;
    let r1a = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1)]);
    let r2a = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1)]);
    let r3a = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1)]);
    compare_three!("folded_if_true", r1a, r2a, r3a);

    let r1b = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0)]);
    let r2b = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0)]);
    let r3b = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0)]);
    compare_three!("folded_if_false", r1b, r2b, r3b);
}

#[test]
fn test_folded_if_no_else() {
    let wat = r#"(module
  (func (param i32)
    (if (local.get 0)
      (then
        i32.const 0
        drop)))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1)]);
    compare_three!("folded_if_no_else", r1, r2, r3);
}

#[test]
fn test_folded_mixed_flat_and_folded() {
    // Mix flat and folded instructions in the same function
    let wat = r#"(module
  (func (result i32)
    i32.const 5
    (i32.add (i32.const 3) (i32.const 2))
    i32.mul)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("mixed_flat_folded", r1, r2, r3);
}

#[test]
fn test_folded_deeply_nested() {
    // ((1+2) * (3+4)) + ((5+6) * (7+8)) = 3*7 + 11*15 = 21+165 = 186
    let wat = r#"(module
  (func (result i32)
    (i32.add
      (i32.mul
        (i32.add (i32.const 1) (i32.const 2))
        (i32.add (i32.const 3) (i32.const 4)))
      (i32.mul
        (i32.add (i32.const 5) (i32.const 6))
        (i32.add (i32.const 7) (i32.const 8)))))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("deeply_nested", r1, r2, r3);
}

#[test]
fn test_folded_memory_store_load() {
    let wat = r#"(module
  (memory 1)
  (func (result i32)
    (i32.store (i32.const 0) (i32.const 42))
    (i32.load (i32.const 0)))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_mem", r1, r2, r3);
}

#[test]
fn test_folded_global_set_get() {
    let wat = r#"(module
  (global (mut i32) (i32.const 0))
  (func (result i32)
    (global.set 0 (i32.const 77))
    (global.get 0))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_global", r1, r2, r3);
}
