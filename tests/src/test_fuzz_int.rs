/// Randomized differential tests for i32/i64 integer operations across w1, w2, w3.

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

macro_rules! fuzz_i32_binop {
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

macro_rules! fuzz_i64_binop {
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

// ── 1. Randomized i32 arithmetic ────────────────────────────────────────────

#[test]
fn fuzz_i32_arith() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_1234_5678);
    for i in 0..50 {
        let a = rng.next_i32();
        let b = rng.next_i32();
        let tag = |op: &str| format!("i32_{op}[{i}] a={a} b={b}");
        fuzz_i32_binop!(&tag("add"), I32Add, a, b);
        fuzz_i32_binop!(&tag("sub"), I32Sub, a, b);
        fuzz_i32_binop!(&tag("mul"), I32Mul, a, b);
        if b != 0 {
            // Avoid signed overflow trap: i32::MIN / -1
            if !(a == i32::MIN && b == -1) {
                fuzz_i32_binop!(&tag("div_s"), I32DivS, a, b);
            }
            fuzz_i32_binop!(&tag("div_u"), I32DivU, a, b);
            fuzz_i32_binop!(&tag("rem_s"), I32RemS, a, b);
            fuzz_i32_binop!(&tag("rem_u"), I32RemU, a, b);
        }
    }
}

// ── 2. i32 edge cases ───────────────────────────────────────────────────────

#[test]
fn fuzz_i32_edge_cases() {
    let edges: &[i32] = &[0, 1, -1, i32::MIN, i32::MAX];
    for &a in edges {
        for &b in edges {
            let tag = |op: &str| format!("i32_{op} a={a} b={b}");
            fuzz_i32_binop!(&tag("add"), I32Add, a, b);
            fuzz_i32_binop!(&tag("sub"), I32Sub, a, b);
            fuzz_i32_binop!(&tag("mul"), I32Mul, a, b);
        }
    }
    // i32::MIN / -1 should trap — compare trap results across all three
    fuzz_i32_binop!("i32_divs_min_neg1", I32DivS, i32::MIN, -1);
    // div by zero should trap
    fuzz_i32_binop!("i32_divs_by_zero", I32DivS, 1, 0);
    fuzz_i32_binop!("i32_divu_by_zero", I32DivU, 1, 0);
    fuzz_i32_binop!("i32_rems_by_zero", I32RemS, 1, 0);
    fuzz_i32_binop!("i32_remu_by_zero", I32RemU, 1, 0);
}

// ── 3. Randomized i32 shifts/rotates ────────────────────────────────────────

#[test]
fn fuzz_i32_shifts() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_0000_0001);
    for i in 0..50 {
        let val = rng.next_i32();
        // Mix in shift amounts ≥ 32 to exercise masking behaviour
        let shift = if i % 5 == 0 { 32 + (rng.next_u32() % 32) as i32 } else { (rng.next_u32() % 64) as i32 };
        let tag = |op: &str| format!("i32_{op}[{i}] val={val} shift={shift}");
        fuzz_i32_binop!(&tag("shl"),   I32Shl,  val, shift);
        fuzz_i32_binop!(&tag("shr_s"), I32ShrS, val, shift);
        fuzz_i32_binop!(&tag("shr_u"), I32ShrU, val, shift);
        fuzz_i32_binop!(&tag("rotl"),  I32Rotl, val, shift);
        fuzz_i32_binop!(&tag("rotr"),  I32Rotr, val, shift);
    }
}

// ── 4. Randomized i64 arithmetic ────────────────────────────────────────────

#[test]
fn fuzz_i64_arith() {
    let mut rng = Lfsr64::new(0x0123_4567_89AB_CDEF);
    for i in 0..50 {
        let a = rng.next_i64();
        let b = rng.next_i64();
        let tag = |op: &str| format!("i64_{op}[{i}] a={a} b={b}");
        fuzz_i64_binop!(&tag("add"), I64Add, a, b);
        fuzz_i64_binop!(&tag("sub"), I64Sub, a, b);
        fuzz_i64_binop!(&tag("mul"), I64Mul, a, b);
        if b != 0 {
            if !(a == i64::MIN && b == -1) {
                fuzz_i64_binop!(&tag("div_s"), I64DivS, a, b);
            }
            fuzz_i64_binop!(&tag("div_u"), I64DivU, a, b);
            fuzz_i64_binop!(&tag("rem_s"), I64RemS, a, b);
            fuzz_i64_binop!(&tag("rem_u"), I64RemU, a, b);
        }
    }
}

// ── 5. i64 edge cases ───────────────────────────────────────────────────────

#[test]
fn fuzz_i64_edge_cases() {
    let edges: &[i64] = &[0, 1, -1, i64::MIN, i64::MAX];
    for &a in edges {
        for &b in edges {
            let tag = |op: &str| format!("i64_{op} a={a} b={b}");
            fuzz_i64_binop!(&tag("add"), I64Add, a, b);
            fuzz_i64_binop!(&tag("sub"), I64Sub, a, b);
            fuzz_i64_binop!(&tag("mul"), I64Mul, a, b);
        }
    }
    // i64::MIN / -1 should trap
    fuzz_i64_binop!("i64_divs_min_neg1", I64DivS, i64::MIN, -1i64);
    // div by zero should trap
    fuzz_i64_binop!("i64_divs_by_zero", I64DivS, 1i64, 0i64);
    fuzz_i64_binop!("i64_divu_by_zero", I64DivU, 1i64, 0i64);
    fuzz_i64_binop!("i64_rems_by_zero", I64RemS, 1i64, 0i64);
    fuzz_i64_binop!("i64_remu_by_zero", I64RemU, 1i64, 0i64);
}
