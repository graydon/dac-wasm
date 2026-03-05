use crate::helpers::Lfsr64;
use crate::compare_three;

/// Helper: build a store with one Local func, a module instance with one FuncType,
/// create a Vm, invoke func 0 with the given args, return the Result.
macro_rules! run_vm {
    ($crate_name:ident, $params:expr, $results:expr, $code:expr, $args:expr) => {{
        use $crate_name::exec::Vm;
        use $crate_name::func_instance::FuncInstance;
        use $crate_name::module_instance::ModuleInstance;
        use $crate_name::store::Store;
        use $crate_name::types::FuncType;

        let ft = FuncType { params: $params, results: $results };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local {
            type_idx: 0,
            module_idx: 0,
            code: $code,
            locals: vec![],
        });
        let mi = ModuleInstance::new(vec![ft]);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, $args)
    }};
}

#[test]
fn test_i32_const() {
    let p: Vec<u8> = vec![];
    let r1 = |_: &str| { vec![w1::types::ValueType::I32] };
    let r2 = |_: &str| { vec![w2::types::ValueType::I32] };
    let r3 = |_: &str| { vec![w3::types::ValueType::I32] };
    let v1 = run_vm!(w1, vec![], r1(""), vec![w1::instruction::Instruction::I32Const(42), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], r2(""), vec![w2::instruction::Instruction::I32Const(42), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], r3(""), vec![w3::instruction::Instruction::I32Const(42), w3::instruction::Instruction::End], vec![]);
    compare_three!("i32_const", v1, v2, v3);
}

#[test]
fn test_i64_const() {
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I64], vec![w1::instruction::Instruction::I64Const(999), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I64], vec![w2::instruction::Instruction::I64Const(999), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I64], vec![w3::instruction::Instruction::I64Const(999), w3::instruction::Instruction::End], vec![]);
    compare_three!("i64_const", v1, v2, v3);
}

#[test]
fn test_f32_const() {
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F32], vec![w1::instruction::Instruction::F32Const(3.14), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F32], vec![w2::instruction::Instruction::F32Const(3.14), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F32], vec![w3::instruction::Instruction::F32Const(3.14), w3::instruction::Instruction::End], vec![]);
    compare_three!("f32_const", v1, v2, v3);
}

#[test]
fn test_f64_const() {
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::F64], vec![w1::instruction::Instruction::F64Const(2.718), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::F64], vec![w2::instruction::Instruction::F64Const(2.718), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::F64], vec![w3::instruction::Instruction::F64Const(2.718), w3::instruction::Instruction::End], vec![]);
    compare_three!("f64_const", v1, v2, v3);
}

#[test]
fn test_nop_then_const() {
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32], vec![w1::instruction::Instruction::Nop, w1::instruction::Instruction::I32Const(7), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32], vec![w2::instruction::Instruction::Nop, w2::instruction::Instruction::I32Const(7), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32], vec![w3::instruction::Instruction::Nop, w3::instruction::Instruction::I32Const(7), w3::instruction::Instruction::End], vec![]);
    compare_three!("nop_then_const", v1, v2, v3);
}

#[test]
fn test_unreachable() {
    let v1 = run_vm!(w1, vec![], vec![], vec![w1::instruction::Instruction::Unreachable, w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![], vec![w2::instruction::Instruction::Unreachable, w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![], vec![w3::instruction::Instruction::Unreachable, w3::instruction::Instruction::End], vec![]);
    compare_three!("unreachable", v1, v2, v3);
}

#[test]
fn test_drop() {
    // Push two i32s, drop one, return the other.
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(10), w1::instruction::Instruction::I32Const(20), w1::instruction::Instruction::Drop, w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(10), w2::instruction::Instruction::I32Const(20), w2::instruction::Instruction::Drop, w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(10), w3::instruction::Instruction::I32Const(20), w3::instruction::Instruction::Drop, w3::instruction::Instruction::End], vec![]);
    compare_three!("drop", v1, v2, v3);
}

#[test]
fn test_select_true() {
    // select with c != 0 picks val1
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(100), w1::instruction::Instruction::I32Const(200), w1::instruction::Instruction::I32Const(1), w1::instruction::Instruction::Select, w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(100), w2::instruction::Instruction::I32Const(200), w2::instruction::Instruction::I32Const(1), w2::instruction::Instruction::Select, w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(100), w3::instruction::Instruction::I32Const(200), w3::instruction::Instruction::I32Const(1), w3::instruction::Instruction::Select, w3::instruction::Instruction::End], vec![]);
    compare_three!("select_true", v1, v2, v3);
}

#[test]
fn test_select_false() {
    // select with c == 0 picks val2
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(100), w1::instruction::Instruction::I32Const(200), w1::instruction::Instruction::I32Const(0), w1::instruction::Instruction::Select, w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(100), w2::instruction::Instruction::I32Const(200), w2::instruction::Instruction::I32Const(0), w2::instruction::Instruction::Select, w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(100), w3::instruction::Instruction::I32Const(200), w3::instruction::Instruction::I32Const(0), w3::instruction::Instruction::Select, w3::instruction::Instruction::End], vec![]);
    compare_three!("select_false", v1, v2, v3);
}

#[test]
fn test_get_local() {
    // Func takes one i32 param, returns it via get_local 0
    let v1 = run_vm!(w1, vec![w1::types::ValueType::I32], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::GetLocal(0), w1::instruction::Instruction::End], vec![w1::values::Value::I32(55)]);
    let v2 = run_vm!(w2, vec![w2::types::ValueType::I32], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::GetLocal(0), w2::instruction::Instruction::End], vec![w2::values::Value::I32(55)]);
    let v3 = run_vm!(w3, vec![w3::types::ValueType::I32], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::GetLocal(0), w3::instruction::Instruction::End], vec![w3::values::Value::I32(55)]);
    compare_three!("get_local", v1, v2, v3);
}

#[test]
fn test_set_local_get_local() {
    // Func takes one i32 param, sets local 0 to 77, then returns it
    let v1 = run_vm!(w1, vec![w1::types::ValueType::I32], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(77), w1::instruction::Instruction::SetLocal(0), w1::instruction::Instruction::GetLocal(0), w1::instruction::Instruction::End],
        vec![w1::values::Value::I32(0)]);
    let v2 = run_vm!(w2, vec![w2::types::ValueType::I32], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(77), w2::instruction::Instruction::SetLocal(0), w2::instruction::Instruction::GetLocal(0), w2::instruction::Instruction::End],
        vec![w2::values::Value::I32(0)]);
    let v3 = run_vm!(w3, vec![w3::types::ValueType::I32], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(77), w3::instruction::Instruction::SetLocal(0), w3::instruction::Instruction::GetLocal(0), w3::instruction::Instruction::End],
        vec![w3::values::Value::I32(0)]);
    compare_three!("set_local_get_local", v1, v2, v3);
}

#[test]
fn test_tee_local() {
    // tee_local sets local without popping — value stays on stack for return
    let v1 = run_vm!(w1, vec![w1::types::ValueType::I32], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(88), w1::instruction::Instruction::TeeLocal(0), w1::instruction::Instruction::End],
        vec![w1::values::Value::I32(0)]);
    let v2 = run_vm!(w2, vec![w2::types::ValueType::I32], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(88), w2::instruction::Instruction::TeeLocal(0), w2::instruction::Instruction::End],
        vec![w2::values::Value::I32(0)]);
    let v3 = run_vm!(w3, vec![w3::types::ValueType::I32], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(88), w3::instruction::Instruction::TeeLocal(0), w3::instruction::Instruction::End],
        vec![w3::values::Value::I32(0)]);
    compare_three!("tee_local", v1, v2, v3);
}

#[test]
fn test_return_early() {
    // Push value then return before End
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(33), w1::instruction::Instruction::Return, w1::instruction::Instruction::I32Const(99), w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(33), w2::instruction::Instruction::Return, w2::instruction::Instruction::I32Const(99), w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(33), w3::instruction::Instruction::Return, w3::instruction::Instruction::I32Const(99), w3::instruction::Instruction::End], vec![]);
    compare_three!("return_early", v1, v2, v3);
}

#[test]
fn test_multiple_const_drop() {
    // Push 3, drop 2, return top
    let v1 = run_vm!(w1, vec![], vec![w1::types::ValueType::I32],
        vec![w1::instruction::Instruction::I32Const(1), w1::instruction::Instruction::I32Const(2), w1::instruction::Instruction::I32Const(3),
             w1::instruction::Instruction::Drop, w1::instruction::Instruction::Drop, w1::instruction::Instruction::End], vec![]);
    let v2 = run_vm!(w2, vec![], vec![w2::types::ValueType::I32],
        vec![w2::instruction::Instruction::I32Const(1), w2::instruction::Instruction::I32Const(2), w2::instruction::Instruction::I32Const(3),
             w2::instruction::Instruction::Drop, w2::instruction::Instruction::Drop, w2::instruction::Instruction::End], vec![]);
    let v3 = run_vm!(w3, vec![], vec![w3::types::ValueType::I32],
        vec![w3::instruction::Instruction::I32Const(1), w3::instruction::Instruction::I32Const(2), w3::instruction::Instruction::I32Const(3),
             w3::instruction::Instruction::Drop, w3::instruction::Instruction::Drop, w3::instruction::Instruction::End], vec![]);
    compare_three!("multiple_const_drop", v1, v2, v3);
}

#[test]
fn test_randomized_const_drop() {
    // Use Lfsr64 to generate random i32 const/drop sequences.
    // We push N random consts, drop all but one, and return it.
    let mut rng = Lfsr64::new(0xDEAD_BEEF);
    for round in 0..20 {
        let n = (rng.next() % 5) as usize + 2; // 2..6 consts
        let keep_idx = (rng.next() as usize) % n; // which one survives
        let vals: Vec<i32> = (0..n).map(|_| rng.next_i32()).collect();

        // Build instructions: push all, then rearrange so that only vals[keep_idx] remains.
        // Strategy: push all N, then drop (n-1) from top. The surviving value is the bottom one
        // which is vals[0]. To make it interesting, we push vals[keep_idx] last by reordering.
        let mut ordered = Vec::new();
        // Push the keeper first (it'll be at the bottom of the sub-stack)
        ordered.push(vals[keep_idx]);
        for (i, &v) in vals.iter().enumerate() {
            if i != keep_idx {
                ordered.push(v);
            }
        }

        macro_rules! build_and_run {
            ($cr:ident) => {{
                let mut code: Vec<$cr::instruction::Instruction> = Vec::new();
                for &v in &ordered {
                    code.push($cr::instruction::Instruction::I32Const(v));
                }
                for _ in 0..(n - 1) {
                    code.push($cr::instruction::Instruction::Drop);
                }
                code.push($cr::instruction::Instruction::End);
                run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], code, vec![])
            }};
        }

        let v1 = build_and_run!(w1);
        let v2 = build_and_run!(w2);
        let v3 = build_and_run!(w3);
        compare_three!(&format!("rand_const_drop_{}", round), v1, v2, v3);
    }
}
