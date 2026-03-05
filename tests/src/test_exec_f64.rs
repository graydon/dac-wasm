use crate::helpers::Lfsr64;
use crate::compare_three;

macro_rules! run_vm {
    ($crate_name:ident, $params:expr, $results:expr, $code:expr, $args:expr) => {{
        use $crate_name::exec::Vm;
        use $crate_name::func_instance::FuncInstance;
        use $crate_name::module_instance::ModuleInstance;
        use $crate_name::store::Store;
        use $crate_name::types::FuncType;
        let ft = FuncType { params: $params, results: $results };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local { type_idx: 0, module_idx: 0, code: $code, locals: vec![] });
        let mi = ModuleInstance::new(vec![ft]);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, $args)
    }};
}

macro_rules! f64_bits {
    ($cn:ident, $res:expr) => {
        match &$res {
            Ok(vals) if vals.len() == 1 => match &vals[0] {
                $cn::values::Value::F64(f) => Ok(f.to_bits()),
                other => Err(format!("{:?}", other)),
            },
            Ok(vals) => Err(format!("len={}", vals.len())),
            Err(e) => Err(format!("{:?}", e)),
        }
    };
}

macro_rules! compare_f64 {
    ($label:expr, $r1:expr, $r2:expr, $r3:expr) => {{
        let b1: Result<u64, String> = $r1;
        let b2: Result<u64, String> = $r2;
        let b3: Result<u64, String> = $r3;
        assert!(b1 == b2 && b2 == b3,
            "{}: w1={:?}, w2={:?}, w3={:?}", $label, b1, b2, b3);
    }};
}

macro_rules! test_f64_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64],
            vec![w1::instruction::Instruction::F64Const($a), w1::instruction::Instruction::F64Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64],
            vec![w2::instruction::Instruction::F64Const($a), w2::instruction::Instruction::F64Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64],
            vec![w3::instruction::Instruction::F64Const($a), w3::instruction::Instruction::F64Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_f64!($label, f64_bits!(w1, r1), f64_bits!(w2, r2), f64_bits!(w3, r3));
    }};
}

macro_rules! test_f64_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64],
            vec![w1::instruction::Instruction::F64Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64],
            vec![w2::instruction::Instruction::F64Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64],
            vec![w3::instruction::Instruction::F64Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_f64!($label, f64_bits!(w1, r1), f64_bits!(w2, r2), f64_bits!(w3, r3));
    }};
}

macro_rules! test_f64_cmpop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::F64Const($a), w1::instruction::Instruction::F64Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::F64Const($a), w2::instruction::Instruction::F64Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::F64Const($a), w3::instruction::Instruction::F64Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

const NAN: f64 = f64::NAN;
const INF: f64 = f64::INFINITY;
const NEG_INF: f64 = f64::NEG_INFINITY;
const NEG_ZERO: f64 = -0.0_f64;

#[test]
fn test_f64_arithmetic() {
    test_f64_binop!("add", F64Add, 1.5, 2.5);
    test_f64_binop!("add_inf", F64Add, INF, 1.0);
    test_f64_binop!("add_nan", F64Add, NAN, 1.0);
    test_f64_binop!("add_inf_neginf", F64Add, INF, NEG_INF);
    test_f64_binop!("sub", F64Sub, 10.0, 3.5);
    test_f64_binop!("sub_inf_inf", F64Sub, INF, INF);
    test_f64_binop!("mul", F64Mul, 6.0, 7.5);
    test_f64_binop!("mul_inf_zero", F64Mul, INF, 0.0);
    test_f64_binop!("div", F64Div, 10.0, 3.0);
    test_f64_binop!("div_by_zero", F64Div, 1.0, 0.0);
    test_f64_binop!("div_zero_zero", F64Div, 0.0, 0.0);
    test_f64_binop!("div_inf_inf", F64Div, INF, INF);
}

#[test]
fn test_f64_unary_sign() {
    test_f64_unop!("abs_pos", F64Abs, 3.5);
    test_f64_unop!("abs_neg", F64Abs, -3.5);
    test_f64_unop!("abs_neg_zero", F64Abs, NEG_ZERO);
    test_f64_unop!("neg_pos", F64Neg, 3.5);
    test_f64_unop!("neg_neg", F64Neg, -3.5);
    test_f64_unop!("neg_zero", F64Neg, 0.0);
    test_f64_unop!("neg_neg_zero", F64Neg, NEG_ZERO);
}

#[test]
fn test_f64_rounding() {
    test_f64_unop!("ceil", F64Ceil, 2.3);
    test_f64_unop!("ceil_neg", F64Ceil, -2.3);
    test_f64_unop!("floor", F64Floor, 2.7);
    test_f64_unop!("floor_neg", F64Floor, -2.7);
    test_f64_unop!("trunc_pos", F64Trunc, 2.7);
    test_f64_unop!("trunc_neg", F64Trunc, -2.7);
    test_f64_unop!("nearest_half_even", F64Nearest, 2.5);
    test_f64_unop!("nearest_half_odd", F64Nearest, 3.5);
    test_f64_unop!("nearest_below", F64Nearest, 2.3);
}

#[test]
fn test_f64_sqrt() {
    test_f64_unop!("sqrt_4", F64Sqrt, 4.0);
    test_f64_unop!("sqrt_2", F64Sqrt, 2.0);
    test_f64_unop!("sqrt_neg", F64Sqrt, -1.0);
    test_f64_unop!("sqrt_inf", F64Sqrt, INF);
    test_f64_unop!("sqrt_zero", F64Sqrt, 0.0);
}

#[test]
fn test_f64_min_max() {
    test_f64_binop!("min", F64Min, 1.0, 2.0);
    test_f64_binop!("min_neg", F64Min, -1.0, -2.0);
    test_f64_binop!("min_nan_l", F64Min, NAN, 1.0);
    test_f64_binop!("min_nan_r", F64Min, 1.0, NAN);
    test_f64_binop!("min_zeros", F64Min, 0.0, NEG_ZERO);
    test_f64_binop!("min_zeros_rev", F64Min, NEG_ZERO, 0.0);
    test_f64_binop!("max", F64Max, 1.0, 2.0);
    test_f64_binop!("max_neg", F64Max, -1.0, -2.0);
    test_f64_binop!("max_nan_l", F64Max, NAN, 1.0);
    test_f64_binop!("max_nan_r", F64Max, 1.0, NAN);
    test_f64_binop!("max_zeros", F64Max, 0.0, NEG_ZERO);
    test_f64_binop!("max_zeros_rev", F64Max, NEG_ZERO, 0.0);
}

#[test]
fn test_f64_copysign() {
    test_f64_binop!("copysign_pp", F64Copysign, 1.0, 2.0);
    test_f64_binop!("copysign_pn", F64Copysign, 1.0, -2.0);
    test_f64_binop!("copysign_np", F64Copysign, -1.0, 2.0);
    test_f64_binop!("copysign_nn", F64Copysign, -1.0, -2.0);
    test_f64_binop!("copysign_zero_neg", F64Copysign, 0.0, NEG_ZERO);
}

#[test]
fn test_f64_compare() {
    test_f64_cmpop!("eq_t", F64Eq, 1.0, 1.0);
    test_f64_cmpop!("eq_f", F64Eq, 1.0, 2.0);
    test_f64_cmpop!("eq_nan", F64Eq, NAN, NAN);
    test_f64_cmpop!("eq_nan_val", F64Eq, NAN, 1.0);
    test_f64_cmpop!("ne_t", F64Ne, 1.0, 2.0);
    test_f64_cmpop!("ne_f", F64Ne, 1.0, 1.0);
    test_f64_cmpop!("ne_nan", F64Ne, NAN, NAN);
    test_f64_cmpop!("ne_nan_val", F64Ne, NAN, 1.0);
    test_f64_cmpop!("lt_t", F64Lt, 1.0, 2.0);
    test_f64_cmpop!("lt_f", F64Lt, 2.0, 1.0);
    test_f64_cmpop!("lt_eq", F64Lt, 1.0, 1.0);
    test_f64_cmpop!("lt_nan", F64Lt, NAN, 1.0);
    test_f64_cmpop!("gt_t", F64Gt, 2.0, 1.0);
    test_f64_cmpop!("gt_f", F64Gt, 1.0, 2.0);
    test_f64_cmpop!("gt_nan", F64Gt, 1.0, NAN);
    test_f64_cmpop!("le_t", F64Le, 1.0, 1.0);
    test_f64_cmpop!("le_lt", F64Le, 1.0, 2.0);
    test_f64_cmpop!("le_f", F64Le, 2.0, 1.0);
    test_f64_cmpop!("le_nan", F64Le, NAN, 1.0);
    test_f64_cmpop!("ge_t", F64Ge, 1.0, 1.0);
    test_f64_cmpop!("ge_gt", F64Ge, 2.0, 1.0);
    test_f64_cmpop!("ge_f", F64Ge, 1.0, 2.0);
    test_f64_cmpop!("ge_nan", F64Ge, 1.0, NAN);
    test_f64_cmpop!("eq_zeros", F64Eq, 0.0, NEG_ZERO);
    test_f64_cmpop!("le_zeros", F64Le, 0.0, NEG_ZERO);
    test_f64_cmpop!("ge_zeros", F64Ge, 0.0, NEG_ZERO);
}

#[test]
fn test_randomized_f64_binops() {
    let mut rng = Lfsr64::new(0xF64F_64F6_4F64_F641);
    for round in 0..50 {
        let a = rng.next_f64();
        let b = rng.next_f64();
        let op_idx = (rng.next() as usize) % 7;
        macro_rules! run_rand {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => F64Add, 1 => F64Sub, 2 => F64Mul, 3 => F64Div,
                    4 => F64Min, 5 => F64Max, _ => F64Copysign,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::F64],
                    vec![F64Const($a), F64Const($b), op, End], vec![])
            }};
        }
        let r1 = run_rand!(w1, a, b, op_idx);
        let r2 = run_rand!(w2, a, b, op_idx);
        let r3 = run_rand!(w3, a, b, op_idx);
        compare_f64!(&format!("rand_f64_binop {}", round),
            f64_bits!(w1, r1), f64_bits!(w2, r2), f64_bits!(w3, r3));
    }
}

#[test]
fn test_randomized_f64_cmpops() {
    let mut rng = Lfsr64::new(0xCCCC_F640_AAAA_BBBB);
    for round in 0..50 {
        let a = rng.next_f64();
        let b = rng.next_f64();
        let op_idx = (rng.next() as usize) % 6;
        macro_rules! run_rand_cmp {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => F64Eq, 1 => F64Ne, 2 => F64Lt,
                    3 => F64Gt, 4 => F64Le, _ => F64Ge,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::I32],
                    vec![F64Const($a), F64Const($b), op, End], vec![])
            }};
        }
        let v1 = run_rand_cmp!(w1, a, b, op_idx);
        let v2 = run_rand_cmp!(w2, a, b, op_idx);
        let v3 = run_rand_cmp!(w3, a, b, op_idx);
        compare_three!(&format!("rand_f64_cmp {}", round), v1, v2, v3);
    }
}
