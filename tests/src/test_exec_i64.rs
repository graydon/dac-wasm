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

macro_rules! test_i64_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I64],
            vec![w1::instruction::Instruction::I64Const($a), w1::instruction::Instruction::I64Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I64],
            vec![w2::instruction::Instruction::I64Const($a), w2::instruction::Instruction::I64Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I64],
            vec![w3::instruction::Instruction::I64Const($a), w3::instruction::Instruction::I64Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

macro_rules! test_i64_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I64],
            vec![w1::instruction::Instruction::I64Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I64],
            vec![w2::instruction::Instruction::I64Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I64],
            vec![w3::instruction::Instruction::I64Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

/// Comparison ops take i64 operands but return i32.
macro_rules! test_i64_cmpop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::I64Const($a), w1::instruction::Instruction::I64Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::I64Const($a), w2::instruction::Instruction::I64Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::I64Const($a), w3::instruction::Instruction::I64Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

/// I64Eqz is a unary comparison: takes one i64, returns i32.
macro_rules! test_i64_eqz {
    ($label:expr, $a:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::I64Const($a),
                 w1::instruction::Instruction::I64Eqz, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::I64Const($a),
                 w2::instruction::Instruction::I64Eqz, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::I64Const($a),
                 w3::instruction::Instruction::I64Eqz, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

#[test]
fn test_i64_add() {
    test_i64_binop!("add", I64Add, 1i64, 2);
    test_i64_binop!("add_overflow", I64Add, i64::MAX, 1);
}
#[test]
fn test_i64_sub() {
    test_i64_binop!("sub", I64Sub, 10i64, 3);
    test_i64_binop!("sub_wrap", I64Sub, i64::MIN, 1);
}
#[test]
fn test_i64_mul() {
    test_i64_binop!("mul", I64Mul, 6i64, 7);
    test_i64_binop!("mul_overflow", I64Mul, i64::MAX, 2);
}

#[test]
fn test_i64_div_s() {
    test_i64_binop!("divs", I64DivS, -10i64, 3);
    test_i64_binop!("divs_by_zero", I64DivS, 1i64, 0);
    test_i64_binop!("divs_overflow", I64DivS, i64::MIN, -1i64);
}

#[test]
fn test_i64_div_u() {
    test_i64_binop!("divu", I64DivU, 10i64, 3);
    test_i64_binop!("divu_by_zero", I64DivU, 1i64, 0);
}

#[test]
fn test_i64_rem_s() {
    test_i64_binop!("rems", I64RemS, -10i64, 3);
    test_i64_binop!("rems_by_zero", I64RemS, 1i64, 0);
    test_i64_binop!("rems_min_neg1", I64RemS, i64::MIN, -1i64);
}

#[test]
fn test_i64_rem_u() {
    test_i64_binop!("remu", I64RemU, 10i64, 3);
    test_i64_binop!("remu_large", I64RemU, -1i64, 7);
}

#[test]
fn test_i64_bitwise() {
    test_i64_binop!("and", I64And, 0xFF00i64, 0x0F0F);
    test_i64_binop!("or", I64Or, 0xFF00i64, 0x0F0F);
    test_i64_binop!("xor", I64Xor, 0xFF00i64, 0x0F0F);
}

#[test]
fn test_i64_shifts_and_rotates() {
    test_i64_binop!("shl", I64Shl, 1i64, 10);
    test_i64_binop!("shl_mod64", I64Shl, 1i64, 65);
    test_i64_binop!("shrs", I64ShrS, -1i64, 5);
    test_i64_binop!("shrs_mod64", I64ShrS, -1i64, 65);
    test_i64_binop!("shru", I64ShrU, -1i64, 5);
    test_i64_binop!("shru_mod64", I64ShrU, -1i64, 65);
    test_i64_binop!("rotl", I64Rotl, 0x8000_0000_0000_0001u64 as i64, 1);
    test_i64_binop!("rotr", I64Rotr, 0x8000_0000_0000_0001u64 as i64, 1);
    test_i64_binop!("rotl_large", I64Rotl, 1i64, 65);
    test_i64_binop!("rotr_large", I64Rotr, 1i64, 65);
}

#[test]
fn test_i64_clz_ctz_popcnt() {
    test_i64_unop!("clz_0", I64Clz, 0i64);
    test_i64_unop!("clz_1", I64Clz, 1i64);
    test_i64_unop!("clz_neg", I64Clz, -1i64);
    test_i64_unop!("ctz_0", I64Ctz, 0i64);
    test_i64_unop!("ctz_1", I64Ctz, 1i64);
    test_i64_unop!("ctz_min", I64Ctz, i64::MIN);
    test_i64_unop!("popcnt_0", I64Popcnt, 0i64);
    test_i64_unop!("popcnt_neg1", I64Popcnt, -1i64);
    test_i64_unop!("popcnt_1", I64Popcnt, 1i64);
}

#[test]
fn test_i64_compare() {
    test_i64_eqz!("eqz_0", 0i64);
    test_i64_eqz!("eqz_1", 1i64);
    test_i64_eqz!("eqz_neg", -1i64);
    test_i64_cmpop!("eq_t", I64Eq, 5i64, 5);
    test_i64_cmpop!("eq_f", I64Eq, 5i64, 6);
    test_i64_cmpop!("ne_t", I64Ne, 5i64, 6);
    test_i64_cmpop!("ne_f", I64Ne, 5i64, 5);
    test_i64_cmpop!("lts_t", I64LtS, -1i64, 0);
    test_i64_cmpop!("lts_f", I64LtS, 0i64, -1);
    test_i64_cmpop!("ltu_t", I64LtU, 0i64, -1i64);
    test_i64_cmpop!("ltu_f", I64LtU, -1i64, 0);
    test_i64_cmpop!("gts_pos", I64GtS, 1i64, -1);
    test_i64_cmpop!("gts_neg", I64GtS, -1i64, 1);
}

#[test]
fn test_randomized_i64_binops() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_CAFE_1234);
    for round in 0..50 {
        let a = rng.next_i64();
        let b = rng.next_i64();
        let op_idx = (rng.next() as usize) % 11;
        macro_rules! run_rand {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => I64Add, 1 => I64Sub, 2 => I64Mul, 3 => I64And,
                    4 => I64Or, 5 => I64Xor, 6 => I64Shl, 7 => I64ShrS,
                    8 => I64ShrU, 9 => I64Rotl, _ => I64Rotr,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::I64],
                    vec![I64Const($a), I64Const($b), op, End], vec![])
            }};
        }
        let v1 = run_rand!(w1, a, b, op_idx);
        let v2 = run_rand!(w2, a, b, op_idx);
        let v3 = run_rand!(w3, a, b, op_idx);
        compare_three!(&format!("rand_i64_binop round {}", round), v1, v2, v3);
    }
}
