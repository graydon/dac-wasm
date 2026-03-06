/// Tests for f64 computations and complex call graphs via WAT.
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
    ($label:expr, $wat:expr, $export:expr, $expected:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![$expected], "{}", $label);
    }};
}

// 1. Dot product [1,2,3]·[4,5,6] = 32.0
const DOT_WAT: &str = "(module
  (func (export \"dot\") (result f64)
    f64.const 1.0 f64.const 4.0 f64.mul
    f64.const 2.0 f64.const 5.0 f64.mul f64.add
    f64.const 3.0 f64.const 6.0 f64.mul f64.add))";

#[test]
fn test_f64_dot_product() {
    check!("dot([1,2,3],[4,5,6])", DOT_WAT, "dot", w1::values::Value::F64(32.0));
}

// 2. Newton's method sqrt(2), 10 iterations, return as i64 bits
const NEWTON_WAT: &str = "(module
  (func (export \"sqrt2\") (result i64) (local $x f64) (local $i i32)
    f64.const 2.0 local.set $x
    i32.const 0 local.set $i
    block $done loop $iter
      local.get $i i32.const 10 i32.ge_u br_if $done
      local.get $x f64.const 2.0 local.get $x f64.div f64.add
      f64.const 0.5 f64.mul local.set $x
      local.get $i i32.const 1 i32.add local.set $i
      br $iter
    end end
    local.get $x i64.reinterpret_f64))";

#[test]
fn test_f64_newton_sqrt() {
    check!("newton_sqrt(2)", NEWTON_WAT, "sqrt2",
           w1::values::Value::I64(4609047870845172684));
}

// 3. Horner polynomial 3x³+2x²+x+5 at x=2.0 = 39.0
const POLY_WAT: &str = "(module
  (func $eval (param f64) (result f64)
    f64.const 3.0 local.get 0 f64.mul f64.const 2.0 f64.add
    local.get 0 f64.mul f64.const 1.0 f64.add
    local.get 0 f64.mul f64.const 5.0 f64.add)
  (func (export \"poly\") (result f64) f64.const 2.0 call $eval))";

#[test]
fn test_f64_polynomial() {
    check!("poly(2)", POLY_WAT, "poly", w1::values::Value::F64(39.0));
}

// 4. Recursive power: 2.0^10 = 1024.0
const POWER_WAT: &str = "(module
  (func $pow (param f64 i32) (result f64)
    local.get 1 i32.eqz
    if (result f64) f64.const 1.0
    else local.get 0
      local.get 0 local.get 1 i32.const 1 i32.sub call $pow
      f64.mul
    end)
  (func (export \"pow\") (result f64) f64.const 2.0 i32.const 10 call $pow))";

#[test]
fn test_f64_recursive_power() {
    check!("pow(2,10)", POWER_WAT, "pow", w1::values::Value::F64(1024.0));
}

// 5. Chain of 4 functions: chain(11) = ((11+1)+2+3)+4 = 21
const CHAIN_WAT: &str = "(module
  (func $f1 (param i32) (result i32) local.get 0 i32.const 1 i32.add)
  (func $f2 (param i32) (result i32) local.get 0 call $f1 i32.const 2 i32.add)
  (func $f3 (param i32) (result i32) local.get 0 call $f2 i32.const 3 i32.add)
  (func $f4 (param i32) (result i32) local.get 0 call $f3 i32.const 4 i32.add)
  (func (export \"chain\") (result i32) i32.const 11 call $f4))";

#[test]
fn test_call_chain_4_deep() {
    check!("chain(11)", CHAIN_WAT, "chain", w1::values::Value::I32(21));
}

// 6. Mutual recursion: is_even / is_odd
const MUTUAL_WAT: &str = "(module
  (func (param i32) (result i32)
    local.get 0 i32.eqz
    if (result i32) i32.const 1
    else local.get 0 i32.const 1 i32.sub call 1 end)
  (func (param i32) (result i32)
    local.get 0 i32.eqz
    if (result i32) i32.const 0
    else local.get 0 i32.const 1 i32.sub call 0 end)
  (func (export \"even10\") (result i32) i32.const 10 call 0)
  (func (export \"odd7\") (result i32) i32.const 7 call 0))";

#[test]
fn test_mutual_recursion() {
    check!("is_even(10)", MUTUAL_WAT, "even10", w1::values::Value::I32(1));
    check!("is_even(7)", MUTUAL_WAT, "odd7", w1::values::Value::I32(0));
}

// 7. Harmonic sum 1/1+1/2+...+1/100, return as i64 bits
const HARMONIC_WAT: &str = "(module
  (func (export \"harmonic\") (result i64) (local $sum f64) (local $i i32)
    f64.const 0.0 local.set $sum
    i32.const 1 local.set $i
    block $done loop $next
      local.get $i i32.const 100 i32.gt_s br_if $done
      local.get $sum f64.const 1.0 local.get $i f64.convert_i32_u f64.div
      f64.add local.set $sum
      local.get $i i32.const 1 i32.add local.set $i
      br $next
    end end
    local.get $sum i64.reinterpret_f64))";

#[test]
fn test_f64_harmonic() {
    check!("harmonic(100)", HARMONIC_WAT, "harmonic",
           w1::values::Value::I64(4617526486291255875));
}

// 8. call_indirect through table, sum 3 function results = 60
const INDIRECT_WAT: &str = "(module
  (type (func (result i32)))
  (func (result i32) i32.const 10)
  (func (result i32) i32.const 20)
  (func (result i32) i32.const 30)
  (table 3 funcref)
  (elem 0 (offset i32.const 0) 0 1 2)
  (func (export \"sum\") (result i32) (local $s i32) (local $i i32)
    i32.const 0 local.set $s
    i32.const 0 local.set $i
    block $done loop $next
      local.get $i i32.const 3 i32.ge_u br_if $done
      local.get $s local.get $i call_indirect (type 0) i32.add local.set $s
      local.get $i i32.const 1 i32.add local.set $i
      br $next
    end end
    local.get $s))";

#[test]
fn test_indirect_call_chain() {
    check!("indirect_sum", INDIRECT_WAT, "sum", w1::values::Value::I32(60));
}
