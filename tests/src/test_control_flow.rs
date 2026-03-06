/// Complex control-flow WAT tests: if/else values, nested blocks, br, return, calls.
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

macro_rules! check {
    ($wat:expr, $export:expr, $arg:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, $arg.iter().map(|&v| w1::values::Value::I32(v)).collect::<Vec<_>>());
        let r2 = run_wat!(w2, $wat, $export, $arg.iter().map(|&v| w2::values::Value::I32(v)).collect::<Vec<_>>());
        let r3 = run_wat!(w3, $wat, $export, $arg.iter().map(|&v| w3::values::Value::I32(v)).collect::<Vec<_>>());
        compare_three!(concat!($export, " ", stringify!($arg)), r1, r2, r3);
    }};
}

// 1. if/else that returns a value: abs(x)
#[test]
fn test_if_else_value() {
    let wat = "(module
  (func (export \"abs\") (param i32) (result i32)
    local.get 0 i32.const 0 i32.lt_s
    if (result i32) i32.const 0 local.get 0 i32.sub
    else local.get 0
    end))";
    check!(wat, "abs", [5i32]);
    check!(wat, "abs", [-5i32]);
    check!(wat, "abs", [0i32]);
}

// 2. Nested if: sign(x) → 1 / 0 / -1
#[test]
fn test_nested_if() {
    let wat = "(module
  (func (export \"sign\") (param i32) (result i32)
    local.get 0 i32.const 0 i32.gt_s
    if (result i32) i32.const 1
    else
      local.get 0 i32.eqz
      if (result i32) i32.const 0
      else i32.const -1
      end
    end))";
    check!(wat, "sign", [42i32]);
    check!(wat, "sign", [0i32]);
    check!(wat, "sign", [-7i32]);
}

// 3. Block value via br — always returns 100
#[test]
fn test_block_br_value() {
    let wat = "(module
  (func (export \"get_val\") (result i32)
    block (result i32)
      i32.const 100
      br 0
      i32.const 999
    end))";
    check!(wat, "get_val", []);
}

// 4. Loop computing sum 1..=n
#[test]
fn test_loop_with_result() {
    let wat = "(module
  (func (export \"sum\") (param i32) (result i32) (local i32 i32)
    i32.const 0 local.set 1
    i32.const 1 local.set 2
    block $done
      loop $next
        local.get 2 local.get 0 i32.gt_u br_if $done
        local.get 1 local.get 2 i32.add local.set 1
        local.get 2 i32.const 1 i32.add local.set 2
        br $next
      end
    end
    local.get 1))";
    check!(wat, "sum", [0i32]);
    check!(wat, "sum", [1i32]);
    check!(wat, "sum", [10i32]);
    check!(wat, "sum", [100i32]);
}

// 5. Nested blocks with br to different depths
#[test]
fn test_nested_blocks() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    block $a (result i32)
      block $b (result i32)
        local.get 0 i32.eqz
        if i32.const 10 br $a end
        local.get 0 i32.const 1 i32.eq
        if i32.const 20 br $b end
        i32.const 30
      end
    end))";
    check!(wat, "f", [0i32]);
    check!(wat, "f", [1i32]);
    check!(wat, "f", [2i32]);
}

// 6. Early return
#[test]
fn test_return_early() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    local.get 0 i32.eqz
    if i32.const -1 return end
    local.get 0 i32.const 2 i32.mul))";
    check!(wat, "f", [0i32]);
    check!(wat, "f", [5i32]);
    check!(wat, "f", [1i32]);
}

// 7. if without else — side-effect only (global increment)
#[test]
fn test_if_without_else() {
    let wat = "(module
  (global $g (mut i32) (i32.const 0))
  (func (export \"maybe_set\") (param i32)
    local.get 0
    if global.get $g i32.const 1 i32.add global.set $g end)
  (func (export \"get\") (result i32) global.get $g))";
    macro_rules! go {
        ($cr:ident) => {{
            let module = $cr::wat_parse_module::parse_wat(wat).unwrap();
            let store = $cr::store::Store::new();
            let mut vm = $cr::exec::Vm::new(store, vec![]);
            vm.add_module("test", &module).unwrap();
            let mi = &vm.modules[0];
            let (_, ms_idx) = mi.find_export("maybe_set").unwrap();
            let ms = mi.func_addr(ms_idx).unwrap();
            let (_, g_idx) = mi.find_export("get").unwrap();
            let g = mi.func_addr(g_idx).unwrap();
            vm.invoke(ms, vec![$cr::values::Value::I32(1)]).unwrap();
            let a = vm.invoke(g, vec![]).unwrap();
            vm.invoke(ms, vec![$cr::values::Value::I32(0)]).unwrap();
            let b = vm.invoke(g, vec![]).unwrap();
            vm.invoke(ms, vec![$cr::values::Value::I32(1)]).unwrap();
            let c = vm.invoke(g, vec![]).unwrap();
            (a, b, c)
        }};
    }
    let r1 = go!(w1);
    let r2 = go!(w2);
    let r3 = go!(w3);
    compare_three!("if_no_else", r1, r2, r3);
}

// 8. Internal helper calls: double_inc(x) = x*2+1
#[test]
fn test_multi_call_internal() {
    let wat = "(module
  (func $double (param i32) (result i32) local.get 0 i32.const 2 i32.mul)
  (func $inc (param i32) (result i32) local.get 0 i32.const 1 i32.add)
  (func (export \"double_inc\") (param i32) (result i32)
    local.get 0 call $double call $inc))";
    check!(wat, "double_inc", [5i32]);
    check!(wat, "double_inc", [0i32]);
    check!(wat, "double_inc", [10i32]);
}
