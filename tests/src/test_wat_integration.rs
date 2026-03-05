/// WAT integration tests — realistic multi-function programs.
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

macro_rules! t {
    ($label:expr, $wat:expr, $export:expr) => {
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
    };
    ($label:expr, $wat:expr, $export:expr, $args:expr) => {
        let r1 = run_wat!(w1, $wat, $export, $args.iter().map(|v| w1::values::Value::I32(*v)).collect());
        let r2 = run_wat!(w2, $wat, $export, $args.iter().map(|v| w2::values::Value::I32(*v)).collect());
        let r3 = run_wat!(w3, $wat, $export, $args.iter().map(|v| w3::values::Value::I32(*v)).collect());
        compare_three!($label, r1, r2, r3);
    };
}

/// Bubble sort 5 i32s in memory [5,3,8,1,4] and return min/max.
#[test]
fn test_bubblesort() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\05\\00\\00\\00\\03\\00\\00\\00\\08\\00\\00\\00\\01\\00\\00\\00\\04\\00\\00\\00\")
  (func $swap (param i32 i32) (local i32)
    local.get 0 i32.load
    local.set 2
    local.get 0 local.get 1 i32.load i32.store
    local.get 1 local.get 2 i32.store)
  (func $sort (local i32 i32)
    i32.const 0 local.set 0
    block $outer
      loop $outer_loop
        local.get 0 i32.const 4 i32.ge_u br_if $outer
        i32.const 0 local.set 1
        block $inner
          loop $inner_loop
            local.get 1 i32.const 4 local.get 0 i32.sub i32.const 1 i32.sub i32.ge_u br_if $inner
            local.get 1 i32.const 4 i32.mul i32.load
            local.get 1 i32.const 1 i32.add i32.const 4 i32.mul i32.load
            i32.gt_s
            if
              local.get 1 i32.const 4 i32.mul
              local.get 1 i32.const 1 i32.add i32.const 4 i32.mul
              call $swap
            end
            local.get 1 i32.const 1 i32.add local.set 1
            br $inner_loop
          end
        end
        local.get 0 i32.const 1 i32.add local.set 0
        br $outer_loop
      end
    end)
  (func $get_min (result i32) call $sort i32.const 0 i32.load)
  (func $get_max (result i32) call $sort i32.const 16 i32.load)
  (export \"get_min\" (func 2))
  (export \"get_max\" (func 3)))";
    t!("bubblesort_min", wat, "get_min");
    t!("bubblesort_max", wat, "get_max");
}

/// Compute strlen of "hello\00" stored in memory.
#[test]
fn test_string_length() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"hello\\00\")
  (func $strlen (result i32) (local i32 i32)
    i32.const 0 local.set 0
    block $done
      loop $loop
        local.get 0 i32.load8_u
        i32.eqz br_if $done
        local.get 0 i32.const 1 i32.add local.set 0
        br $loop
      end
    end
    local.get 0)
  (export \"strlen\" (func 0)))";
    t!("string_length", wat, "strlen");
}

/// Sum 5 i32s [10,20,30,40,50] stored in memory.
#[test]
fn test_accumulator() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\0a\\00\\00\\00\\14\\00\\00\\00\\1e\\00\\00\\00\\28\\00\\00\\00\\32\\00\\00\\00\")
  (func $sum (result i32) (local i32 i32 i32)
    i32.const 0 local.set 0
    i32.const 0 local.set 1
    i32.const 5 local.set 2
    block $done
      loop $loop
        local.get 0 local.get 2 i32.ge_u br_if $done
        local.get 1
        local.get 0 i32.const 4 i32.mul i32.load
        i32.add local.set 1
        local.get 0 i32.const 1 i32.add local.set 0
        br $loop
      end
    end
    local.get 1)
  (export \"sum\" (func 0)))";
    t!("accumulator_sum", wat, "sum");
}

/// Copy 8 bytes from offset 0 to offset 100, then load i32 from offset 100.
#[test]
fn test_memory_copy() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\ab\\cd\\ef\\12\\34\\56\\78\\9a\")
  (func $copy (param i32 i32 i32) (local i32)
    i32.const 0 local.set 3
    block $done
      loop $loop
        local.get 3 local.get 2 i32.ge_u br_if $done
        local.get 1 local.get 3 i32.add
        local.get 0 local.get 3 i32.add i32.load8_u
        i32.store8
        local.get 3 i32.const 1 i32.add local.set 3
        br $loop
      end
    end)
  (func $run (result i32)
    i32.const 0
    i32.const 100
    i32.const 8
    call $copy
    i32.const 100 i32.load)
  (export \"run\" (func 1)))";
    t!("memory_copy", wat, "run");
}
