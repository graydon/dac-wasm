/// Nested loop tests with various branch instructions.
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

#[test]
fn test_nested_loop_break_outer() {
    let wat = "(module (func (export \"f\") (result i32) (local i32 i32)
    i32.const 0 local.set 0
    block $outer loop $outer_loop
      i32.const 0 local.set 1
      loop $inner
        local.get 1 i32.const 1 i32.add local.set 1
        local.get 1 i32.const 5 i32.ge_u if br $outer end
        br $inner
      end
      local.get 0 i32.const 1 i32.add local.set 0
      br $outer_loop
    end end local.get 1))";
    check!(wat, "f", []);
}

#[test]
fn test_nested_loop_br_if_outer() {
    let wat = "(module (func (export \"f\") (param i32) (result i32) (local i32 i32)
    i32.const 0 local.set 1
    i32.const 0 local.set 2
    block $out loop $outer
      local.get 2 i32.const 10 i32.ge_u br_if $out
      local.get 1 local.get 2 i32.add local.set 1
      local.get 1 local.get 0 i32.gt_s br_if $out
      local.get 2 i32.const 1 i32.add local.set 2
      br $outer
    end end local.get 1))";
    check!(wat, "f", [10i32]);
    check!(wat, "f", [100i32]);
    check!(wat, "f", [0i32]);
}

#[test]
fn test_triple_nested_loop() {
    let wat = "(module (func (export \"f\") (result i32) (local i32 i32 i32 i32)
    i32.const 0 local.set 3
    i32.const 1 local.set 0
    block $d0 loop $l0
      local.get 0 i32.const 5 i32.gt_u br_if $d0
      i32.const 1 local.set 1
      block $d1 loop $l1
        local.get 1 i32.const 5 i32.gt_u br_if $d1
        i32.const 1 local.set 2
        block $d2 loop $l2
          local.get 2 i32.const 5 i32.gt_u br_if $d2
          local.get 0 local.get 1 i32.mul local.get 2 i32.mul
          i32.const 30 i32.lt_u
          if local.get 3 i32.const 1 i32.add local.set 3 end
          local.get 2 i32.const 1 i32.add local.set 2 br $l2
        end end
        local.get 1 i32.const 1 i32.add local.set 1 br $l1
      end end
      local.get 0 i32.const 1 i32.add local.set 0 br $l0
    end end local.get 3))";
    check!(wat, "f", []);
}

#[test]
fn test_loop_with_block_exit() {
    let wat = "(module (func (export \"f\") (param i32) (result i32) (local i32)
    i32.const 0 local.set 1
    block $exit loop $lp
      local.get 1 i32.const 1 i32.add local.set 1
      local.get 1 local.get 0 i32.ge_s if br $exit end
      br $lp
    end end local.get 1))";
    check!(wat, "f", [1i32]);
    check!(wat, "f", [7i32]);
}

#[test]
fn test_nested_loop_matrix_sum() {
    let wat = "(module (memory (export \"mem\") 1)
  (func (export \"f\") (result i32) (local i32 i32 i32)
    i32.const 0 local.set 0
    block $fi loop $fl
      local.get 0 i32.const 16 i32.ge_u br_if $fi
      local.get 0 i32.const 2 i32.shl local.get 0 i32.const 1 i32.add i32.store
      local.get 0 i32.const 1 i32.add local.set 0 br $fl
    end end
    i32.const 0 local.set 2
    i32.const 0 local.set 0
    block $do loop $lo
      local.get 0 i32.const 4 i32.ge_u br_if $do
      i32.const 0 local.set 1
      block $di loop $li
        local.get 1 i32.const 4 i32.ge_u br_if $di
        local.get 2
        local.get 0 i32.const 4 i32.mul local.get 1 i32.add i32.const 2 i32.shl
        i32.load i32.add local.set 2
        local.get 1 i32.const 1 i32.add local.set 1 br $li
      end end
      local.get 0 i32.const 1 i32.add local.set 0 br $lo
    end end local.get 2))";
    check!(wat, "f", []);
}

#[test]
fn test_loop_accumulator_with_break() {
    let wat = "(module (func (export \"f\") (result i32) (local i32 i32 i32)
    i32.const 0 local.set 0
    i32.const 0 local.set 2
    block $od loop $ol
      local.get 2 i32.const 3 i32.ge_u br_if $od
      i32.const 0 local.set 1
      block $id loop $il
        local.get 1 i32.const 3 i32.add local.set 1
        local.get 1 i32.const 10 i32.gt_s br_if $id
        br $il
      end end
      local.get 0 local.get 1 i32.add local.set 0
      local.get 2 i32.const 1 i32.add local.set 2 br $ol
    end end local.get 0))";
    check!(wat, "f", []);
}

#[test]
fn test_nested_loop_named_labels() {
    let wat = "(module (func (export \"f\") (param i32) (result i32) (local i32 i32)
    i32.const 0 local.set 1
    i32.const 0 local.set 2
    block $outer loop $outer_l
      local.get 2 local.get 0 i32.ge_s br_if $outer
      block $inner loop $inner_l
        local.get 1 i32.const 1 i32.add local.set 1
        local.get 1 i32.const 3 i32.rem_u i32.eqz br_if $inner
        br $inner_l
      end end
      local.get 2 i32.const 1 i32.add local.set 2 br $outer_l
    end end local.get 1))";
    check!(wat, "f", [4i32]);
    check!(wat, "f", [1i32]);
}

#[test]
fn test_loop_br_if_continue() {
    let wat = "(module (func (export \"f\") (result i32) (local i32 i32)
    i32.const 0 local.set 0
    i32.const 0 local.set 1
    block $done loop $lp
      local.get 1 i32.const 1 i32.add local.set 1
      local.get 1 i32.const 10 i32.gt_u br_if $done
      local.get 1 i32.const 2 i32.rem_u i32.eqz br_if $lp
      local.get 0 local.get 1 i32.add local.set 0 br $lp
    end end local.get 0))";
    check!(wat, "f", []);
}
