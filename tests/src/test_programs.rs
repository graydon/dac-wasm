/// End-to-end tests: realistic WAT programs exercising many features together.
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

const FIB_WAT: &str = "\
(module
  (func (export \"fib\") (param i32) (result i32) (local i32 i32 i32 i32)
    i32.const 0 local.set 1
    i32.const 1 local.set 2
    i32.const 0 local.set 3
    block $done
      loop $next
        local.get 3 local.get 0 i32.ge_u br_if $done
        local.get 2 local.set 4
        local.get 1 local.get 2 i32.add local.set 2
        local.get 4 local.set 1
        local.get 3 i32.const 1 i32.add local.set 3
        br $next
      end
    end
    local.get 1))";

#[test]
fn test_fibonacci() {
    for (n, expected) in [(0, 0), (1, 1), (10, 55), (20, 6765)] {
        let r1 = run_wat!(w1, FIB_WAT, "fib", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, FIB_WAT, "fib", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, FIB_WAT, "fib", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("fib({})=={}", n, expected), r1, r2, r3);
    }
}

const GCD_WAT: &str = "\
(module
  (func $gcd (export \"gcd\") (param i32 i32) (result i32)
    local.get 1
    i32.eqz
    if (result i32)
      local.get 0
    else
      local.get 1
      local.get 0 local.get 1 i32.rem_u
      call $gcd
    end))";

#[test]
fn test_gcd() {
    for (a, b, expected) in [(48, 18, 6), (100, 75, 25), (7, 13, 1)] {
        let r1 = run_wat!(w1, GCD_WAT, "gcd", vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
        let r2 = run_wat!(w2, GCD_WAT, "gcd", vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
        let r3 = run_wat!(w3, GCD_WAT, "gcd", vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
        compare_three!(&format!("gcd({},{})={}", a, b, expected), r1, r2, r3);
    }
}

const FACT_WAT: &str = "\
(module
  (func $fact (export \"fact\") (param i32) (result i32)
    local.get 0
    i32.eqz
    if (result i32)
      i32.const 1
    else
      local.get 0
      local.get 0 i32.const 1 i32.sub call $fact
      i32.mul
    end))";

#[test]
fn test_factorial() {
    for (n, expected) in [(0, 1), (1, 1), (5, 120), (10, 3628800)] {
        let r1 = run_wat!(w1, FACT_WAT, "fact", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, FACT_WAT, "fact", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, FACT_WAT, "fact", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("fact({})=={}", n, expected), r1, r2, r3);
    }
}

const IS_PRIME_WAT: &str = "\
(module
  (func (export \"is_prime\") (param i32) (result i32) (local i32)
    local.get 0 i32.const 2 i32.lt_u
    if i32.const 0 return end
    i32.const 2 local.set 1
    block $not_prime
      loop $check
        local.get 1 local.get 1 i32.mul local.get 0 i32.gt_u br_if $not_prime
        local.get 0 local.get 1 i32.rem_u i32.eqz
        if i32.const 0 return end
        local.get 1 i32.const 1 i32.add local.set 1
        br $check
      end
    end
    i32.const 1))";

#[test]
fn test_is_prime() {
    for (n, expected) in [(0, 0), (1, 0), (2, 1), (7, 1), (9, 0), (97, 1)] {
        let r1 = run_wat!(w1, IS_PRIME_WAT, "is_prime", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, IS_PRIME_WAT, "is_prime", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, IS_PRIME_WAT, "is_prime", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("is_prime({})=={}", n, expected), r1, r2, r3);
    }
}

const SUM_MEM_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\0a\\00\\00\\00\\14\\00\\00\\00\\1e\\00\\00\\00\\28\\00\\00\\00\\32\\00\\00\\00\")
  (func (export \"sum\") (param i32) (result i32) (local i32 i32)
    i32.const 0 local.set 1
    i32.const 0 local.set 2
    block $done
      loop $next
        local.get 2 local.get 0 i32.ge_u br_if $done
        local.get 1
        local.get 2 i32.const 4 i32.mul i32.load
        i32.add local.set 1
        local.get 2 i32.const 1 i32.add local.set 2
        br $next
      end
    end
    local.get 1))";

#[test]
fn test_sum_memory_array() {
    for (count, expected) in [(5, 150), (3, 60)] {
        let r1 = run_wat!(w1, SUM_MEM_WAT, "sum", vec![w1::values::Value::I32(count)]);
        let r2 = run_wat!(w2, SUM_MEM_WAT, "sum", vec![w2::values::Value::I32(count)]);
        let r3 = run_wat!(w3, SUM_MEM_WAT, "sum", vec![w3::values::Value::I32(count)]);
        compare_three!(&format!("sum({})=={}", count, expected), r1, r2, r3);
    }
}

const POW_WAT: &str = "\
(module
  (func (export \"pow\") (param i32 i32) (result i32) (local i32)
    i32.const 1 local.set 2
    block $done
      loop $next
        local.get 1 i32.eqz br_if $done
        local.get 2 local.get 0 i32.mul local.set 2
        local.get 1 i32.const 1 i32.sub local.set 1
        br $next
      end
    end
    local.get 2))";

#[test]
fn test_power() {
    for (base, exp, expected) in [(2, 0, 1), (2, 10, 1024), (3, 5, 243)] {
        let r1 = run_wat!(w1, POW_WAT, "pow", vec![w1::values::Value::I32(base), w1::values::Value::I32(exp)]);
        let r2 = run_wat!(w2, POW_WAT, "pow", vec![w2::values::Value::I32(base), w2::values::Value::I32(exp)]);
        let r3 = run_wat!(w3, POW_WAT, "pow", vec![w3::values::Value::I32(base), w3::values::Value::I32(exp)]);
        compare_three!(&format!("pow({},{})={}", base, exp, expected), r1, r2, r3);
    }
}
