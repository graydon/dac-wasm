/// Randomized stress tests using LFSR PRNG for differential testing across w1, w2, w3.

use crate::compare_three;
use crate::helpers::Lfsr64;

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

// (a + b) * (a - b) — difference of squares
const DIFF_SQ: &str = "(module (func (export \"f\") (param i32 i32) (result i32) \
    local.get 0 local.get 1 i32.add local.get 0 local.get 1 i32.sub i32.mul))";

// (a AND b) XOR (a OR b)
const BITWISE: &str = "(module (func (export \"f\") (param i32 i32) (result i32) \
    local.get 0 local.get 1 i32.and local.get 0 local.get 1 i32.or i32.xor))";

// a * b + a
const I64_ARITH: &str = "(module (func (export \"f\") (param i64 i64) (result i64) \
    local.get 0 local.get 1 i64.mul local.get 0 i64.add))";

// Iterative fibonacci
const FIB: &str = "(module (func (export \"fib\") (param $n i32) (result i32) \
    (local $a i32) (local $b i32) (local $i i32) (local $t i32) \
    (i32.const 0) (local.set $a) (i32.const 1) (local.set $b) (i32.const 0) (local.set $i) \
    (block $brk (loop $lp \
      (local.get $i) (local.get $n) (i32.ge_s) (br_if $brk) \
      (local.get $b) (local.set $t) \
      (local.get $a) (local.get $b) (i32.add) (local.set $b) \
      (local.get $t) (local.set $a) \
      (local.get $i) (i32.const 1) (i32.add) (local.set $i) \
      (br $lp))) \
    (local.get $a)))";

// Euclidean GCD (unsigned)
const GCD: &str = "(module (func (export \"gcd\") (param $a i32) (param $b i32) (result i32) \
    (block $brk (loop $lp \
      (local.get $b) (i32.eqz) (br_if $brk) \
      (local.get $b) \
      (local.get $a) (local.get $b) (i32.rem_u) \
      (local.set $b) (local.set $a) \
      (br $lp))) \
    (local.get $a)))";

/// Build a WAT module that stores N i32 values into linear memory then loads and sums them.
fn build_mem_wat(values: &[i32]) -> String {
    let mut s = String::from("(module (memory 1) (func (export \"f\") (result i32)");
    for (i, v) in values.iter().enumerate() {
        s += &format!(" (i32.const {}) (i32.const {}) (i32.store)", i * 4, v);
    }
    s += &format!(" (i32.const 0) (i32.load)");
    for i in 1..values.len() {
        s += &format!(" (i32.const {}) (i32.load) (i32.add)", i * 4);
    }
    s += "))";
    s
}

#[test]
fn test_random_i32_arithmetic() {
    let mut rng = Lfsr64::new(0xA1B2_C3D4_E5F6_0718);
    for i in 0..50 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let label = format!("diff_sq[{i}] a={a} b={b}");
        let r1 = run_wat!(w1, DIFF_SQ, "f", vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
        let r2 = run_wat!(w2, DIFF_SQ, "f", vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
        let r3 = run_wat!(w3, DIFF_SQ, "f", vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_i32_bitwise() {
    let mut rng = Lfsr64::new(0x1234_5678_9ABC_DEF0);
    for i in 0..50 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let label = format!("bitwise[{i}] a={a} b={b}");
        let r1 = run_wat!(w1, BITWISE, "f", vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
        let r2 = run_wat!(w2, BITWISE, "f", vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
        let r3 = run_wat!(w3, BITWISE, "f", vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_i64_arithmetic() {
    let mut rng = Lfsr64::new(0xFEDC_BA98_7654_3210);
    for i in 0..50 {
        let a = rng.next_i64();
        let b = rng.next_i64();
        let label = format!("i64_arith[{i}] a={a} b={b}");
        let r1 = run_wat!(w1, I64_ARITH, "f", vec![w1::values::Value::I64(a), w1::values::Value::I64(b)]);
        let r2 = run_wat!(w2, I64_ARITH, "f", vec![w2::values::Value::I64(a), w2::values::Value::I64(b)]);
        let r3 = run_wat!(w3, I64_ARITH, "f", vec![w3::values::Value::I64(a), w3::values::Value::I64(b)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_memory_rw() {
    let mut rng = Lfsr64::new(0x0BAD_CAFE_DEAD_BEEF);
    let values: Vec<i32> = (0..20).map(|_| rng.next_i32()).collect();
    let wat = build_mem_wat(&values);
    let label = "mem_rw_sum";
    let r1 = run_wat!(w1, &wat, "f", vec![]);
    let r2 = run_wat!(w2, &wat, "f", vec![]);
    let r3 = run_wat!(w3, &wat, "f", vec![]);
    compare_three!(label, r1, r2, r3);
}

#[test]
fn test_random_fibonacci() {
    let mut rng = Lfsr64::new(0x5555_AAAA_3333_CCCC);
    for i in 0..20 {
        let n = (rng.next() % 31) as i32; // 0..=30
        let label = format!("fib[{i}] n={n}");
        let r1 = run_wat!(w1, FIB, "fib", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, FIB, "fib", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, FIB, "fib", vec![w3::values::Value::I32(n)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_gcd() {
    let mut rng = Lfsr64::new(0x9876_5432_1FED_CBA0);
    for i in 0..30 {
        let a = ((rng.next() % 10000) + 1) as i32; // 1..=10000
        let b = ((rng.next() % 10000) + 1) as i32;
        let label = format!("gcd[{i}] a={a} b={b}");
        let r1 = run_wat!(w1, GCD, "gcd", vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
        let r2 = run_wat!(w2, GCD, "gcd", vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
        let r3 = run_wat!(w3, GCD, "gcd", vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
        compare_three!(&label, r1, r2, r3);
    }
}
