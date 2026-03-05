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

macro_rules! run_vm_with_global {
    ($crate_name:ident, $code:expr) => {{
        use $crate_name::exec::Vm;
        use $crate_name::func_instance::FuncInstance;
        use $crate_name::global::GlobalInstance;
        use $crate_name::module_instance::ModuleInstance;
        use $crate_name::store::Store;
        use $crate_name::types::FuncType;
        use $crate_name::values::Value;
        let ft = FuncType { params: vec![], results: vec![$crate_name::types::ValueType::I32] };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local { type_idx: 0, module_idx: 0, code: $code, locals: vec![] });
        let g_addr = store.add_global(GlobalInstance::new(Value::I32(0), true));
        let mut mi = ModuleInstance::new(vec![ft]);
        mi.add_global_addr(g_addr);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, vec![])
    }};
}

macro_rules! test_i32_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::I32Const($a), w1::instruction::Instruction::I32Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::I32Const($a), w2::instruction::Instruction::I32Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::I32Const($a), w3::instruction::Instruction::I32Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

macro_rules! test_i32_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
            vec![w1::instruction::Instruction::I32Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
            vec![w2::instruction::Instruction::I32Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
            vec![w3::instruction::Instruction::I32Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

#[test]
fn test_i32_add() {
    test_i32_binop!("add", I32Add, 1, 2);
    test_i32_binop!("add_overflow", I32Add, i32::MAX, 1);
}
#[test]
fn test_i32_sub() {
    test_i32_binop!("sub", I32Sub, 10, 3);
    test_i32_binop!("sub_wrap", I32Sub, i32::MIN, 1);
}
#[test]
fn test_i32_mul() {
    test_i32_binop!("mul", I32Mul, 6, 7);
    test_i32_binop!("mul_overflow", I32Mul, i32::MAX, 2);
}

#[test]
fn test_i32_div_s() {
    test_i32_binop!("divs", I32DivS, -10, 3);
    test_i32_binop!("divs_by_zero", I32DivS, 1, 0);
    test_i32_binop!("divs_overflow", I32DivS, i32::MIN, -1);
}

#[test]
fn test_i32_div_u() {
    test_i32_binop!("divu", I32DivU, 10, 3);
    test_i32_binop!("divu_by_zero", I32DivU, 1, 0);
}

#[test]
fn test_i32_rem() {
    test_i32_binop!("rems", I32RemS, -10, 3);
    test_i32_binop!("rems_by_zero", I32RemS, 1, 0);
    test_i32_binop!("rems_min_neg1", I32RemS, i32::MIN, -1);
    test_i32_binop!("remu", I32RemU, 10, 3);
    test_i32_binop!("remu_large", I32RemU, -1_i32, 7);
}

#[test]
fn test_i32_bitwise() {
    test_i32_binop!("and", I32And, 0xFF00, 0x0F0F);
    test_i32_binop!("or", I32Or, 0xFF00, 0x0F0F);
    test_i32_binop!("xor", I32Xor, 0xFF00, 0x0F0F);
}

#[test]
fn test_i32_shifts_and_rotates() {
    test_i32_binop!("shl", I32Shl, 1, 10);
    test_i32_binop!("shl_mod32", I32Shl, 1, 33);
    test_i32_binop!("shrs", I32ShrS, -1, 5);
    test_i32_binop!("shrs_mod32", I32ShrS, -1, 33);
    test_i32_binop!("shru", I32ShrU, -1_i32, 5);
    test_i32_binop!("shru_mod32", I32ShrU, -1_i32, 33);
    test_i32_binop!("rotl", I32Rotl, 0x8000_0001_u32 as i32, 1);
    test_i32_binop!("rotr", I32Rotr, 0x8000_0001_u32 as i32, 1);
    test_i32_binop!("rotl_large", I32Rotl, 1, 33);
    test_i32_binop!("rotr_large", I32Rotr, 1, 33);
}

#[test]
fn test_i32_clz_ctz_popcnt() {
    test_i32_unop!("clz_0", I32Clz, 0);
    test_i32_unop!("clz_1", I32Clz, 1);
    test_i32_unop!("clz_neg", I32Clz, -1);
    test_i32_unop!("ctz_0", I32Ctz, 0);
    test_i32_unop!("ctz_1", I32Ctz, 1);
    test_i32_unop!("ctz_min", I32Ctz, i32::MIN);
    test_i32_unop!("popcnt_0", I32Popcnt, 0);
    test_i32_unop!("popcnt_neg1", I32Popcnt, -1);
    test_i32_unop!("popcnt_1", I32Popcnt, 1);
}

#[test]
fn test_i32_compare() {
    test_i32_unop!("eqz_0", I32Eqz, 0);
    test_i32_unop!("eqz_1", I32Eqz, 1);
    test_i32_unop!("eqz_neg", I32Eqz, -1);
    test_i32_binop!("eq_t", I32Eq, 5, 5);
    test_i32_binop!("eq_f", I32Eq, 5, 6);
    test_i32_binop!("ne_t", I32Ne, 5, 6);
    test_i32_binop!("ne_f", I32Ne, 5, 5);
    test_i32_binop!("lts_t", I32LtS, -1, 0);
    test_i32_binop!("lts_f", I32LtS, 0, -1);
    test_i32_binop!("ltu_t", I32LtU, 0, -1_i32);
    test_i32_binop!("ltu_f", I32LtU, -1_i32, 0);
    test_i32_binop!("gts_pos", I32GtS, 1, -1);
    test_i32_binop!("gts_neg", I32GtS, -1, 1);
}

macro_rules! global_code {
    ($cn:ident, $val:expr) => {
        vec![$cn::instruction::Instruction::I32Const($val),
             $cn::instruction::Instruction::SetGlobal(0),
             $cn::instruction::Instruction::GetGlobal(0),
             $cn::instruction::Instruction::End]
    };
}

#[test]
fn test_get_set_global() {
    let v1 = run_vm_with_global!(w1, global_code!(w1, 42));
    let v2 = run_vm_with_global!(w2, global_code!(w2, 42));
    let v3 = run_vm_with_global!(w3, global_code!(w3, 42));
    compare_three!("get_set_global", v1, v2, v3);
}

#[test]
fn test_randomized_i32_binops() {
    let mut rng = Lfsr64::new(0xCAFE_BABE);
    for round in 0..50 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let op_idx = (rng.next() as usize) % 11;
        macro_rules! run_rand {
            ($cn:ident, $a:expr, $b:expr, $idx:expr) => {{
                use $cn::instruction::Instruction::*;
                let op = match $idx {
                    0 => I32Add, 1 => I32Sub, 2 => I32Mul, 3 => I32And,
                    4 => I32Or, 5 => I32Xor, 6 => I32Shl, 7 => I32ShrS,
                    8 => I32ShrU, 9 => I32Rotl, _ => I32Rotr,
                };
                run_vm!($cn, vec![], vec![$cn::types::ValueType::I32],
                    vec![I32Const($a), I32Const($b), op, End], vec![])
            }};
        }
        let v1 = run_rand!(w1, a, b, op_idx);
        let v2 = run_rand!(w2, a, b, op_idx);
        let v3 = run_rand!(w3, a, b, op_idx);
        compare_three!(&format!("rand_binop round {}", round), v1, v2, v3);
    }
}
