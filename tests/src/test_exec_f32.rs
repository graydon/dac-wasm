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

/// Extract f32 bits from a VM result for bit-exact NaN-aware comparison.
macro_rules! f32_bits {
    ($cn:ident, $res:expr) => {
        match &$res {
            Ok(vals) if vals.len() == 1 => match &vals[0] {
                $cn::values::Value::F32(f) => Ok(f.to_bits()),
                other => Err(format!("{:?}", other)),
            },
            Ok(vals) => Err(format!("len={}", vals.len())),
            Err(e) => Err(format!("{:?}", e)),
        }
    };
}

/// Compare three f32 VM results by their bit patterns.
macro_rules! compare_f32 {
    ($label:expr, $r1:expr, $r2:expr, $r3:expr) => {{
        let b1: Result<u32, String> = $r1;
        let b2: Result<u32, String> = $r2;
        let b3: Result<u32, String> = $r3;
        assert!(b1 == b2 && b2 == b3,
            "{}: w1={:?}, w2={:?}, w3={:?}", $label, b1, b2, b3);
    }};
}

macro_rules! test_f32_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32],
            vec![w1::instruction::Instruction::F32Const($a), w1::instruction::Instruction::F32Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32],
            vec![w2::instruction::Instruction::F32Const($a), w2::instruction::Instruction::F32Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32],
            vec![w3::instruction::Instruction::F32Const($a), w3::instruction::Instruction::F32Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_f32!($label, f32_bits!(w1, r1), f32_bits!(w2, r2), f32_bits!(w3, r3));
    }};
}

macro_rules! test_f32_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32],
            vec![w1::instruction::Instruction::F32Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32],
            vec![w2::instruction::Instruction::F32Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32],
            vec![w3::instruction::Instruction::F32Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_f32!($label, f32_bits!(w1, r1), f32_bits!(w2, r2), f32_bits!(w3, r3));
    }};
}

/// Comparison ops take f32 operands but return i32.
macro_rules! test_f32_cmpop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::F32Const($a), w1::instruction::Instruction::F32Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::F32Const($a), w2::instruction::Instruction::F32Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::F32Const($a), w3::instruction::Instruction::F32Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

const NAN: f32 = f32::NAN;
const INF: f32 = f32::INFINITY;
const NEG_INF: f32 = f32::NEG_INFINITY;
const NEG_ZERO: f32 = -0.0_f32;

#[test]
fn test_f32_arithmetic() {
    test_f32_binop!("add", F32Add, 1.5, 2.5);
    test_f32_binop!("add_inf", F32Add, INF, 1.0);
    test_f32_binop!("add_nan", F32Add, NAN, 1.0);
    test_f32_binop!("add_inf_neginf", F32Add, INF, NEG_INF);
    test_f32_binop!("sub", F32Sub, 10.0, 3.5);
    test_f32_binop!("sub_inf_inf", F32Sub, INF, INF);
    test_f32_binop!("mul", F32Mul, 6.0, 7.5);
    test_f32_binop!("mul_inf_zero", F32Mul, INF, 0.0);
    test_f32_binop!("div", F32Div, 10.0, 3.0);
    test_f32_binop!("div_by_zero", F32Div, 1.0, 0.0);
    test_f32_binop!("div_zero_zero", F32Div, 0.0, 0.0);
    test_f32_binop!("div_inf_inf", F32Div, INF, INF);
}

#[test]
fn test_f32_unary_sign() {
    test_f32_unop!("abs_pos", F32Abs, 3.5);
    test_f32_unop!("abs_neg", F32Abs, -3.5);
    test_f32_unop!("abs_neg_zero", F32Abs, NEG_ZERO);
    test_f32_unop!("neg_pos", F32Neg, 3.5);
    test_f32_unop!("neg_neg", F32Neg, -3.5);
    test_f32_unop!("neg_zero", F32Neg, 0.0);
    test_f32_unop!("neg_neg_zero", F32Neg, NEG_ZERO);
}

#[test]
fn test_f32_rounding() {
    test_f32_unop!("ceil", F32Ceil, 2.3);
    test_f32_unop!("ceil_neg", F32Ceil, -2.3);
    test_f32_unop!("floor", F32Floor, 2.7);
    test_f32_unop!("floor_neg", F32Floor, -2.7);
    test_f32_unop!("trunc_pos", F32Trunc, 2.7);
    test_f32_unop!("trunc_neg", F32Trunc, -2.7);
    test_f32_unop!("nearest_half_even", F32Nearest, 2.5);
    test_f32_unop!("nearest_half_odd", F32Nearest, 3.5);
    test_f32_unop!("nearest_below", F32Nearest, 2.3);
}

#[test]
fn test_f32_sqrt() {
    test_f32_unop!("sqrt_4", F32Sqrt, 4.0);
    test_f32_unop!("sqrt_2", F32Sqrt, 2.0);
    test_f32_unop!("sqrt_neg", F32Sqrt, -1.0);
    test_f32_unop!("sqrt_inf", F32Sqrt, INF);
    test_f32_unop!("sqrt_zero", F32Sqrt, 0.0);
}

#[test]
fn test_f32_min_max() {
    test_f32_binop!("min", F32Min, 1.0, 2.0);
    test_f32_binop!("min_neg", F32Min, -1.0, -2.0);
    test_f32_binop!("min_nan_l", F32Min, NAN, 1.0);
    test_f32_binop!("min_nan_r", F32Min, 1.0, NAN);
    test_f32_binop!("min_zeros", F32Min, 0.0, NEG_ZERO);
    test_f32_binop!("min_zeros_rev", F32Min, NEG_ZERO, 0.0);
    test_f32_binop!("max", F32Max, 1.0, 2.0);
    test_f32_binop!("max_neg", F32Max, -1.0, -2.0);
    test_f32_binop!("max_nan_l", F32Max, NAN, 1.0);
    test_f32_binop!("max_nan_r", F32Max, 1.0, NAN);
    test_f32_binop!("max_zeros", F32Max, 0.0, NEG_ZERO);
    test_f32_binop!("max_zeros_rev", F32Max, NEG_ZERO, 0.0);
}

#[test]
fn test_f32_copysign() {
    test_f32_binop!("copysign_pp", F32Copysign, 1.0, 2.0);
    test_f32_binop!("copysign_pn", F32Copysign, 1.0, -2.0);
    test_f32_binop!("copysign_np", F32Copysign, -1.0, 2.0);
    test_f32_binop!("copysign_nn", F32Copysign, -1.0, -2.0);
    test_f32_binop!("copysign_zero_neg", F32Copysign, 0.0, NEG_ZERO);
}

#[test]
fn test_f32_compare() {
    test_f32_cmpop!("eq_t", F32Eq, 1.0, 1.0);
    test_f32_cmpop!("eq_f", F32Eq, 1.0, 2.0);
    test_f32_cmpop!("eq_nan", F32Eq, NAN, NAN);
    test_f32_cmpop!("eq_nan_val", F32Eq, NAN, 1.0);
    test_f32_cmpop!("ne_t", F32Ne, 1.0, 2.0);
    test_f32_cmpop!("ne_f", F32Ne, 1.0, 1.0);
    test_f32_cmpop!("ne_nan", F32Ne, NAN, NAN);
    test_f32_cmpop!("ne_nan_val", F32Ne, NAN, 1.0);
    test_f32_cmpop!("lt_t", F32Lt, 1.0, 2.0);
    test_f32_cmpop!("lt_f", F32Lt, 2.0, 1.0);
    test_f32_cmpop!("lt_eq", F32Lt, 1.0, 1.0);
    test_f32_cmpop!("lt_nan", F32Lt, NAN, 1.0);
    test_f32_cmpop!("gt_t", F32Gt, 2.0, 1.0);
    test_f32_cmpop!("gt_f", F32Gt, 1.0, 2.0);
    test_f32_cmpop!("gt_nan", F32Gt, 1.0, NAN);
    test_f32_cmpop!("le_t", F32Le, 1.0, 1.0);
    test_f32_cmpop!("le_lt", F32Le, 1.0, 2.0);
    test_f32_cmpop!("le_f", F32Le, 2.0, 1.0);
    test_f32_cmpop!("le_nan", F32Le, NAN, 1.0);
    test_f32_cmpop!("ge_t", F32Ge, 1.0, 1.0);
    test_f32_cmpop!("ge_gt", F32Ge, 2.0, 1.0);
    test_f32_cmpop!("ge_f", F32Ge, 1.0, 2.0);
    test_f32_cmpop!("ge_nan", F32Ge, 1.0, NAN);
    test_f32_cmpop!("eq_zeros", F32Eq, 0.0, NEG_ZERO);
    test_f32_cmpop!("le_zeros", F32Le, 0.0, NEG_ZERO);
    test_f32_cmpop!("ge_zeros", F32Ge, 0.0, NEG_ZERO);
}

#[test]
fn test_randomized_f32_binops() {
    let mut rng = Lfsr64::new(0xF32F_32F3_2F32_F321);
    for round in 0..50 {
        let a = rng.next_f32();
        let b = rng.next_f32();
        let op_idx = (rng.next() as usize) % 7;
        macro_rules! run_rand {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => F32Add, 1 => F32Sub, 2 => F32Mul, 3 => F32Div,
                    4 => F32Min, 5 => F32Max, _ => F32Copysign,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::F32],
                    vec![F32Const($a), F32Const($b), op, End], vec![])
            }};
        }
        let r1 = run_rand!(w1, a, b, op_idx);
        let r2 = run_rand!(w2, a, b, op_idx);
        let r3 = run_rand!(w3, a, b, op_idx);
        compare_f32!(&format!("rand_f32_binop {}", round),
            f32_bits!(w1, r1), f32_bits!(w2, r2), f32_bits!(w3, r3));
    }
}

#[test]
fn test_randomized_f32_cmpops() {
    let mut rng = Lfsr64::new(0xCCCC_F320_AAAA_BBBB);
    for round in 0..50 {
        let a = rng.next_f32();
        let b = rng.next_f32();
        let op_idx = (rng.next() as usize) % 6;
        macro_rules! run_rand_cmp {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => F32Eq, 1 => F32Ne, 2 => F32Lt,
                    3 => F32Gt, 4 => F32Le, _ => F32Ge,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::I32],
                    vec![F32Const($a), F32Const($b), op, End], vec![])
            }};
        }
        let v1 = run_rand_cmp!(w1, a, b, op_idx);
        let v2 = run_rand_cmp!(w2, a, b, op_idx);
        let v3 = run_rand_cmp!(w3, a, b, op_idx);
        compare_three!(&format!("rand_f32_cmp {}", round), v1, v2, v3);
    }
}
