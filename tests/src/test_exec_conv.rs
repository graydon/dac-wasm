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

/// Run a conversion instruction that takes one operand and returns one result.
/// Compares all three implementations via Debug format (works for both Ok and Err).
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

/// Like test_conv but extracts f32 bits for bit-exact NaN comparison.
macro_rules! test_conv_f32 {
    ($label:expr, $op:ident, $push:ident, $push_val:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32],
            vec![w1::instruction::Instruction::$push($push_val),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32],
            vec![w2::instruction::Instruction::$push($push_val),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32],
            vec![w3::instruction::Instruction::$push($push_val),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        let b1 = extract_f32_bits!(w1, r1);
        let b2 = extract_f32_bits!(w2, r2);
        let b3 = extract_f32_bits!(w3, r3);
        assert!(b1 == b2 && b2 == b3, "{}: w1={:?}, w2={:?}, w3={:?}", $label, b1, b2, b3);
    }};
}

/// Like test_conv but extracts f64 bits for bit-exact NaN comparison.
macro_rules! test_conv_f64 {
    ($label:expr, $op:ident, $push:ident, $push_val:expr) => {{
        let r1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64],
            vec![w1::instruction::Instruction::$push($push_val),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let r2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64],
            vec![w2::instruction::Instruction::$push($push_val),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let r3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64],
            vec![w3::instruction::Instruction::$push($push_val),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        let b1 = extract_f64_bits!(w1, r1);
        let b2 = extract_f64_bits!(w2, r2);
        let b3 = extract_f64_bits!(w3, r3);
        assert!(b1 == b2 && b2 == b3, "{}: w1={:?}, w2={:?}, w3={:?}", $label, b1, b2, b3);
    }};
}

macro_rules! extract_f32_bits {
    ($cn:ident, $res:expr) => {
        match &$res {
            Ok(v) if v.len() == 1 => match &v[0] {
                $cn::values::Value::F32(f) => Ok(f.to_bits()),
                o => Err(format!("{:?}", o)),
            },
            Ok(v) => Err(format!("len={}", v.len())),
            Err(e) => Err(format!("{:?}", e)),
        }
    };
}

macro_rules! extract_f64_bits {
    ($cn:ident, $res:expr) => {
        match &$res {
            Ok(v) if v.len() == 1 => match &v[0] {
                $cn::values::Value::F64(f) => Ok(f.to_bits()),
                o => Err(format!("{:?}", o)),
            },
            Ok(v) => Err(format!("len={}", v.len())),
            Err(e) => Err(format!("{:?}", e)),
        }
    };
}

// ── 1. Wraps / extends ──────────────────────────────────────────────────
#[test]
fn test_wrap_extend() {
    test_conv!("wrap_0", I32WrapI64, I64Const, 0i64, I32);
    test_conv!("wrap_max32", I32WrapI64, I64Const, 0xFFFF_FFFFi64, I32);
    test_conv!("wrap_large", I32WrapI64, I64Const, 0x1_0000_0000i64, I32);
    test_conv!("wrap_neg", I32WrapI64, I64Const, -1i64, I32);
    test_conv!("ext_s_pos", I64ExtendSI32, I32Const, 42i32, I64);
    test_conv!("ext_s_neg", I64ExtendSI32, I32Const, -1i32, I64);
    test_conv!("ext_s_min", I64ExtendSI32, I32Const, i32::MIN, I64);
    test_conv!("ext_u_pos", I64ExtendUI32, I32Const, 42i32, I64);
    test_conv!("ext_u_neg", I64ExtendUI32, I32Const, -1i32, I64);
    test_conv!("ext_u_min", I64ExtendUI32, I32Const, i32::MIN, I64);
}

// ── 2. Trunc float→int (8 ops) ─────────────────────────────────────────
#[test]
fn test_trunc_normal() {
    test_conv!("i32ts_f32", I32TruncSF32, F32Const, 42.9f32, I32);
    test_conv!("i32tu_f32", I32TruncUF32, F32Const, 42.9f32, I32);
    test_conv!("i32ts_f64", I32TruncSF64, F64Const, -100.7f64, I32);
    test_conv!("i32tu_f64", I32TruncUF64, F64Const, 100.7f64, I32);
    test_conv!("i64ts_f32", I64TruncSF32, F32Const, -1e10f32, I64);
    test_conv!("i64tu_f32", I64TruncUF32, F32Const, 1e10f32, I64);
    test_conv!("i64ts_f64", I64TruncSF64, F64Const, -1e18f64, I64);
    test_conv!("i64tu_f64", I64TruncUF64, F64Const, 1e18f64, I64);
}

#[test]
fn test_trunc_trap_nan() {
    // NaN must trap on all trunc ops
    for op in ["I32TruncSF32", "I32TruncUF32"] {
        test_conv!(&format!("{}_nan", op), I32TruncSF32, F32Const, f32::NAN, I32);
    }
    test_conv!("i32tu_f32_nan", I32TruncUF32, F32Const, f32::NAN, I32);
    test_conv!("i32ts_f64_nan", I32TruncSF64, F64Const, f64::NAN, I32);
    test_conv!("i32tu_f64_nan", I32TruncUF64, F64Const, f64::NAN, I32);
    test_conv!("i64ts_f32_nan", I64TruncSF32, F32Const, f32::NAN, I64);
    test_conv!("i64tu_f32_nan", I64TruncUF32, F32Const, f32::NAN, I64);
    test_conv!("i64ts_f64_nan", I64TruncSF64, F64Const, f64::NAN, I64);
    test_conv!("i64tu_f64_nan", I64TruncUF64, F64Const, f64::NAN, I64);
}

#[test]
fn test_trunc_trap_overflow() {
    test_conv!("i32ts_f32_inf", I32TruncSF32, F32Const, f32::INFINITY, I32);
    test_conv!("i32tu_f32_neg", I32TruncUF32, F32Const, -1.0f32, I32);
    test_conv!("i32ts_f64_big", I32TruncSF64, F64Const, 3e9f64, I32);
    test_conv!("i32tu_f64_neg", I32TruncUF64, F64Const, -1.0f64, I32);
    test_conv!("i64ts_f32_inf", I64TruncSF32, F32Const, f32::NEG_INFINITY, I64);
    test_conv!("i64tu_f32_neg", I64TruncUF32, F32Const, -1.0f32, I64);
    test_conv!("i64ts_f64_inf", I64TruncSF64, F64Const, f64::INFINITY, I64);
    test_conv!("i64tu_f64_neg", I64TruncUF64, F64Const, -1.0f64, I64);
}

// ── 3. Convert int→float (8 ops) ───────────────────────────────────────
#[test]
fn test_convert_i32_to_float() {
    for &v in &[0i32, 1, -1, i32::MAX, i32::MIN, 16777217] {
        test_conv_f32!(&format!("f32cs_i32_{}", v), F32ConvertSI32, I32Const, v);
        test_conv_f32!(&format!("f32cu_i32_{}", v), F32ConvertUI32, I32Const, v);
        test_conv_f64!(&format!("f64cs_i32_{}", v), F64ConvertSI32, I32Const, v);
        test_conv_f64!(&format!("f64cu_i32_{}", v), F64ConvertUI32, I32Const, v);
    }
}

#[test]
fn test_convert_i64_to_float() {
    for &v in &[0i64, 1, -1, i64::MAX, i64::MIN, (1i64 << 53) + 1] {
        test_conv_f32!(&format!("f32cs_i64_{}", v), F32ConvertSI64, I64Const, v);
        test_conv_f32!(&format!("f32cu_i64_{}", v), F32ConvertUI64, I64Const, v);
        test_conv_f64!(&format!("f64cs_i64_{}", v), F64ConvertSI64, I64Const, v);
        test_conv_f64!(&format!("f64cu_i64_{}", v), F64ConvertUI64, I64Const, v);
    }
}

// ── 4. Demote / promote ─────────────────────────────────────────────────
#[test]
fn test_demote_promote() {
    for &v in &[0.0f64, 1.5, -1.5, f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
                1e-40, 1e+40, f64::MIN_POSITIVE] {
        test_conv_f32!(&format!("demote_{:e}", v), F32DemoteF64, F64Const, v);
    }
    for &v in &[0.0f32, 1.5, -1.5, f32::INFINITY, f32::NEG_INFINITY, f32::NAN,
                f32::MIN_POSITIVE, f32::MAX] {
        test_conv_f64!(&format!("promote_{:e}", v), F64PromoteF32, F32Const, v);
    }
}

// ── 5. Reinterpret (4 ops) ──────────────────────────────────────────────
#[test]
fn test_reinterpret() {
    test_conv!("i32_reint_f32_0", I32ReinterpretF32, F32Const, 0.0f32, I32);
    test_conv!("i32_reint_f32_1", I32ReinterpretF32, F32Const, 1.0f32, I32);
    test_conv!("i32_reint_f32_nan", I32ReinterpretF32, F32Const, f32::NAN, I32);
    test_conv!("i64_reint_f64_0", I64ReinterpretF64, F64Const, 0.0f64, I64);
    test_conv!("i64_reint_f64_pi", I64ReinterpretF64, F64Const, std::f64::consts::PI, I64);
    test_conv_f32!("f32_reint_i32_0", F32ReinterpretI32, I32Const, 0i32);
    test_conv_f32!("f32_reint_i32_bits", F32ReinterpretI32, I32Const, 0x3F80_0000i32);
    test_conv_f64!("f64_reint_i64_0", F64ReinterpretI64, I64Const, 0i64);
    test_conv_f64!("f64_reint_i64_bits", F64ReinterpretI64, I64Const, 0x4009_21FB_5444_2D18i64);
}

// ── 6. Randomized ───────────────────────────────────────────────────────
#[test]
fn test_conv_random() {
    let mut rng = Lfsr64::new(0xC04Bu64);
    for i in 0..30 {
        let ri = rng.next_i32();
        let ri64 = rng.next_i64();
        // Wrap / extend round-trip-style
        test_conv!(&format!("rnd_wrap_{i}"), I32WrapI64, I64Const, ri64, I32);
        test_conv!(&format!("rnd_exts_{i}"), I64ExtendSI32, I32Const, ri, I64);
        test_conv!(&format!("rnd_extu_{i}"), I64ExtendUI32, I32Const, ri, I64);
        // Convert
        test_conv_f32!(&format!("rnd_f32cs_{i}"), F32ConvertSI32, I32Const, ri);
        test_conv_f64!(&format!("rnd_f64cu_{i}"), F64ConvertUI64, I64Const, ri64);
        // Reinterpret round-trip
        test_conv_f32!(&format!("rnd_f32ri_{i}"), F32ReinterpretI32, I32Const, ri);
        test_conv_f64!(&format!("rnd_f64ri_{i}"), F64ReinterpretI64, I64Const, ri64);
    }
}
