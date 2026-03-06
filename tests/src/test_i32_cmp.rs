/// Tests for i32 comparison operators via WAT, comparing w1/w2/w3.
/// Signed vs unsigned comparisons can have subtle bugs with negative numbers.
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
fn test_i32_eq_ne() {
    let wat = "(module
  (func (export \"eq_t\") (result i32) i32.const 5 i32.const 5 i32.eq)
  (func (export \"eq_f\") (result i32) i32.const 5 i32.const 3 i32.eq)
  (func (export \"ne_f\") (result i32) i32.const 5 i32.const 5 i32.ne)
  (func (export \"ne_t\") (result i32) i32.const 5 i32.const 3 i32.ne))";
    check!(wat, "eq_t", "eq(5,5)=1");
    check!(wat, "eq_f", "eq(5,3)=0");
    check!(wat, "ne_f", "ne(5,5)=0");
    check!(wat, "ne_t", "ne(5,3)=1");
}

#[test]
fn test_i32_lt_s() {
    let wat = "(module
  (func (export \"a\") (result i32) i32.const -1 i32.const 0 i32.lt_s)
  (func (export \"b\") (result i32) i32.const 0 i32.const -1 i32.lt_s)
  (func (export \"c\") (result i32) i32.const -1 i32.const -2 i32.lt_s)
  (func (export \"d\") (result i32) i32.const -2147483648 i32.const 0 i32.lt_s))";
    check!(wat, "a", "lt_s(-1,0)=1");
    check!(wat, "b", "lt_s(0,-1)=0");
    check!(wat, "c", "lt_s(-1,-2)=0");
    check!(wat, "d", "lt_s(MIN,0)=1");
}

#[test]
fn test_i32_lt_u() {
    // -1 as u32 = 0xFFFFFFFF, so lt_u(-1, 0) = 0
    let wat = "(module
  (func (export \"a\") (result i32) i32.const -1 i32.const 0 i32.lt_u)
  (func (export \"b\") (result i32) i32.const 0 i32.const -1 i32.lt_u)
  (func (export \"c\") (result i32) i32.const 1 i32.const 2 i32.lt_u))";
    check!(wat, "a", "lt_u(-1,0)=0");
    check!(wat, "b", "lt_u(0,-1)=1");
    check!(wat, "c", "lt_u(1,2)=1");
}

#[test]
fn test_i32_gt_s() {
    let wat = "(module
  (func (export \"a\") (result i32) i32.const 0 i32.const -1 i32.gt_s)
  (func (export \"b\") (result i32) i32.const -1 i32.const 0 i32.gt_s)
  (func (export \"c\") (result i32) i32.const 2147483647 i32.const -2147483648 i32.gt_s))";
    check!(wat, "a", "gt_s(0,-1)=1");
    check!(wat, "b", "gt_s(-1,0)=0");
    check!(wat, "c", "gt_s(MAX,MIN)=1");
}

#[test]
fn test_i32_gt_u() {
    // -1 as u32 = max unsigned, so gt_u(-1, 0) = 1
    let wat = "(module
  (func (export \"a\") (result i32) i32.const -1 i32.const 0 i32.gt_u)
  (func (export \"b\") (result i32) i32.const 0 i32.const -1 i32.gt_u)
  (func (export \"c\") (result i32) i32.const 2 i32.const 1 i32.gt_u))";
    check!(wat, "a", "gt_u(-1,0)=1");
    check!(wat, "b", "gt_u(0,-1)=0");
    check!(wat, "c", "gt_u(2,1)=1");
}

#[test]
fn test_i32_le_ge_s() {
    let wat = "(module
  (func (export \"le1\") (result i32) i32.const 5 i32.const 5 i32.le_s)
  (func (export \"le2\") (result i32) i32.const -1 i32.const 0 i32.le_s)
  (func (export \"le3\") (result i32) i32.const 0 i32.const -1 i32.le_s)
  (func (export \"ge1\") (result i32) i32.const 5 i32.const 5 i32.ge_s)
  (func (export \"ge2\") (result i32) i32.const 0 i32.const -1 i32.ge_s)
  (func (export \"ge3\") (result i32) i32.const -1 i32.const 0 i32.ge_s))";
    check!(wat, "le1", "le_s(5,5)=1");
    check!(wat, "le2", "le_s(-1,0)=1");
    check!(wat, "le3", "le_s(0,-1)=0");
    check!(wat, "ge1", "ge_s(5,5)=1");
    check!(wat, "ge2", "ge_s(0,-1)=1");
    check!(wat, "ge3", "ge_s(-1,0)=0");
}

#[test]
fn test_i32_le_ge_u() {
    let wat = "(module
  (func (export \"le1\") (result i32) i32.const -1 i32.const -1 i32.le_u)
  (func (export \"le2\") (result i32) i32.const 0 i32.const -1 i32.le_u)
  (func (export \"le3\") (result i32) i32.const -1 i32.const 0 i32.le_u)
  (func (export \"ge1\") (result i32) i32.const -1 i32.const -1 i32.ge_u)
  (func (export \"ge2\") (result i32) i32.const -1 i32.const 0 i32.ge_u)
  (func (export \"ge3\") (result i32) i32.const 0 i32.const -1 i32.ge_u))";
    check!(wat, "le1", "le_u(-1,-1)=1");
    check!(wat, "le2", "le_u(0,-1)=1");
    check!(wat, "le3", "le_u(-1,0)=0");
    check!(wat, "ge1", "ge_u(-1,-1)=1");
    check!(wat, "ge2", "ge_u(-1,0)=1");
    check!(wat, "ge3", "ge_u(0,-1)=0");
}

#[test]
fn test_i32_eqz() {
    let wat = "(module
  (func (export \"a\") (result i32) i32.const 0 i32.eqz)
  (func (export \"b\") (result i32) i32.const 1 i32.eqz)
  (func (export \"c\") (result i32) i32.const -1 i32.eqz)
  (func (export \"d\") (result i32) i32.const -2147483648 i32.eqz))";
    check!(wat, "a", "eqz(0)=1");
    check!(wat, "b", "eqz(1)=0");
    check!(wat, "c", "eqz(-1)=0");
    check!(wat, "d", "eqz(MIN)=0");
}
