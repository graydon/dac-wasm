/// WAT stress tests and start-function e2e test.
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

macro_rules! run_wat_start {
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

macro_rules! t {
    ($label:expr, $wat:expr, $export:expr) => {
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_nested_block_br_multilevel() {
    let wat = r#"(module
  (func (result i32)
    (block (result i32)
      (block (result i32)
        (i32.const 99)
        (br 1))
      (i32.const 0)))
  (export "f" (func 0))
)"#;
    t!("nested_block_br", wat, "f");
}

#[test]
fn test_nested_loop_br_if() {
    // loop counts down from 5, returns final value 0
    let wat = "\
(module
  (func (result i32) (local i32)
    i32.const 5 local.set 0
    block loop
      local.get 0 i32.eqz br_if 1
      local.get 0 i32.const 1 i32.sub local.set 0
      br 0
    end end
    local.get 0)
  (export \"f\" (func 0)))";
    t!("nested_loop_br_if", wat, "f");
}

#[test]
fn test_mutual_calls() {
    // C(0) returns 100, B(1) calls C + 10, A(2) calls B + 1 = 111
    let wat = r#"(module
  (func $c (result i32) i32.const 100)
  (func $b (result i32) call $c i32.const 10 i32.add)
  (func $a (result i32) call $b i32.const 1 i32.add)
  (export "f" (func 2))
)"#;
    t!("mutual_calls", wat, "f");
}

#[test]
fn test_mutable_global_across_funcs() {
    // func 0 writes global 0, func 1 calls func 0 then reads global
    let wat = "\
(module
  (global (mut i32) i32.const 0)
  (func i32.const 42 global.set 0)
  (func (result i32) call 0 global.get 0)
  (export \"f\" (func 1)))";
    t!("mut_global_chain", wat, "f");
}

#[test]
fn test_memory_grow() {
    // grow by 1 page, store at byte 65536 (start of new page), load back
    let wat = r#"(module
  (memory 1)
  (func (result i32)
    (drop (memory.grow (i32.const 1)))
    (i32.store (i32.const 65536) (i32.const 48879))
    (i32.load (i32.const 65536)))
  (export "f" (func 0))
)"#;
    t!("memory_grow", wat, "f");
}

#[test]
fn test_memory_boundary_load8() {
    let wat = r#"(module
  (memory 1)
  (func (result i32)
    (i32.store8 (i32.const 65535) (i32.const 171))
    (i32.load8_u (i32.const 65535)))
  (export "f" (func 0))
)"#;
    t!("mem_boundary", wat, "f");
}

#[test]
fn test_start_function_e2e() {
    // start func (0) sets global to 777, exported func (1) reads it
    let wat = "\
(module
  (global (mut i32) i32.const 0)
  (func i32.const 777 global.set 0)
  (func (result i32) global.get 0)
  (start 0)
  (export \"f\" (func 1)))";
    let r1 = run_wat_start!(w1, wat, "f", vec![]);
    let r2 = run_wat_start!(w2, wat, "f", vec![]);
    let r3 = run_wat_start!(w3, wat, "f", vec![]);
    compare_three!("start_func", r1, r2, r3);
}

#[test]
fn test_select_i64() {
    let wat = "\
(module
  (func (param i64 i64 i32) (result i64)
    local.get 0 local.get 1 local.get 2 select)
  (export \"f\" (func 0)))";
    // condition 0 → pick second operand (222)
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I64(111), w1::values::Value::I64(222), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I64(111), w2::values::Value::I64(222), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I64(111), w3::values::Value::I64(222), w3::values::Value::I32(0)]);
    compare_three!("select_i64", r1, r2, r3);
}

#[test]
fn test_br_table_default() {
    // index 5 exceeds table → default (label 2) → outer block → 30
    let wat = "\
(module
  (func (param i32) (result i32)
    block block block
      local.get 0
      br_table 0 1 2
    end
    i32.const 10 return
    end
    i32.const 20 return
    end
    i32.const 30)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("br_table_default", r1, r2, r3);
}

#[test]
fn test_deeply_nested_if_else() {
    // nested: if 1 → if 0 → else 200
    let wat = r#"(module
  (func (param i32 i32) (result i32)
    (if (result i32) (local.get 0)
      (then (if (result i32) (local.get 1)
        (then (i32.const 100))
        (else (i32.const 200))))
      (else (i32.const 300))))
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1), w3::values::Value::I32(0)]);
    compare_three!("deep_if_else", r1, r2, r3);
}

#[test]
fn test_factorial_recursive() {
    // self-recursive factorial: fact(10) = 3628800
    let wat = r#"(module
  (func $fact (param $n i32) (result i32)
    local.get $n i32.const 1 i32.le_s
    if (result i32)
      i32.const 1
    else
      local.get $n
      local.get $n i32.const 1 i32.sub call $fact
      i32.mul
    end)
  (export "f" (func 0))
)"#;
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(10)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(10)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(10)]);
    compare_three!("factorial_10", r1, r2, r3);
}

#[test]
fn test_global_counter_loop() {
    // loop increments global 100 times
    let wat = "\
(module
  (global (mut i32) i32.const 0)
  (func (result i32) (local i32)
    i32.const 100 local.set 0
    block loop
      global.get 0 i32.const 1 i32.add global.set 0
      local.get 0 i32.const 1 i32.sub local.set 0
      local.get 0 br_if 0
    end end
    global.get 0)
  (export \"f\" (func 0)))";
    t!("global_counter", wat, "f");
}
