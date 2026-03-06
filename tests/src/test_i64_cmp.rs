/// Tests for i64 comparison operators via WAT, comparing w1/w2/w3.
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
    ($wat:expr, $export:expr, $label:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
    }};
}

#[test]
fn test_i64_eq_ne() {
    let wat = "(module
  (func (export \"eq_t\") (result i32) i64.const 5 i64.const 5 i64.eq)
  (func (export \"eq_f\") (result i32) i64.const 5 i64.const 3 i64.eq)
  (func (export \"ne_f\") (result i32) i64.const 5 i64.const 5 i64.ne)
  (func (export \"ne_t\") (result i32) i64.const 5 i64.const 3 i64.ne))";
    check!(wat, "eq_t", "eq(5,5)=1");
    check!(wat, "eq_f", "eq(5,3)=0");
    check!(wat, "ne_f", "ne(5,5)=0");
    check!(wat, "ne_t", "ne(5,3)=1");
}

#[test]
fn test_i64_lt_s() {
    // Use -9223372036854775807 (i64::MIN+1) to avoid WAT parser overflow on i64::MIN
    let wat = "(module
  (func (export \"a\") (result i32) i64.const -1 i64.const 0 i64.lt_s)
  (func (export \"b\") (result i32) i64.const 0 i64.const -1 i64.lt_s)
  (func (export \"c\") (result i32) i64.const -9223372036854775807 i64.const 0 i64.lt_s))";
    check!(wat, "a", "lt_s(-1,0)=1");
    check!(wat, "b", "lt_s(0,-1)=0");
    check!(wat, "c", "lt_s(MIN+1,0)=1");
}

#[test]
fn test_i64_lt_u() {
    // -1 as u64 = 0xFFFFFFFFFFFFFFFF (max), so lt_u(-1, 0) = 0
    let wat = "(module
  (func (export \"a\") (result i32) i64.const -1 i64.const 0 i64.lt_u)
  (func (export \"b\") (result i32) i64.const 0 i64.const -1 i64.lt_u)
  (func (export \"c\") (result i32) i64.const 1 i64.const 2 i64.lt_u))";
    check!(wat, "a", "lt_u(-1,0)=0");
    check!(wat, "b", "lt_u(0,-1)=1");
    check!(wat, "c", "lt_u(1,2)=1");
}

#[test]
fn test_i64_gt_s() {
    let wat = "(module
  (func (export \"a\") (result i32) i64.const 0 i64.const -1 i64.gt_s)
  (func (export \"b\") (result i32) i64.const -1 i64.const 0 i64.gt_s)
  (func (export \"c\") (result i32) i64.const 9223372036854775807 i64.const 0 i64.gt_s))";
    check!(wat, "a", "gt_s(0,-1)=1");
    check!(wat, "b", "gt_s(-1,0)=0");
    check!(wat, "c", "gt_s(MAX,0)=1");
}

#[test]
fn test_i64_gt_u() {
    // -1 as u64 = max unsigned, so gt_u(-1, 0) = 1
    let wat = "(module
  (func (export \"a\") (result i32) i64.const -1 i64.const 0 i64.gt_u)
  (func (export \"b\") (result i32) i64.const 0 i64.const -1 i64.gt_u)
  (func (export \"c\") (result i32) i64.const 2 i64.const 1 i64.gt_u))";
    check!(wat, "a", "gt_u(-1,0)=1");
    check!(wat, "b", "gt_u(0,-1)=0");
    check!(wat, "c", "gt_u(2,1)=1");
}

#[test]
fn test_i64_le_ge_s() {
    let wat = "(module
  (func (export \"le1\") (result i32) i64.const 5 i64.const 5 i64.le_s)
  (func (export \"le2\") (result i32) i64.const -1 i64.const 0 i64.le_s)
  (func (export \"le3\") (result i32) i64.const 0 i64.const -1 i64.le_s)
  (func (export \"ge1\") (result i32) i64.const 5 i64.const 5 i64.ge_s)
  (func (export \"ge2\") (result i32) i64.const 0 i64.const -1 i64.ge_s)
  (func (export \"ge3\") (result i32) i64.const -1 i64.const 0 i64.ge_s))";
    check!(wat, "le1", "le_s(5,5)=1");
    check!(wat, "le2", "le_s(-1,0)=1");
    check!(wat, "le3", "le_s(0,-1)=0");
    check!(wat, "ge1", "ge_s(5,5)=1");
    check!(wat, "ge2", "ge_s(0,-1)=1");
    check!(wat, "ge3", "ge_s(-1,0)=0");
}

#[test]
fn test_i64_le_ge_u() {
    let wat = "(module
  (func (export \"le1\") (result i32) i64.const -1 i64.const -1 i64.le_u)
  (func (export \"le2\") (result i32) i64.const 0 i64.const -1 i64.le_u)
  (func (export \"le3\") (result i32) i64.const -1 i64.const 0 i64.le_u)
  (func (export \"ge1\") (result i32) i64.const -1 i64.const -1 i64.ge_u)
  (func (export \"ge2\") (result i32) i64.const -1 i64.const 0 i64.ge_u)
  (func (export \"ge3\") (result i32) i64.const 0 i64.const -1 i64.ge_u))";
    check!(wat, "le1", "le_u(-1,-1)=1");
    check!(wat, "le2", "le_u(0,-1)=1");
    check!(wat, "le3", "le_u(-1,0)=0");
    check!(wat, "ge1", "ge_u(-1,-1)=1");
    check!(wat, "ge2", "ge_u(-1,0)=1");
    check!(wat, "ge3", "ge_u(0,-1)=0");
}

#[test]
fn test_i64_eqz_via_cmp() {
    let wat = "(module
  (func (export \"eqz0\") (result i32) i64.const 0 i64.eqz)
  (func (export \"eqz1\") (result i32) i64.const 1 i64.eqz)
  (func (export \"eqzn\") (result i32) i64.const -1 i64.eqz)
  (func (export \"eq_max\") (result i32) i64.const 9223372036854775807 i64.const 9223372036854775807 i64.eq)
  (func (export \"ne_01\") (result i32) i64.const 0 i64.const 1 i64.ne))";
    check!(wat, "eqz0", "eqz(0)=1");
    check!(wat, "eqz1", "eqz(1)=0");
    check!(wat, "eqzn", "eqz(-1)=0");
    check!(wat, "eq_max", "eq(MAX,MAX)=1");
    check!(wat, "ne_01", "ne(0,1)=1");
}
