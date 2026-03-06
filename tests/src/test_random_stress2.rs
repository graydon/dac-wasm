/// Randomized stress tests (batch 2) — complex differential scenarios.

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

const COLLATZ: &str = "\
(module \
  (func (export \"collatz\") (param i32) (result i32) (local i32) \
    i32.const 0 local.set 1 \
    block $done \
      loop $next \
        local.get 0 i32.const 1 i32.le_u br_if $done \
        local.get 0 i32.const 2 i32.rem_u i32.eqz \
        if \
          local.get 0 i32.const 2 i32.div_u local.set 0 \
        else \
          local.get 0 i32.const 3 i32.mul i32.const 1 i32.add local.set 0 \
        end \
        local.get 1 i32.const 1 i32.add local.set 1 \
        br $next \
      end \
    end \
    local.get 1))";

const CMP5: &str = "(module \
  (func (export \"lt_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.lt_s) \
  (func (export \"lt_u\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.lt_u) \
  (func (export \"gt_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.gt_s) \
  (func (export \"gt_u\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.gt_u) \
  (func (export \"eq\")   (param i32 i32) (result i32) local.get 0 local.get 1 i32.eq))";

const DIVREM: &str = "(module \
  (func (export \"div_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.div_s) \
  (func (export \"rem_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.rem_s))";

const COMPUTE_F64: &str = "(module (func (export \"compute\") (param i32) (result f64) \
    local.get 0 f64.convert_i32_s \
    local.get 0 f64.convert_i32_s f64.mul \
    local.get 0 f64.convert_i32_s f64.add \
    f64.const 1 f64.sub))";

const SELECT_WAT: &str = "(module (func (export \"sel\") (param i32 i32 i32) (result i32) \
    local.get 0 local.get 1 local.get 2 select))";

fn build_bubble_sort_wat(n: usize) -> String {
    let mut s = String::from("(module (memory 1) ");
    // store(idx, val): stores an i32 at offset idx*4
    s += "(func (export \"store\") (param i32 i32) local.get 0 i32.const 4 i32.mul local.get 1 i32.store) ";
    // load(idx): loads an i32 from offset idx*4
    s += "(func (export \"load\") (param i32) (result i32) local.get 0 i32.const 4 i32.mul i32.load) ";
    // sort(): bubble sort n elements
    s += &format!("(func (export \"sort\") (local $i i32) (local $j i32) (local $a i32) (local $b i32) \
        i32.const 0 local.set $i \
        block $od (loop $ol local.get $i i32.const {} i32.ge_u br_if $od \
        i32.const 0 local.set $j \
        block $id (loop $il local.get $j i32.const {} i32.ge_u br_if $id \
        local.get $j i32.const 4 i32.mul i32.load local.set $a \
        local.get $j i32.const 1 i32.add i32.const 4 i32.mul i32.load local.set $b \
        local.get $a local.get $b i32.gt_s if \
          local.get $j i32.const 4 i32.mul local.get $b i32.store \
          local.get $j i32.const 1 i32.add i32.const 4 i32.mul local.get $a i32.store end \
        local.get $j i32.const 1 i32.add local.set $j br $il) end \
        local.get $i i32.const 1 i32.add local.set $i br $ol) end))", n, n - 1);
    s += ")";
    s
}

#[test]
fn test_random_collatz() {
    let mut rng = Lfsr64::new(0xC011_A7C0_DEAD_1234);
    for i in 0..30 {
        let n = ((rng.next() & 0x3FFF) % 10000 + 1) as i32;
        let label = format!("collatz[{i}] n={n}");
        let r1 = run_wat!(w1, COLLATZ, "collatz", vec![w1::values::Value::I32(n)]);
        let r2 = run_wat!(w2, COLLATZ, "collatz", vec![w2::values::Value::I32(n)]);
        let r3 = run_wat!(w3, COLLATZ, "collatz", vec![w3::values::Value::I32(n)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_i32_comparisons() {
    let mut rng = Lfsr64::new(0xCCCC_DDDD_EEEE_1111);
    for i in 0..50 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        for op in ["lt_s", "lt_u", "gt_s", "gt_u", "eq"] {
            let label = format!("cmp[{i}] {op}({a},{b})");
            let r1 = run_wat!(w1, CMP5, op, vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
            let r2 = run_wat!(w2, CMP5, op, vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
            let r3 = run_wat!(w3, CMP5, op, vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
            compare_three!(&label, r1, r2, r3);
        }
    }
}

#[test]
fn test_random_i32_div_rem() {
    let mut rng = Lfsr64::new(0xD1D2_D3D4_D5D6_D7D8);
    let mut count = 0;
    while count < 40 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        if b == 0 || (a == i32::MIN && b == -1) { continue; }
        for op in ["div_s", "rem_s"] {
            let label = format!("divrem[{count}] {op}({a},{b})");
            let r1 = run_wat!(w1, DIVREM, op, vec![w1::values::Value::I32(a), w1::values::Value::I32(b)]);
            let r2 = run_wat!(w2, DIVREM, op, vec![w2::values::Value::I32(a), w2::values::Value::I32(b)]);
            let r3 = run_wat!(w3, DIVREM, op, vec![w3::values::Value::I32(a), w3::values::Value::I32(b)]);
            compare_three!(&label, r1, r2, r3);
        }
        count += 1;
    }
}

#[test]
fn test_random_f64_arithmetic() {
    let mut rng = Lfsr64::new(0xF64F_64F6_4F64_F640);
    for i in 0..30 {
        let x = (rng.next() % 20001) as i32 - 10000; // -10000..10000
        let label = format!("f64_arith[{i}] x={x}");
        let r1 = run_wat!(w1, COMPUTE_F64, "compute", vec![w1::values::Value::I32(x)]);
        let r2 = run_wat!(w2, COMPUTE_F64, "compute", vec![w2::values::Value::I32(x)]);
        let r3 = run_wat!(w3, COMPUTE_F64, "compute", vec![w3::values::Value::I32(x)]);
        compare_three!(&label, r1, r2, r3);
    }
}

#[test]
fn test_random_memory_bubble_sort() {
    let mut rng = Lfsr64::new(0xB0BB_1E50_DEAD_BEEF);
    let n = 10;
    let wat = build_bubble_sort_wat(n);
    let vals: Vec<i32> = (0..n).map(|_| rng.next_i32()).collect();

    macro_rules! do_sort {
        ($cr:ident) => {{
            let module = $cr::wat_parse_module::parse_wat(&wat).unwrap();
            let store = $cr::store::Store::new();
            let mut vm = $cr::exec::Vm::new(store, vec![]);
            vm.add_module("test", &module).unwrap();
            for (idx, &v) in vals.iter().enumerate() {
                let (_, si) = vm.modules[0].find_export("store").unwrap();
                let sa = vm.modules[0].func_addr(si).unwrap();
                vm.invoke(sa, vec![$cr::values::Value::I32(idx as i32), $cr::values::Value::I32(v)]).unwrap();
            }
            let (_, si) = vm.modules[0].find_export("sort").unwrap();
            let sa = vm.modules[0].func_addr(si).unwrap();
            vm.invoke(sa, vec![]).unwrap();
            let mut out = vec![];
            for idx in 0..n {
                let (_, li) = vm.modules[0].find_export("load").unwrap();
                let la = vm.modules[0].func_addr(li).unwrap();
                out.push(format!("{:?}", vm.invoke(la, vec![$cr::values::Value::I32(idx as i32)])));
            }
            out
        }};
    }
    let r1 = do_sort!(w1);
    let r2 = do_sort!(w2);
    let r3 = do_sort!(w3);
    assert_eq!(r1, r2, "bubble_sort: w1 vs w2");
    assert_eq!(r2, r3, "bubble_sort: w2 vs w3");
}

#[test]
fn test_random_select() {
    let mut rng = Lfsr64::new(0x5E1E_C7AA_BB00_CC11);
    for i in 0..40 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let c = (rng.next() & 3) as i32; // 0..3 — includes 0 and non-zero
        let label = format!("select[{i}] a={a} b={b} c={c}");
        let r1 = run_wat!(w1, SELECT_WAT, "sel", vec![w1::values::Value::I32(a), w1::values::Value::I32(b), w1::values::Value::I32(c)]);
        let r2 = run_wat!(w2, SELECT_WAT, "sel", vec![w2::values::Value::I32(a), w2::values::Value::I32(b), w2::values::Value::I32(c)]);
        let r3 = run_wat!(w3, SELECT_WAT, "sel", vec![w3::values::Value::I32(a), w3::values::Value::I32(b), w3::values::Value::I32(c)]);
        compare_three!(&label, r1, r2, r3);
    }
}
