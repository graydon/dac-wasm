/// End-to-end tests: more algorithms stress-testing the interpreters.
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

const MIN_ARRAY_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\64\\00\\00\\00\\32\\00\\00\\00\\4b\\00\\00\\00\\19\\00\\00\\00\\3c\\00\\00\\00\")
  (func (export \"min\") (result i32) (local i32 i32 i32)
    i32.const 0 i32.load local.set 0
    i32.const 1 local.set 1
    block $done
      loop $next
        local.get 1 i32.const 5 i32.ge_u br_if $done
        local.get 1 i32.const 4 i32.mul i32.load local.set 2
        local.get 2 local.get 0 i32.lt_s
        if local.get 2 local.set 0 end
        local.get 1 i32.const 1 i32.add local.set 1
        br $next
      end
    end
    local.get 0))";

#[test]
fn test_min_of_array() {
    let r1 = run_wat!(w1, MIN_ARRAY_WAT, "min", vec![]);
    let r2 = run_wat!(w2, MIN_ARRAY_WAT, "min", vec![]);
    let r3 = run_wat!(w3, MIN_ARRAY_WAT, "min", vec![]);
    compare_three!("min_of_array==25", r1, r2, r3);
}

const COUNT_BITS_WAT: &str = "\
(module
  (func (export \"count_bits\") (param i32) (result i32) (local i32)
    i32.const 0 local.set 1
    block $done
      loop $next
        local.get 0 i32.eqz br_if $done
        local.get 1 local.get 0 i32.const 1 i32.and i32.add local.set 1
        local.get 0 i32.const 1 i32.shr_u local.set 0
        br $next
      end
    end
    local.get 1))";

#[test]
fn test_count_bits_loop() {
    for (n, expected) in [(0xFF, 8), (0, 0), (-1i32, 32)] {
        let r1 = run_wat!(w1, COUNT_BITS_WAT, "count_bits", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, COUNT_BITS_WAT, "count_bits", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, COUNT_BITS_WAT, "count_bits", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("count_bits({})={}", n, expected), r1, r2, r3);
    }
}

const ISQRT_WAT: &str = "\
(module
  (func (export \"isqrt\") (param i32) (result i32) (local i32)
    local.get 0 i32.eqz
    if i32.const 0 return end
    local.get 0 local.set 1
    block $done
      loop $next
        local.get 1 local.get 0 local.get 1 i32.div_u i32.add i32.const 2 i32.div_u
        local.get 1 i32.ge_u br_if $done
        local.get 1 local.get 0 local.get 1 i32.div_u i32.add i32.const 2 i32.div_u
        local.set 1
        br $next
      end
    end
    local.get 1 local.get 1 i32.mul local.get 0 i32.gt_u
    if local.get 1 i32.const 1 i32.sub return end
    local.get 1))";

#[test]
fn test_integer_sqrt() {
    for (n, expected) in [(0, 0), (1, 1), (4, 2), (100, 10), (99, 9)] {
        let r1 = run_wat!(w1, ISQRT_WAT, "isqrt", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, ISQRT_WAT, "isqrt", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, ISQRT_WAT, "isqrt", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("isqrt({})={}", n, expected), r1, r2, r3);
    }
}

const MEMCPY_WAT: &str = "\
(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\0a\\00\\00\\00\\14\\00\\00\\00\\1e\\00\\00\\00\\28\\00\\00\\00\")
  (func (export \"copy\") (param i32 i32 i32) (local i32)
    i32.const 0 local.set 3
    block $done
      loop $next
        local.get 3 local.get 2 i32.ge_u br_if $done
        local.get 1 local.get 3 i32.add
        local.get 0 local.get 3 i32.add i32.load8_u
        i32.store8
        local.get 3 i32.const 1 i32.add local.set 3
        br $next
      end
    end)
  (func (export \"read\") (param i32) (result i32)
    local.get 0 i32.load))";

macro_rules! run_memcpy {
    ($cr:ident, $addr:expr) => {{
        let module = $cr::wat_parse_module::parse_wat(MEMCPY_WAT).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let (ca, ra) = {
            let mi = &vm.modules[0];
            let (_, ci) = mi.find_export("copy").unwrap();
            let ca = mi.func_addr(ci).unwrap();
            let (_, ri) = mi.find_export("read").unwrap();
            let ra = mi.func_addr(ri).unwrap();
            (ca, ra)
        };
        vm.invoke(ca, vec![$cr::values::Value::I32(0), $cr::values::Value::I32(100), $cr::values::Value::I32(16)]).unwrap();
        vm.invoke(ra, vec![$cr::values::Value::I32($addr)])
    }};
}

#[test]
fn test_memcpy() {
    for (addr, expected, label) in [(100, 10, "first"), (104, 20, "second")] {
        let r1 = run_memcpy!(w1, addr);
        let r2 = run_memcpy!(w2, addr);
        let r3 = run_memcpy!(w3, addr);
        compare_three!(&format!("memcpy_{}=={}", label, expected), r1, r2, r3);
    }
}

const ABS_DIFF_WAT: &str = "\
(module
  (func (export \"abs_diff\") (param f64 f64) (result f64)
    local.get 0 local.get 1 f64.sub f64.abs))";

#[test]
fn test_abs_f64() {
    for (a, b, expected) in [(3.0, 5.0, 2.0), (5.0, 3.0, 2.0), (5.0, 5.0, 0.0)] {
        let r1 = run_wat!(w1, ABS_DIFF_WAT, "abs_diff", vec![w1::values::Value::F64(a), w1::values::Value::F64(b)]);
        let r2 = run_wat!(w2, ABS_DIFF_WAT, "abs_diff", vec![w2::values::Value::F64(a), w2::values::Value::F64(b)]);
        let r3 = run_wat!(w3, ABS_DIFF_WAT, "abs_diff", vec![w3::values::Value::F64(a), w3::values::Value::F64(b)]);
        compare_three!(&format!("abs_diff({},{})={}", a, b, expected), r1, r2, r3);
    }
}

const HANOI_WAT: &str = "\
(module
  (func (export \"hanoi\") (param i32) (result i32) (local i32 i32)
    i32.const 1 local.set 1
    i32.const 0 local.set 2
    block $done
      loop $next
        local.get 2 local.get 0 i32.ge_u br_if $done
        local.get 1 i32.const 2 i32.mul local.set 1
        local.get 2 i32.const 1 i32.add local.set 2
        br $next
      end
    end
    local.get 1 i32.const 1 i32.sub))";

#[test]
fn test_tower_of_hanoi_count() {
    for (n, expected) in [(1, 1), (3, 7), (10, 1023)] {
        let r1 = run_wat!(w1, HANOI_WAT, "hanoi", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, HANOI_WAT, "hanoi", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, HANOI_WAT, "hanoi", vec![w3::values::Value::I32(n)]);
        compare_three!(&format!("hanoi({})={}", n, expected), r1, r2, r3);
    }
}
