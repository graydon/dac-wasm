/// End-to-end tests: complex algorithms stress-testing the interpreters.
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

const BUBBLE_SORT_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\32\\00\\00\\00\\1e\\00\\00\\00\\0a\\00\\00\\00\\28\\00\\00\\00\\14\\00\\00\\00\")
  (func (export \"sort_and_get_first\") (result i32) (local i32 i32 i32 i32 i32)
    i32.const 0 local.set 0
    block $outer_done
      loop $outer
        local.get 0 i32.const 5 i32.ge_u br_if $outer_done
        i32.const 0 local.set 1
        block $inner_done
          loop $inner
            local.get 1 i32.const 4 i32.ge_u br_if $inner_done
            local.get 1 i32.const 4 i32.mul i32.load local.set 2
            local.get 1 i32.const 1 i32.add i32.const 4 i32.mul i32.load local.set 3
            local.get 2 local.get 3 i32.gt_u
            if
              local.get 1 i32.const 4 i32.mul local.get 3 i32.store
              local.get 1 i32.const 1 i32.add i32.const 4 i32.mul local.get 2 i32.store
            end
            local.get 1 i32.const 1 i32.add local.set 1
            br $inner
          end
        end
        local.get 0 i32.const 1 i32.add local.set 0
        br $outer
      end
    end
    i32.const 0 i32.load))";

#[test]
fn test_bubble_sort() {
    let r1 = run_wat!(w1, BUBBLE_SORT_WAT, "sort_and_get_first", vec![]);
    let r2 = run_wat!(w2, BUBBLE_SORT_WAT, "sort_and_get_first", vec![]);
    let r3 = run_wat!(w3, BUBBLE_SORT_WAT, "sort_and_get_first", vec![]);
    compare_three!("bubble_sort_first==10", r1, r2, r3);
}

const COLLATZ_WAT: &str = "\
(module
  (func (export \"collatz\") (param i32) (result i32) (local i32)
    i32.const 0 local.set 1
    block $done
      loop $next
        local.get 0 i32.const 1 i32.le_u br_if $done
        local.get 0 i32.const 2 i32.rem_u i32.eqz
        if
          local.get 0 i32.const 2 i32.div_u local.set 0
        else
          local.get 0 i32.const 3 i32.mul i32.const 1 i32.add local.set 0
        end
        local.get 1 i32.const 1 i32.add local.set 1
        br $next
      end
    end
    local.get 1))";

#[test]
fn test_collatz() {
    for (n, expected) in [(1, 0), (2, 1), (3, 7), (27, 111)] {
        let r1 = run_wat!(w1, COLLATZ_WAT, "collatz", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, COLLATZ_WAT, "collatz", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, COLLATZ_WAT, "collatz", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("collatz({})=={}", n, expected), r1, r2, r3);
    }
}

const POPCOUNT_WAT: &str = "\
(module
  (func (export \"popcount\") (param i32) (result i32) (local i32 i32)
    i32.const 0 local.set 1
    i32.const 32 local.set 2
    block $done
      loop $next
        local.get 2 i32.eqz br_if $done
        local.get 1 local.get 0 i32.const 1 i32.and i32.add local.set 1
        local.get 0 i32.const 1 i32.shr_u local.set 0
        local.get 2 i32.const 1 i32.sub local.set 2
        br $next
      end
    end
    local.get 1))";

#[test]
fn test_popcount_manual() {
    for (n, expected) in [(0, 0), (255, 8), (-1i32 as u32 as i32, 32)] {
        let r1 = run_wat!(w1, POPCOUNT_WAT, "popcount", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, POPCOUNT_WAT, "popcount", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, POPCOUNT_WAT, "popcount", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("popcount({})=={}", n, expected), r1, r2, r3);
    }
}

const BSEARCH_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\0a\\00\\00\\00\\14\\00\\00\\00\\1e\\00\\00\\00\\28\\00\\00\\00\\32\\00\\00\\00\\3c\\00\\00\\00\\46\\00\\00\\00\\50\\00\\00\\00\\5a\\00\\00\\00\\64\\00\\00\\00\")
  (func (export \"search\") (param i32) (result i32) (local i32 i32 i32 i32)
    i32.const 0 local.set 1
    i32.const 9 local.set 2
    block $not_found
      loop $loop
        local.get 1 local.get 2 i32.gt_s br_if $not_found
        local.get 1 local.get 2 i32.add i32.const 2 i32.div_u local.set 3
        local.get 3 i32.const 4 i32.mul i32.load local.set 4
        local.get 4 local.get 0 i32.eq
        if local.get 3 return end
        local.get 4 local.get 0 i32.lt_u
        if
          local.get 3 i32.const 1 i32.add local.set 1
        else
          local.get 3 i32.const 1 i32.sub local.set 2
        end
        br $loop
      end
    end
    i32.const -1))";

#[test]
fn test_binary_search() {
    for (target, expected) in [(30, 2), (100, 9), (5, -1), (55, -1)] {
        let r1 = run_wat!(w1, BSEARCH_WAT, "search", vec![w1::values::Value::I32(target)]);
        let r2 = run_wat!(w2, BSEARCH_WAT, "search", vec![w2::values::Value::I32(target)]);
        let r3 = run_wat!(w3, BSEARCH_WAT, "search", vec![w3::values::Value::I32(target)]);
        compare_three!(&format!("search({})=={}", target, expected), r1, r2, r3);
    }
}

const ACKERMANN_WAT: &str = "\
(module
  (func $ack (export \"ack\") (param i32 i32) (result i32)
    local.get 0 i32.eqz
    if (result i32)
      local.get 1 i32.const 1 i32.add
    else
      local.get 1 i32.eqz
      if (result i32)
        local.get 0 i32.const 1 i32.sub i32.const 1 call $ack
      else
        local.get 0 i32.const 1 i32.sub
        local.get 0 local.get 1 i32.const 1 i32.sub call $ack
        call $ack
      end
    end))";

#[test]
fn test_ackermann() {
    for (m, n, expected) in [(0, 0, 1), (1, 1, 3), (2, 2, 7), (3, 3, 61)] {
        let r1 = run_wat!(w1, ACKERMANN_WAT, "ack", vec![w1::values::Value::I32(m), w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, ACKERMANN_WAT, "ack", vec![w2::values::Value::I32(m), w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, ACKERMANN_WAT, "ack", vec![w3::values::Value::I32(m), w3::values::Value::I32(n)]);
        compare_three!(&format!("ack({},{})={}", m, n, expected), r1, r2, r3);
    }
}

const STRLEN_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\48\\65\\6c\\6c\\6f\\2c\\20\\57\\65\\62\\41\\73\\73\\65\\6d\\62\\6c\\79\\21\\00\")
  (func (export \"strlen\") (result i32) (local i32)
    i32.const 0 local.set 0
    block $done
      loop $next
        local.get 0 i32.load8_u i32.eqz br_if $done
        local.get 0 i32.const 1 i32.add local.set 0
        br $next
      end
    end
    local.get 0))";

#[test]
fn test_strlen() {
    let r1 = run_wat!(w1, STRLEN_WAT, "strlen", vec![]);
    let r2 = run_wat!(w2, STRLEN_WAT, "strlen", vec![]);
    let r3 = run_wat!(w3, STRLEN_WAT, "strlen", vec![]);
    compare_three!("strlen==19", r1, r2, r3);
}
