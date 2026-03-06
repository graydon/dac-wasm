/// Differential tests for complex stack-based expressions and nested computations via WAT.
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

const DEEP_EXPR_WAT: &str = r#"(module
  (func (export "calc") (param i32 i32 i32 i32) (result i32)
    local.get 0 local.get 1 i32.add
    local.get 2 local.get 3 i32.sub
    i32.mul
    local.get 0 i32.const 1 i32.add
    i32.div_s)
)"#;

const NESTED_CALLS_WAT: &str = r#"(module
  (func $add (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)
  (func $mul (param i32 i32) (result i32) local.get 0 local.get 1 i32.mul)
  (func (export "compute") (param i32) (result i32)
    local.get 0 i32.const 1 call $add
    local.get 0 i32.const 2 call $add
    call $mul)
)"#;

const COND_EXPR_WAT: &str = r#"(module
  (func (export "max_plus_min") (param i32 i32) (result i32)
    (if (result i32) (i32.gt_s (local.get 0) (local.get 1))
      (then (local.get 0)) (else (local.get 1)))
    (if (result i32) (i32.lt_s (local.get 0) (local.get 1))
      (then (local.get 0)) (else (local.get 1)))
    i32.add)
)"#;

const SUM8_WAT: &str = r#"(module
  (func (export "sum8") (result i32)
    i32.const 1 i32.const 2 i32.add
    i32.const 3 i32.add i32.const 4 i32.add
    i32.const 5 i32.add i32.const 6 i32.add
    i32.const 7 i32.add i32.const 8 i32.add)
)"#;

const CONV_CHAIN_WAT: &str = r#"(module
  (func (export "chain") (param i32) (result i64)
    local.get 0 f64.convert_i32_s f64.const 2.5 f64.mul i64.trunc_f64_s)
)"#;

const BOOL_OPS_WAT: &str = r#"(module
  (func (export "in_range") (param i32) (result i32)
    local.get 0 i32.const 0 i32.gt_s
    local.get 0 i32.const 100 i32.lt_s
    i32.and)
)"#;

const BITFIELD_WAT: &str = r#"(module
  (func (export "extract") (param i32) (result i32)
    local.get 0 i32.const 4 i32.shr_u i32.const 15 i32.and)
)"#;

const SWAP_WAT: &str = r#"(module
  (func (export "swap_sum") (param i32 i32) (result i32) (local i32 i32)
    local.get 0 local.get 1 i32.xor local.set 0
    local.get 1 local.get 0 i32.xor local.set 1
    local.get 0 local.get 1 i32.xor local.set 0
    local.get 0 i32.const 10 i32.mul local.get 1 i32.add)
)"#;

#[test]
fn test_deep_expression() {
    // ((10+20)*(40-10))/(10+1) = (30*30)/11 = 900/11 = 81
    macro_rules! run { ($cr:ident) => { run_wat!($cr, DEEP_EXPR_WAT, "calc",
        vec![$cr::values::Value::I32(10), $cr::values::Value::I32(20),
             $cr::values::Value::I32(40), $cr::values::Value::I32(10)]) }; }
    let (r1, r2, r3) = (run!(w1), run!(w2), run!(w3));
    compare_three!("deep_expression", r1, r2, r3);
}

#[test]
fn test_nested_calls() {
    // compute(3) = mul(add(3,1), add(3,2)) = 4*5 = 20
    macro_rules! run { ($cr:ident) => { run_wat!($cr, NESTED_CALLS_WAT, "compute",
        vec![$cr::values::Value::I32(3)]) }; }
    let (r1, r2, r3) = (run!(w1), run!(w2), run!(w3));
    compare_three!("nested_calls", r1, r2, r3);
}

#[test]
fn test_conditional_expression() {
    // max(7,3)+min(7,3) = 7+3 = 10
    macro_rules! run { ($cr:ident) => { run_wat!($cr, COND_EXPR_WAT, "max_plus_min",
        vec![$cr::values::Value::I32(7), $cr::values::Value::I32(3)]) }; }
    let (r1, r2, r3) = (run!(w1), run!(w2), run!(w3));
    compare_three!("conditional_expression", r1, r2, r3);
}

#[test]
fn test_stack_depth() {
    // 1+2+3+4+5+6+7+8 = 36
    macro_rules! run { ($cr:ident) => { run_wat!($cr, SUM8_WAT, "sum8", vec![]) }; }
    let (r1, r2, r3) = (run!(w1), run!(w2), run!(w3));
    compare_three!("stack_depth", r1, r2, r3);
}

#[test]
fn test_mixed_type_conversion_chain() {
    // chain(10) = i64(f64(10)*2.5) = 25
    macro_rules! run { ($cr:ident) => { run_wat!($cr, CONV_CHAIN_WAT, "chain",
        vec![$cr::values::Value::I32(10)]) }; }
    let (r1, r2, r3) = (run!(w1), run!(w2), run!(w3));
    compare_three!("conv_chain", r1, r2, r3);
}

#[test]
fn test_boolean_ops() {
    macro_rules! run { ($cr:ident, $v:expr) => { run_wat!($cr, BOOL_OPS_WAT, "in_range",
        vec![$cr::values::Value::I32($v)]) }; }
    for &(v, label) in &[(50, "50"), (0, "0"), (100, "100"), (-1, "-1"), (99, "99")] {
        let (r1, r2, r3) = (run!(w1, v), run!(w2, v), run!(w3, v));
        compare_three!(&format!("in_range({})", label), r1, r2, r3);
    }
}

#[test]
fn test_bitfield_extract() {
    macro_rules! run { ($cr:ident, $v:expr) => { run_wat!($cr, BITFIELD_WAT, "extract",
        vec![$cr::values::Value::I32($v)]) }; }
    // extract(0xFF)=15, extract(0x12345678)=7
    for &(v, label) in &[(0xFF_i32, "0xFF"), (0x12345678_i32, "0x12345678")] {
        let (r1, r2, r3) = (run!(w1, v), run!(w2, v), run!(w3, v));
        compare_three!(&format!("extract({})", label), r1, r2, r3);
    }
}

#[test]
fn test_swap_without_temp() {
    macro_rules! run { ($cr:ident, $a:expr, $b:expr) => { run_wat!($cr, SWAP_WAT, "swap_sum",
        vec![$cr::values::Value::I32($a), $cr::values::Value::I32($b)]) }; }
    // swap_sum(3,5) = 5*10+3 = 53
    let (r1, r2, r3) = (run!(w1, 3, 5), run!(w2, 3, 5), run!(w3, 3, 5));
    compare_three!("swap(3,5)", r1, r2, r3);
    // swap_sum(7,2) = 2*10+7 = 27
    let (r1, r2, r3) = (run!(w1, 7, 2), run!(w2, 7, 2), run!(w3, 7, 2));
    compare_three!("swap(7,2)", r1, r2, r3);
}
