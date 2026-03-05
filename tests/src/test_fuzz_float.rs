/// Differential tests for float edge cases and NaN handling across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

// ── Helpers ─────────────────────────────────────────────────────────────────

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

fn fmt_w1(r: &Result<Vec<w1::values::Value>, w1::trap::Trap>) -> String {
    match r {
        Ok(vals) => vals.iter().map(|v| match v {
            w1::values::Value::F32(f) => format!("f32:{:#010x}", f.to_bits()),
            w1::values::Value::F64(f) => format!("f64:{:#018x}", f.to_bits()),
            other => format!("{:?}", other),
        }).collect::<Vec<_>>().join(","),
        Err(t) => format!("trap:{:?}", t),
    }
}

fn fmt_w2(r: &Result<Vec<w2::values::Value>, w2::trap::Trap>) -> String {
    match r {
        Ok(vals) => vals.iter().map(|v| match v {
            w2::values::Value::F32(f) => format!("f32:{:#010x}", f.to_bits()),
            w2::values::Value::F64(f) => format!("f64:{:#018x}", f.to_bits()),
            other => format!("{:?}", other),
        }).collect::<Vec<_>>().join(","),
        Err(t) => format!("trap:{:?}", t),
    }
}

fn fmt_w3(r: &Result<Vec<w3::values::Value>, w3::trap::Trap>) -> String {
    match r {
        Ok(vals) => vals.iter().map(|v| match v {
            w3::values::Value::F32(f) => format!("f32:{:#010x}", f.to_bits()),
            w3::values::Value::F64(f) => format!("f64:{:#018x}", f.to_bits()),
            other => format!("{:?}", other),
        }).collect::<Vec<_>>().join(","),
        Err(t) => format!("trap:{:?}", t),
    }
}

macro_rules! fuzz_f32_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32],
            vec![w1::instruction::Instruction::F32Const($a), w1::instruction::Instruction::F32Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32],
            vec![w2::instruction::Instruction::F32Const($a), w2::instruction::Instruction::F32Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32],
            vec![w3::instruction::Instruction::F32Const($a), w3::instruction::Instruction::F32Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, fmt_w1(&v1), fmt_w2(&v2), fmt_w3(&v3));
    }};
}

macro_rules! fuzz_f32_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32],
            vec![w1::instruction::Instruction::F32Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32],
            vec![w2::instruction::Instruction::F32Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32],
            vec![w3::instruction::Instruction::F32Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, fmt_w1(&v1), fmt_w2(&v2), fmt_w3(&v3));
    }};
}

macro_rules! fuzz_f64_binop {
    ($label:expr, $op:ident, $a:expr, $b:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64],
            vec![w1::instruction::Instruction::F64Const($a), w1::instruction::Instruction::F64Const($b),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64],
            vec![w2::instruction::Instruction::F64Const($a), w2::instruction::Instruction::F64Const($b),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64],
            vec![w3::instruction::Instruction::F64Const($a), w3::instruction::Instruction::F64Const($b),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, fmt_w1(&v1), fmt_w2(&v2), fmt_w3(&v3));
    }};
}

macro_rules! fuzz_f64_unop {
    ($label:expr, $op:ident, $a:expr) => {{
        let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64],
            vec![w1::instruction::Instruction::F64Const($a),
                 w1::instruction::Instruction::$op, w1::instruction::Instruction::End], vec![]);
        let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64],
            vec![w2::instruction::Instruction::F64Const($a),
                 w2::instruction::Instruction::$op, w2::instruction::Instruction::End], vec![]);
        let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64],
            vec![w3::instruction::Instruction::F64Const($a),
                 w3::instruction::Instruction::$op, w3::instruction::Instruction::End], vec![]);
        compare_three!($label, fmt_w1(&v1), fmt_w2(&v2), fmt_w3(&v3));
    }};
}

// ── 1. f32 NaN propagation ──────────────────────────────────────────────────

#[test]
fn f32_nan_propagation() {
    let nan = f32::NAN;
    fuzz_f32_binop!("f32_add(NaN,1.0)", F32Add, nan, 1.0);
    fuzz_f32_binop!("f32_mul(NaN,0.0)", F32Mul, nan, 0.0);
    fuzz_f32_binop!("f32_div(0.0,0.0)", F32Div, 0.0f32, 0.0f32);
    fuzz_f32_unop!("f32_sqrt(-1.0)", F32Sqrt, -1.0f32);
}

// ── 2. f32 min/max with NaN ─────────────────────────────────────────────────

#[test]
fn f32_min_max_nan() {
    let nan = f32::NAN;
    fuzz_f32_binop!("f32_min(NaN,1.0)", F32Min, nan, 1.0);
    fuzz_f32_binop!("f32_max(NaN,1.0)", F32Max, nan, 1.0);
    fuzz_f32_binop!("f32_min(1.0,NaN)", F32Min, 1.0, nan);
    fuzz_f32_binop!("f32_max(1.0,NaN)", F32Max, 1.0, nan);
}

// ── 3. f32 signed zero ──────────────────────────────────────────────────────

#[test]
fn f32_signed_zero() {
    fuzz_f32_binop!("f32_add(0.0,-0.0)", F32Add, 0.0f32, -0.0f32);
    fuzz_f32_binop!("f32_mul(-1.0,0.0)", F32Mul, -1.0f32, 0.0f32);
    fuzz_f32_binop!("f32_div(-0.0,1.0)", F32Div, -0.0f32, 1.0f32);
}

// ── 4. f32 infinity ─────────────────────────────────────────────────────────

#[test]
fn f32_infinity() {
    let inf = f32::INFINITY;
    let neg_inf = f32::NEG_INFINITY;
    fuzz_f32_binop!("f32_add(inf,-inf)", F32Add, inf, neg_inf);
    fuzz_f32_binop!("f32_div(1.0,0.0)", F32Div, 1.0f32, 0.0f32);
    fuzz_f32_binop!("f32_div(-1.0,0.0)", F32Div, -1.0f32, 0.0f32);
}

// ── 5. f64 NaN/inf/zero counterparts ────────────────────────────────────────

#[test]
fn f64_nan_propagation() {
    let nan = f64::NAN;
    fuzz_f64_binop!("f64_add(NaN,1.0)", F64Add, nan, 1.0);
    fuzz_f64_binop!("f64_mul(NaN,0.0)", F64Mul, nan, 0.0);
    fuzz_f64_binop!("f64_div(0.0,0.0)", F64Div, 0.0f64, 0.0f64);
    fuzz_f64_unop!("f64_sqrt(-1.0)", F64Sqrt, -1.0f64);
}

#[test]
fn f64_min_max_nan() {
    let nan = f64::NAN;
    fuzz_f64_binop!("f64_min(NaN,1.0)", F64Min, nan, 1.0);
    fuzz_f64_binop!("f64_max(NaN,1.0)", F64Max, nan, 1.0);
    fuzz_f64_binop!("f64_min(1.0,NaN)", F64Min, 1.0, nan);
    fuzz_f64_binop!("f64_max(1.0,NaN)", F64Max, 1.0, nan);
}

#[test]
fn f64_signed_zero() {
    fuzz_f64_binop!("f64_add(0.0,-0.0)", F64Add, 0.0f64, -0.0f64);
    fuzz_f64_binop!("f64_mul(-1.0,0.0)", F64Mul, -1.0f64, 0.0f64);
    fuzz_f64_binop!("f64_div(-0.0,1.0)", F64Div, -0.0f64, 1.0f64);
}

#[test]
fn f64_infinity() {
    let inf = f64::INFINITY;
    let neg_inf = f64::NEG_INFINITY;
    fuzz_f64_binop!("f64_add(inf,-inf)", F64Add, inf, neg_inf);
    fuzz_f64_binop!("f64_div(1.0,0.0)", F64Div, 1.0f64, 0.0f64);
    fuzz_f64_binop!("f64_div(-1.0,0.0)", F64Div, -1.0f64, 0.0f64);
}

// ── 6. Randomized f32 arithmetic ────────────────────────────────────────────

#[test]
fn fuzz_f32_random_arith() {
    let mut rng = Lfsr64::new(0xF10A_7BE5_0000_0001);
    for i in 0..30 {
        let a = rng.next_f32();
        let b = rng.next_f32();
        let tag = |op: &str| format!("f32_{op}[{i}] a={:#010x} b={:#010x}", a.to_bits(), b.to_bits());
        fuzz_f32_binop!(&tag("add"), F32Add, a, b);
        fuzz_f32_binop!(&tag("sub"), F32Sub, a, b);
        fuzz_f32_binop!(&tag("mul"), F32Mul, a, b);
        fuzz_f32_binop!(&tag("div"), F32Div, a, b);
    }
}
