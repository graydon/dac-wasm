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

macro_rules! test_conv {
    ($label:expr, $op:ident, $push:ident, $push_val:expr, $ret_ty:ident) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::$ret_ty],
            vec![w1::instruction::Instruction::$push($push_val),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::$ret_ty],
            vec![w2::instruction::Instruction::$push($push_val),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::$ret_ty],
            vec![w3::instruction::Instruction::$push($push_val),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, v1, v2, v3);
    }};
}

#[test]
fn trunc_boundary_i32_trunc_s_f32() {
    // Largest f32 ≤ i32::MAX (2147483520.0)
    test_conv!("i32.trunc_s/f32 max ok", I32TruncSF32, F32Const, 2147483520.0_f32, I32);
    // First f32 above i32::MAX
    test_conv!("i32.trunc_s/f32 max trap", I32TruncSF32, F32Const, 2147483648.0_f32, I32);
    // Exact i32::MIN
    test_conv!("i32.trunc_s/f32 min ok", I32TruncSF32, F32Const, -2147483648.0_f32, I32);
    // First f32 below i32::MIN
    test_conv!("i32.trunc_s/f32 min trap", I32TruncSF32, F32Const, -2147483904.0_f32, I32);
}

#[test]
fn trunc_boundary_i32_trunc_u_f32() {
    // Largest f32 ≤ u32::MAX (4294967040.0)
    test_conv!("i32.trunc_u/f32 max ok", I32TruncUF32, F32Const, 4294967040.0_f32, I32);
    // First f32 above u32::MAX
    test_conv!("i32.trunc_u/f32 max trap", I32TruncUF32, F32Const, 4294967296.0_f32, I32);
    // Zero succeeds
    test_conv!("i32.trunc_u/f32 zero ok", I32TruncUF32, F32Const, 0.0_f32, I32);
    // Negative traps
    test_conv!("i32.trunc_u/f32 neg trap", I32TruncUF32, F32Const, -1.0_f32, I32);
}

#[test]
fn trunc_boundary_i32_trunc_s_f64() {
    // Exact i32::MAX representable in f64
    test_conv!("i32.trunc_s/f64 max ok", I32TruncSF64, F64Const, 2147483647.0_f64, I32);
    // One above i32::MAX
    test_conv!("i32.trunc_s/f64 max trap", I32TruncSF64, F64Const, 2147483648.0_f64, I32);
    // Exact i32::MIN
    test_conv!("i32.trunc_s/f64 min ok", I32TruncSF64, F64Const, -2147483648.0_f64, I32);
    // One below i32::MIN
    test_conv!("i32.trunc_s/f64 min trap", I32TruncSF64, F64Const, -2147483649.0_f64, I32);
}

#[test]
fn trunc_boundary_i32_trunc_u_f64() {
    // Exact u32::MAX representable in f64
    test_conv!("i32.trunc_u/f64 max ok", I32TruncUF64, F64Const, 4294967295.0_f64, I32);
    // One above u32::MAX
    test_conv!("i32.trunc_u/f64 max trap", I32TruncUF64, F64Const, 4294967296.0_f64, I32);
    // Zero succeeds
    test_conv!("i32.trunc_u/f64 zero ok", I32TruncUF64, F64Const, 0.0_f64, I32);
    // Negative traps
    test_conv!("i32.trunc_u/f64 neg trap", I32TruncUF64, F64Const, -1.0_f64, I32);
}

#[test]
fn trunc_boundary_i64_trunc_s_f32() {
    // Largest f32 ≤ i64::MAX
    test_conv!("i64.trunc_s/f32 max ok", I64TruncSF32, F32Const, 9223371487098961920.0_f32, I64);
    // First f32 above i64::MAX
    test_conv!("i64.trunc_s/f32 max trap", I64TruncSF32, F32Const, 9223372036854775808.0_f32, I64);
    // i64::MIN as f32
    test_conv!("i64.trunc_s/f32 min ok", I64TruncSF32, F32Const, -9223372036854775808.0_f32, I64);
    // First f32 below i64::MIN
    test_conv!("i64.trunc_s/f32 min trap", I64TruncSF32, F32Const, -9223373136366403584.0_f32, I64);
}

#[test]
fn trunc_boundary_i64_trunc_u_f32() {
    // Largest f32 ≤ u64::MAX
    test_conv!("i64.trunc_u/f32 max ok", I64TruncUF32, F32Const, 18446742974197923840.0_f32, I64);
    // First f32 above u64::MAX
    test_conv!("i64.trunc_u/f32 max trap", I64TruncUF32, F32Const, 18446744073709551616.0_f32, I64);
    // Zero succeeds
    test_conv!("i64.trunc_u/f32 zero ok", I64TruncUF32, F32Const, 0.0_f32, I64);
    // Negative traps
    test_conv!("i64.trunc_u/f32 neg trap", I64TruncUF32, F32Const, -1.0_f32, I64);
}

#[test]
fn trunc_boundary_i64_trunc_s_f64() {
    // Largest f64 ≤ i64::MAX
    test_conv!("i64.trunc_s/f64 max ok", I64TruncSF64, F64Const, 9223372036854774784.0_f64, I64);
    // First f64 above i64::MAX
    test_conv!("i64.trunc_s/f64 max trap", I64TruncSF64, F64Const, 9223372036854775808.0_f64, I64);
    // Exact i64::MIN
    test_conv!("i64.trunc_s/f64 min ok", I64TruncSF64, F64Const, -9223372036854775808.0_f64, I64);
    // First f64 below i64::MIN
    test_conv!("i64.trunc_s/f64 min trap", I64TruncSF64, F64Const, -9223372036854777856.0_f64, I64);
}

#[test]
fn trunc_boundary_i64_trunc_u_f64() {
    // Largest f64 ≤ u64::MAX
    test_conv!("i64.trunc_u/f64 max ok", I64TruncUF64, F64Const, 18446744073709549568.0_f64, I64);
    // First f64 above u64::MAX
    test_conv!("i64.trunc_u/f64 max trap", I64TruncUF64, F64Const, 18446744073709551616.0_f64, I64);
    // Zero succeeds
    test_conv!("i64.trunc_u/f64 zero ok", I64TruncUF64, F64Const, 0.0_f64, I64);
    // Negative traps
    test_conv!("i64.trunc_u/f64 neg trap", I64TruncUF64, F64Const, -1.0_f64, I64);
}
