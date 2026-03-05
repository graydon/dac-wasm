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

// 1. Simple block (empty), value after block
#[test]
fn test_simple_block() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Empty),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("simple_block", go!(w1), go!(w2), go!(w3));
}

// 2. Block with result
#[test]
fn test_block_with_result() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("block_result", go!(w1), go!(w2), go!(w3));
}

// 3. Br out of block
#[test]
fn test_br_out_of_block() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::Br(0),
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("br_block", go!(w1), go!(w2), go!(w3));
}

// 4. Nested blocks with Br
#[test]
fn test_nested_blocks_br() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::Block($cr::types::BlockType::Empty),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::Br(1),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("nested_br", go!(w1), go!(w2), go!(w3));
}

// 5. BrIf true
#[test]
fn test_brif_true() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::I32Const(1),
        $cr::instruction::Instruction::BrIf(0),
        $cr::instruction::Instruction::Drop,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("brif_true", go!(w1), go!(w2), go!(w3));
}

// 6. BrIf false
#[test]
fn test_brif_false() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::I32Const(0),
        $cr::instruction::Instruction::BrIf(0),
        $cr::instruction::Instruction::Drop,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("brif_false", go!(w1), go!(w2), go!(w3));
}

// 7. Loop: sum 3+2+1 = 6 using locals
#[test]
fn test_loop_sum() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr,
        vec![$cr::types::ValueType::I32, $cr::types::ValueType::I32],
        vec![$cr::types::ValueType::I32],
        vec![
            $cr::instruction::Instruction::Loop($cr::types::BlockType::Empty),
            $cr::instruction::Instruction::GetLocal(1),
            $cr::instruction::Instruction::GetLocal(0),
            $cr::instruction::Instruction::I32Add,
            $cr::instruction::Instruction::SetLocal(1),
            $cr::instruction::Instruction::GetLocal(0),
            $cr::instruction::Instruction::I32Const(1),
            $cr::instruction::Instruction::I32Sub,
            $cr::instruction::Instruction::TeeLocal(0),
            $cr::instruction::Instruction::BrIf(0),
            $cr::instruction::Instruction::End,
            $cr::instruction::Instruction::GetLocal(1),
            $cr::instruction::Instruction::End,
        ],
        vec![$cr::values::Value::I32(3), $cr::values::Value::I32(0)]
    ) }; }
    compare_three!("loop_sum", go!(w1), go!(w2), go!(w3));
}

// 8. If-then (true condition)
#[test]
fn test_if_true() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::I32Const(1),
        $cr::instruction::Instruction::If($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::Else,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("if_true", go!(w1), go!(w2), go!(w3));
}

// 9. If-else (false condition)
#[test]
fn test_if_false() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::I32Const(0),
        $cr::instruction::Instruction::If($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::Else,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("if_false", go!(w1), go!(w2), go!(w3));
}

// 10. If without else (Empty), false condition — body skipped
#[test]
fn test_if_empty_false() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::I32Const(7),
        $cr::instruction::Instruction::I32Const(0),
        $cr::instruction::Instruction::If($cr::types::BlockType::Empty),
        $cr::instruction::Instruction::Drop,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("if_empty_false", go!(w1), go!(w2), go!(w3));
}

// 11. Nested if inside block with br
#[test]
fn test_nested_if_br() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(1),
        $cr::instruction::Instruction::If($cr::types::BlockType::Empty),
        $cr::instruction::Instruction::I32Const(42),
        $cr::instruction::Instruction::Br(1),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("nested_if_br", go!(w1), go!(w2), go!(w3));
}

// 12. Randomized: If condition chosen by LFSR
#[test]
fn test_randomized_if() {
    let mut rng = Lfsr64::new(0xC0FFEE42);
    for round in 0..20 {
        let cond = (rng.next_u32() & 1) as i32;
        macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
            $cr::instruction::Instruction::I32Const(cond),
            $cr::instruction::Instruction::If($cr::types::BlockType::Value($cr::types::ValueType::I32)),
            $cr::instruction::Instruction::I32Const(42),
            $cr::instruction::Instruction::Else,
            $cr::instruction::Instruction::I32Const(99),
            $cr::instruction::Instruction::End,
            $cr::instruction::Instruction::End,
        ], vec![]) }; }
        compare_three!(&format!("rand_if_{}", round), go!(w1), go!(w2), go!(w3));
    }
}
