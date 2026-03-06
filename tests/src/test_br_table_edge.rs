/// Edge-case tests for br_table instruction via WAT.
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

macro_rules! t {
    ($label:expr, $wat:expr, $export:expr, $arg:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, vec![w1::values::Value::I32($arg)]);
        let r2 = run_wat!(w2, $wat, $export, vec![w2::values::Value::I32($arg)]);
        let r3 = run_wat!(w3, $wat, $export, vec![w3::values::Value::I32($arg)]);
        compare_three!($label, r1, r2, r3);
    }};
}

/// br_table with 0 label targets (only default). Always goes to default.
#[test]
fn test_br_table_default_only() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    block $out
      local.get 0
      br_table $out
      i32.const 99
      return
    end
    i32.const 42))";
    for &arg in &[0, 1, 999] {
        t!(&format!("default_only({})", arg), wat, "f", arg);
    }
}

/// br_table with 10 label targets selecting different return values.
#[test]
fn test_br_table_many_targets() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    (local i32)
    block $d
      block $b9
        block $b8
          block $b7
            block $b6
              block $b5
                block $b4
                  block $b3
                    block $b2
                      block $b1
                        block $b0
                          local.get 0
                          br_table $b0 $b1 $b2 $b3 $b4 $b5 $b6 $b7 $b8 $b9 $d
                        end
                        i32.const 10 local.set 1 br $d
                      end
                      i32.const 11 local.set 1 br $d
                    end
                    i32.const 12 local.set 1 br $d
                  end
                  i32.const 13 local.set 1 br $d
                end
                i32.const 14 local.set 1 br $d
              end
              i32.const 15 local.set 1 br $d
            end
            i32.const 16 local.set 1 br $d
          end
          i32.const 17 local.set 1 br $d
        end
        i32.const 18 local.set 1 br $d
      end
      i32.const 19 local.set 1 br $d
    end
    local.get 1))";
    for idx in 0..10 {
        t!(&format!("many({})", idx), wat, "f", idx);
    }
    // index 10 and 100 hit default
    t!("many(10)", wat, "f", 10);
    t!("many(100)", wat, "f", 100);
}

/// br_table with u32::MAX index (i32 -1) should go to default.
#[test]
fn test_br_table_max_index() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    (local i32)
    block $a
      block $b
        local.get 0
        br_table $b $a
      end
      i32.const 1 local.set 1 br $a
    end
    local.get 1))";
    // -1 as i32 == 0xFFFFFFFF as u32 → out of range → default ($a)
    t!("max_index(-1)", wat, "f", -1);
    // Also verify normal index 0 goes to $b (first label)
    t!("max_index(0)", wat, "f", 0);
}

/// Index 0 selects the first label, not default.
#[test]
fn test_br_table_zero_index() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    (local i32)
    block $outer
      block $second
        block $first
          local.get 0
          br_table $first $second $outer
        end
        i32.const 10 local.set 1 br $outer
      end
      i32.const 20 local.set 1 br $outer
    end
    local.get 1))";
    // index 0 → $first, index 1 → $second, index 2+ → $outer (default)
    t!("zero_idx(0)", wat, "f", 0);
    t!("zero_idx(1)", wat, "f", 1);
    t!("zero_idx(2)", wat, "f", 2);
    t!("zero_idx(99)", wat, "f", 99);
}

/// br_table inside a loop: dispatch/counter pattern.
#[test]
fn test_br_table_in_loop() {
    // Counts up from param until reaching 5, then returns the counter value.
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    (local i32)
    local.get 0
    local.set 1
    block $done (result i32)
      loop $lp
        local.get 1
        i32.const 5
        i32.ge_s
        if
          local.get 1
          br $done
        end
        local.get 1
        i32.const 1
        i32.add
        local.set 1
        i32.const 0
        br_table $lp $done
      end
      i32.const -1
    end))";
    for &arg in &[0, 3, 5, 7] {
        t!(&format!("loop({})", arg), wat, "f", arg);
    }
}

/// br_table where all labels and default point to the same block.
#[test]
fn test_br_table_all_same_target() {
    let wat = "(module
  (func (export \"f\") (param i32) (result i32)
    block $only
      local.get 0
      br_table $only $only $only $only $only $only
      unreachable
    end
    i32.const 77))";
    for &arg in &[0, 1, 2, 3, 4, 100, -1] {
        t!(&format!("all_same({})", arg), wat, "f", arg);
    }
}
