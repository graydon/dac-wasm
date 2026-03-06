/// Differential tests for trap edge cases across w1, w2, w3.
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

macro_rules! instantiate_and_start {
    ($cr:ident, $wat:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let idx = vm.add_module("test", &module).unwrap();
        vm.run_start(idx as usize)
    }};
}

macro_rules! start_then_call {
    ($cr:ident, $wat:expr, $export:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let mod_idx = vm.add_module("test", &module).unwrap();
        vm.run_start(mod_idx as usize).unwrap();
        let mi = &vm.modules[mod_idx as usize];
        let (_, idx) = mi.find_export($export).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, vec![])
    }};
}

#[test]
fn test_unreachable_traps() {
    let wat = "(module (func (export \"go\") unreachable))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on unreachable");
    assert!(r2.is_err(), "w2 should trap on unreachable");
    assert!(r3.is_err(), "w3 should trap on unreachable");
    compare_three!("unreachable_trap_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_unreachable_after_return() {
    let wat = "(module (func (export \"go\") (result i32) i32.const 42 return unreachable))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_ok(), "w1 should succeed (dead unreachable)");
    compare_three!("unreachable_after_return", r1, r2, r3);
}

#[test]
fn test_unreachable_in_branch() {
    let wat = "\
(module
  (func (export \"go\") (param i32) (result i32)
    local.get 0
    if (result i32)
      unreachable
    else
      i32.const 1
    end))";
    // arg=0 -> else branch -> returns 1
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(0)]);
    assert!(r1.is_ok(), "w1 else branch should succeed");
    compare_three!("branch_else_ok", r1, r2, r3);

    // arg=1 -> if branch -> unreachable -> trap
    let r1 = run_wat!(w1, wat, "go", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "go", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "go", vec![w3::values::Value::I32(1)]);
    assert!(r1.is_err(), "w1 if branch should trap");
    compare_three!("branch_if_trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_start_function_runs() {
    let wat = "\
(module
  (memory 1)
  (func $init i32.const 0 i32.const 42 i32.store)
  (func (export \"read\") (result i32) i32.const 0 i32.load)
  (start $init))";
    let r1 = start_then_call!(w1, wat, "read");
    let r2 = start_then_call!(w2, wat, "read");
    let r3 = start_then_call!(w3, wat, "read");
    assert!(r1.is_ok(), "w1 start+read should succeed");
    compare_three!("start_function_runs", r1, r2, r3);
}

#[test]
fn test_start_function_traps() {
    let wat = "(module (func $boom unreachable) (start $boom))";
    let r1 = instantiate_and_start!(w1, wat);
    let r2 = instantiate_and_start!(w2, wat);
    let r3 = instantiate_and_start!(w3, wat);
    assert!(r1.is_err(), "w1 start should trap on unreachable");
    assert!(r2.is_err(), "w2 start should trap on unreachable");
    assert!(r3.is_err(), "w3 start should trap on unreachable");
    compare_three!("start_traps_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_start_sets_global() {
    let wat = "\
(module
  (global $g (mut i32) (i32.const 0))
  (func $init i32.const 99 global.set 0)
  (func (export \"get\") (result i32) global.get 0)
  (start $init))";
    let r1 = start_then_call!(w1, wat, "get");
    let r2 = start_then_call!(w2, wat, "get");
    let r3 = start_then_call!(w3, wat, "get");
    assert!(r1.is_ok(), "w1 start+get should succeed");
    compare_three!("start_sets_global", r1, r2, r3);
}

#[test]
fn test_div_by_zero_traps() {
    let wat = "(module (func (export \"go\") (result i32) i32.const 10 i32.const 0 i32.div_s))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on div by zero");
    assert!(r2.is_err(), "w2 should trap on div by zero");
    assert!(r3.is_err(), "w3 should trap on div by zero");
    compare_three!("div_by_zero_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_integer_overflow_traps() {
    let wat = "(module (func (export \"go\") (result i32) i32.const -2147483648 i32.const -1 i32.div_s))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on INT_MIN / -1");
    assert!(r2.is_err(), "w2 should trap on INT_MIN / -1");
    assert!(r3.is_err(), "w3 should trap on INT_MIN / -1");
    compare_three!("int_overflow_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}
