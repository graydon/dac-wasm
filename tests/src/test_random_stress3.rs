/// Randomized stress tests (batch 3) using LFSR PRNG for differential testing.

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

const BR_TABLE: &str = "(module (func (export \"f\") (param i32) (result i32) \
    (block $b4 (block $b3 (block $b2 (block $b1 (block $b0 \
      (local.get 0) (br_table $b0 $b1 $b2 $b3 $b4)) \
      (i32.const 10) (return)) \
      (i32.const 20) (return)) \
      (i32.const 30) (return)) \
      (i32.const 40) (return)) \
    (i32.const 50)))";

const I32_SHIFTS: &str = "(module \
    (func (export \"shl\")   (param i32 i32) (result i32) local.get 0 local.get 1 i32.shl) \
    (func (export \"shr_u\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.shr_u) \
    (func (export \"shr_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.shr_s))";

const I64_SHIFTS: &str = "(module \
    (func (export \"shl\")   (param i64 i64) (result i64) local.get 0 local.get 1 i64.shl) \
    (func (export \"shr_u\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.shr_u) \
    (func (export \"shr_s\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.shr_s))";

const F32_ARITH: &str = "(module \
    (func (export \"add\") (param f32 f32) (result f32) local.get 0 local.get 1 f32.add) \
    (func (export \"mul\") (param f32 f32) (result f32) local.get 0 local.get 1 f32.mul))";

const NESTED_CALLS: &str = "(module \
    (func $add (param i32 i32) (result i32) local.get 0 local.get 1 i32.add) \
    (func $double (param i32) (result i32) local.get 0 local.get 0 i32.add) \
    (func (export \"combine\") (param i32 i32) (result i32) \
      local.get 0 local.get 1 call $add call $double))";

fn build_mem_pattern_wat(pairs: &[(u32, i32)]) -> String {
    let mut s = String::from("(module (memory 1) (func (export \"f\") (result i32)");
    for &(off, val) in pairs {
        s += &format!(" (i32.const {}) (i32.const {}) (i32.store)", off, val);
    }
    // Load back and sum all stored values
    let mut first = true;
    for &(off, _) in pairs {
        s += &format!(" (i32.const {}) (i32.load)", off);
        if !first {
            s += " (i32.add)";
        }
        first = false;
    }
    s += "))";
    s
}

#[test]
fn test_random_br_table() {
    let mut rng = Lfsr64::new(0xBB01_CC02_DD03_EE04);
    for i in 0..25 {
        let idx = (rng.next() % 7) as i32; // 0..6, some out-of-range → default
        let label = format!("br_table[{i}] idx={idx}");
        let r1 = run_wat!(w1, BR_TABLE, "f", vec![w1::values::Value::I32(idx)]);
        let r2 = run_wat!(w2, BR_TABLE, "f", vec![w2::values::Value::I32(idx)]);
        let r3 = run_wat!(w3, BR_TABLE, "f", vec![w3::values::Value::I32(idx)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_i32_shifts() {
    let mut rng = Lfsr64::new(0x1111_2222_3333_4444);
    for i in 0..25 {
        let val = rng.next_i32();
        let amt = (rng.next() % 32) as i32;
        for op in &["shl", "shr_u", "shr_s"] {
            let label = format!("i32_{op}[{i}] val={val} amt={amt}");
            let r1 = run_wat!(w1, I32_SHIFTS, op, vec![w1::values::Value::I32(val), w1::values::Value::I32(amt)]);
            let r2 = run_wat!(w2, I32_SHIFTS, op, vec![w2::values::Value::I32(val), w2::values::Value::I32(amt)]);
            let r3 = run_wat!(w3, I32_SHIFTS, op, vec![w3::values::Value::I32(val), w3::values::Value::I32(amt)]);
            compare_three!(&label, r1, r2, r3);
        }
    }
}

#[test]
fn test_random_i64_shifts() {
    let mut rng = Lfsr64::new(0xAAAA_BBBB_CCCC_DDDD);
    for i in 0..25 {
        let val = rng.next_i64();
        let amt = (rng.next() % 64) as i64;
        for op in &["shl", "shr_u", "shr_s"] {
            let label = format!("i64_{op}[{i}] val={val} amt={amt}");
            let r1 = run_wat!(w1, I64_SHIFTS, op, vec![w1::values::Value::I64(val), w1::values::Value::I64(amt)]);
            let r2 = run_wat!(w2, I64_SHIFTS, op, vec![w2::values::Value::I64(val), w2::values::Value::I64(amt)]);
            let r3 = run_wat!(w3, I64_SHIFTS, op, vec![w3::values::Value::I64(val), w3::values::Value::I64(amt)]);
            compare_three!(&label, r1, r2, r3);
        }
    }
}

#[test]
fn test_random_memory_patterns() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_0000_1234);
    for i in 0..20 {
        let count = 3 + (rng.next() % 5) as usize; // 3..7 pairs
        let pairs: Vec<(u32, i32)> = (0..count)
            .map(|j| {
                let off = (j as u32) * 4; // aligned, non-overlapping
                let val = rng.next_i32();
                (off, val)
            })
            .collect();
        let wat = build_mem_pattern_wat(&pairs);
        let label = format!("mem_pat[{i}] count={count}");
        let r1 = run_wat!(w1, &wat, "f", vec![]);
        let r2 = run_wat!(w2, &wat, "f", vec![]);
        let r3 = run_wat!(w3, &wat, "f", vec![]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_f32_arith() {
    let mut rng = Lfsr64::new(0xF32F_32F3_2F32_F320);
    for i in 0..25 {
        // Mask exponent to avoid NaN/Inf: exponent bits [30:23], keep < 0xFE
        let bits_a = rng.next_u32() & 0x7E_FF_FF_FF; // clears sign, caps exponent
        let bits_b = rng.next_u32() & 0x7E_FF_FF_FF;
        let a = f32::from_bits(bits_a);
        let b = f32::from_bits(bits_b);
        for op in &["add", "mul"] {
            let label = format!("f32_{op}[{i}] a={a:e} b={b:e}");
            let r1 = run_wat!(w1, F32_ARITH, op, vec![w1::values::Value::F32(a), w1::values::Value::F32(b)]);
            let r2 = run_wat!(w2, F32_ARITH, op, vec![w2::values::Value::F32(a), w2::values::Value::F32(b)]);
            let r3 = run_wat!(w3, F32_ARITH, op, vec![w3::values::Value::F32(a), w3::values::Value::F32(b)]);
            compare_three!(&label, r1, r2, r3);
        }
    }
}

#[test]
fn test_random_nested_calls() {
    let mut rng = Lfsr64::new(0xDE_AD_BE_EF_12_34_56_78);
    for i in 0..25 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let label = format!("nested[{i}] a={a} b={b}");
        let r1 = run_wat!(w1, NESTED_CALLS, "combine", vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
        let r2 = run_wat!(w2, NESTED_CALLS, "combine", vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
        let r3 = run_wat!(w3, NESTED_CALLS, "combine", vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
        compare_three!(&label, r1, r2, r3);
    }
}
