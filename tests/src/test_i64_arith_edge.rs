/// Differential tests for i64 arithmetic edge cases via WAT programs.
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

macro_rules! run_i64_binop {
    ($cr:ident, $wat:expr, $export:expr, $a:expr, $b:expr) => {
        run_wat!($cr, $wat, $export, vec![$cr::values::Value::I64($a), $cr::values::Value::I64($b)])
    };
}

const ADD_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.add))";
const SUB_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.sub))";
const MUL_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.mul))";
const DIV_S_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.div_s))";
const DIV_U_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.div_u))";
const REM_S_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.rem_s))";
const REM_U_WAT: &str = "(module (func (export \"f\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.rem_u))";

#[test]
fn test_i64_add_sub_overflow() {
    // add(i64::MAX, 1) wraps to i64::MIN
    let r1 = run_i64_binop!(w1, ADD_WAT, "f", 9223372036854775807i64, 1);
    let r2 = run_i64_binop!(w2, ADD_WAT, "f", 9223372036854775807i64, 1);
    let r3 = run_i64_binop!(w3, ADD_WAT, "f", 9223372036854775807i64, 1);
    compare_three!("add_overflow", r1, r2, r3);
    // sub(i64::MIN+1, 2) wraps
    let r1 = run_i64_binop!(w1, SUB_WAT, "f", -9223372036854775807i64, 2);
    let r2 = run_i64_binop!(w2, SUB_WAT, "f", -9223372036854775807i64, 2);
    let r3 = run_i64_binop!(w3, SUB_WAT, "f", -9223372036854775807i64, 2);
    compare_three!("sub_overflow", r1, r2, r3);
    // add(0, 0) = 0
    let r1 = run_i64_binop!(w1, ADD_WAT, "f", 0i64, 0);
    let r2 = run_i64_binop!(w2, ADD_WAT, "f", 0i64, 0);
    let r3 = run_i64_binop!(w3, ADD_WAT, "f", 0i64, 0);
    compare_three!("add_zero", r1, r2, r3);
}

#[test]
fn test_i64_mul() {
    // mul(i64::MAX, 2) wraps
    let r1 = run_i64_binop!(w1, MUL_WAT, "f", 9223372036854775807i64, 2);
    let r2 = run_i64_binop!(w2, MUL_WAT, "f", 9223372036854775807i64, 2);
    let r3 = run_i64_binop!(w3, MUL_WAT, "f", 9223372036854775807i64, 2);
    compare_three!("mul_max_2", r1, r2, r3);
    // mul(100000, 100000) = 10000000000
    let r1 = run_i64_binop!(w1, MUL_WAT, "f", 100000i64, 100000);
    let r2 = run_i64_binop!(w2, MUL_WAT, "f", 100000i64, 100000);
    let r3 = run_i64_binop!(w3, MUL_WAT, "f", 100000i64, 100000);
    compare_three!("mul_100k", r1, r2, r3);
    // mul(-1, -1) = 1
    let r1 = run_i64_binop!(w1, MUL_WAT, "f", -1i64, -1);
    let r2 = run_i64_binop!(w2, MUL_WAT, "f", -1i64, -1);
    let r3 = run_i64_binop!(w3, MUL_WAT, "f", -1i64, -1);
    compare_three!("mul_neg1_neg1", r1, r2, r3);
}

#[test]
fn test_i64_div_s() {
    for &(a, b, label) in &[
        (7i64, 2i64, "div_s_7_2"),
        (-7, 2, "div_s_neg7_2"),
        (7, -2, "div_s_7_neg2"),
    ] {
        let r1 = run_i64_binop!(w1, DIV_S_WAT, "f", a, b);
        let r2 = run_i64_binop!(w2, DIV_S_WAT, "f", a, b);
        let r3 = run_i64_binop!(w3, DIV_S_WAT, "f", a, b);
        compare_three!(label, r1, r2, r3);
    }
}

#[test]
fn test_i64_div_u() {
    // div_u(7, 2) = 3
    let r1 = run_i64_binop!(w1, DIV_U_WAT, "f", 7i64, 2);
    let r2 = run_i64_binop!(w2, DIV_U_WAT, "f", 7i64, 2);
    let r3 = run_i64_binop!(w3, DIV_U_WAT, "f", 7i64, 2);
    compare_three!("div_u_7_2", r1, r2, r3);
    // div_u(-1, 2) = 9223372036854775807 (u64::MAX / 2)
    let r1 = run_i64_binop!(w1, DIV_U_WAT, "f", -1i64, 2);
    let r2 = run_i64_binop!(w2, DIV_U_WAT, "f", -1i64, 2);
    let r3 = run_i64_binop!(w3, DIV_U_WAT, "f", -1i64, 2);
    compare_three!("div_u_neg1_2", r1, r2, r3);
    // div_u(0, 1) = 0
    let r1 = run_i64_binop!(w1, DIV_U_WAT, "f", 0i64, 1);
    let r2 = run_i64_binop!(w2, DIV_U_WAT, "f", 0i64, 1);
    let r3 = run_i64_binop!(w3, DIV_U_WAT, "f", 0i64, 1);
    compare_three!("div_u_0_1", r1, r2, r3);
}

#[test]
fn test_i64_rem_s() {
    for &(a, b, label) in &[
        (7i64, 2i64, "rem_s_7_2"),
        (-7, 2, "rem_s_neg7_2"),
        (7, -2, "rem_s_7_neg2"),
        (-7, -2, "rem_s_neg7_neg2"),
    ] {
        let r1 = run_i64_binop!(w1, REM_S_WAT, "f", a, b);
        let r2 = run_i64_binop!(w2, REM_S_WAT, "f", a, b);
        let r3 = run_i64_binop!(w3, REM_S_WAT, "f", a, b);
        compare_three!(label, r1, r2, r3);
    }
}

#[test]
fn test_i64_rem_u() {
    // rem_u(7, 2) = 1
    let r1 = run_i64_binop!(w1, REM_U_WAT, "f", 7i64, 2);
    let r2 = run_i64_binop!(w2, REM_U_WAT, "f", 7i64, 2);
    let r3 = run_i64_binop!(w3, REM_U_WAT, "f", 7i64, 2);
    compare_three!("rem_u_7_2", r1, r2, r3);
    // rem_u(-1, 2) = 1 (u64::MAX mod 2 = 1)
    let r1 = run_i64_binop!(w1, REM_U_WAT, "f", -1i64, 2);
    let r2 = run_i64_binop!(w2, REM_U_WAT, "f", -1i64, 2);
    let r3 = run_i64_binop!(w3, REM_U_WAT, "f", -1i64, 2);
    compare_three!("rem_u_neg1_2", r1, r2, r3);
}

#[test]
fn test_i64_div_zero_trap() {
    // div_s(1, 0) traps
    let r1 = run_i64_binop!(w1, DIV_S_WAT, "f", 1i64, 0);
    let r2 = run_i64_binop!(w2, DIV_S_WAT, "f", 1i64, 0);
    let r3 = run_i64_binop!(w3, DIV_S_WAT, "f", 1i64, 0);
    compare_three!("div_s_by_zero", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err(), "div_s(1, 0) should trap");
    // div_u(1, 0) traps
    let r1 = run_i64_binop!(w1, DIV_U_WAT, "f", 1i64, 0);
    let r2 = run_i64_binop!(w2, DIV_U_WAT, "f", 1i64, 0);
    let r3 = run_i64_binop!(w3, DIV_U_WAT, "f", 1i64, 0);
    compare_three!("div_u_by_zero", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err(), "div_u(1, 0) should trap");
}

#[test]
fn test_i64_rem_zero_trap() {
    // rem_s(1, 0) traps
    let r1 = run_i64_binop!(w1, REM_S_WAT, "f", 1i64, 0);
    let r2 = run_i64_binop!(w2, REM_S_WAT, "f", 1i64, 0);
    let r3 = run_i64_binop!(w3, REM_S_WAT, "f", 1i64, 0);
    compare_three!("rem_s_by_zero", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err(), "rem_s(1, 0) should trap");
    // rem_u(1, 0) traps
    let r1 = run_i64_binop!(w1, REM_U_WAT, "f", 1i64, 0);
    let r2 = run_i64_binop!(w2, REM_U_WAT, "f", 1i64, 0);
    let r3 = run_i64_binop!(w3, REM_U_WAT, "f", 1i64, 0);
    compare_three!("rem_u_by_zero", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err(), "rem_u(1, 0) should trap");
}
