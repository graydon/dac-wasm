/// WAT-level tests for global variables across w1, w2, w3.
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
fn test_global_get_const() {
    let wat = "(module (global i32 (i32.const 42)) (func (export \"get\") (result i32) global.get 0))";
    let r1 = run_wat!(w1, wat, "get", vec![]);
    let r2 = run_wat!(w2, wat, "get", vec![]);
    let r3 = run_wat!(w3, wat, "get", vec![]);
    compare_three!("global_get_const", r1, r2, r3);
}

#[test]
fn test_global_mut_set() {
    let wat = "(module (global (mut i32) (i32.const 0)) (func (export \"set_and_get\") (param i32) (result i32) local.get 0 global.set 0 global.get 0))";
    for val in [99i32, 0] {
        let r1 = run_wat!(w1, wat, "set_and_get", vec![w1::values::Value::I32(val)]);
        let r2 = run_wat!(w2, wat, "set_and_get", vec![w2::values::Value::I32(val)]);
        let r3 = run_wat!(w3, wat, "set_and_get", vec![w3::values::Value::I32(val)]);
        compare_three!("global_mut_set", r1, r2, r3);
    }
}

#[test]
fn test_global_counter() {
    let wat = "(module (global $c (mut i32) (i32.const 0)) (func (export \"inc\") (result i32) global.get $c i32.const 1 i32.add global.set $c global.get $c))";
    // Each crate gets its own VM so we must chain calls within one VM.
    macro_rules! check_counter {
        ($cr:ident) => {{
            let module = $cr::wat_parse_module::parse_wat(wat).unwrap();
            let store = $cr::store::Store::new();
            let mut vm = $cr::exec::Vm::new(store, vec![]);
            vm.add_module("test", &module).unwrap();
            let mi = &vm.modules[0];
            let (_, idx) = mi.find_export("inc").expect("export not found");
            let addr = mi.func_addr(idx).expect("func addr not found");
            let a = vm.invoke(addr, vec![]);
            let b = vm.invoke(addr, vec![]);
            let c = vm.invoke(addr, vec![]);
            (a, b, c)
        }};
    }
    let (a1, b1, c1) = check_counter!(w1);
    let (a2, b2, c2) = check_counter!(w2);
    let (a3, b3, c3) = check_counter!(w3);
    compare_three!("counter_1", a1, a2, a3);
    compare_three!("counter_2", b1, b2, b3);
    compare_three!("counter_3", c1, c2, c3);
}

#[test]
fn test_global_multiple() {
    let wat = "(module (global $a i32 (i32.const 10)) (global $b (mut i32) (i32.const 20)) (func (export \"sum\") (result i32) global.get $a global.get $b i32.add) (func (export \"set_b\") (param i32) local.get 0 global.set $b))";
    macro_rules! check_multi {
        ($cr:ident) => {{
            let module = $cr::wat_parse_module::parse_wat(wat).unwrap();
            let store = $cr::store::Store::new();
            let mut vm = $cr::exec::Vm::new(store, vec![]);
            vm.add_module("test", &module).unwrap();
            let mi = &vm.modules[0];
            let (_, si) = mi.find_export("sum").unwrap();
            let sum_addr = mi.func_addr(si).unwrap();
            let (_, bi) = mi.find_export("set_b").unwrap();
            let setb_addr = mi.func_addr(bi).unwrap();
            let s1 = vm.invoke(sum_addr, vec![]);
            vm.invoke(setb_addr, vec![$cr::values::Value::I32(100)]).unwrap();
            let s2 = vm.invoke(sum_addr, vec![]);
            (s1, s2)
        }};
    }
    let (s1a, s2a) = check_multi!(w1);
    let (s1b, s2b) = check_multi!(w2);
    let (s1c, s2c) = check_multi!(w3);
    compare_three!("multi_sum_30", s1a, s1b, s1c);
    compare_three!("multi_sum_110", s2a, s2b, s2c);
}

#[test]
fn test_global_i64() {
    let wat = "(module (global (mut i64) (i64.const 0)) (func (export \"set_get\") (param i64) (result i64) local.get 0 global.set 0 global.get 0))";
    let r1 = run_wat!(w1, wat, "set_get", vec![w1::values::Value::I64(9999999999)]);
    let r2 = run_wat!(w2, wat, "set_get", vec![w2::values::Value::I64(9999999999)]);
    let r3 = run_wat!(w3, wat, "set_get", vec![w3::values::Value::I64(9999999999)]);
    compare_three!("global_i64", r1, r2, r3);
}

#[test]
fn test_global_f32() {
    let wat = "(module (global f32 (f32.const 3.14)) (func (export \"get\") (result f32) global.get 0))";
    let r1 = run_wat!(w1, wat, "get", vec![]);
    let r2 = run_wat!(w2, wat, "get", vec![]);
    let r3 = run_wat!(w3, wat, "get", vec![]);
    compare_three!("global_f32", r1, r2, r3);
}

#[test]
fn test_global_f64() {
    let wat = "(module (global f64 (f64.const 2.718281828)) (func (export \"get\") (result f64) global.get 0))";
    let r1 = run_wat!(w1, wat, "get", vec![]);
    let r2 = run_wat!(w2, wat, "get", vec![]);
    let r3 = run_wat!(w3, wat, "get", vec![]);
    compare_three!("global_f64", r1, r2, r3);
}

#[test]
fn test_global_in_loop() {
    let wat = "(module (global $sum (mut i32) (i32.const 0)) (func (export \"sum_to\") (param i32) (result i32) (local i32) i32.const 0 global.set $sum i32.const 1 local.set 1 block $done loop $next local.get 1 local.get 0 i32.gt_u br_if $done global.get $sum local.get 1 i32.add global.set $sum local.get 1 i32.const 1 i32.add local.set 1 br $next end end global.get $sum))";
    for (n, expected_label) in [(10, "sum_to_10"), (100, "sum_to_100")] {
        let r1 = run_wat!(w1, wat, "sum_to", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, wat, "sum_to", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, wat, "sum_to", vec![w3::values::Value::I32(n)]);
        compare_three!(expected_label, r1, r2, r3);
    }
}
