use crate::helpers::Lfsr64;
use crate::compare_three;

/// Build a VM with multiple funcs, a module instance with func_addrs and types,
/// optionally a table. Invoke func 0 with given args.
macro_rules! run_call_vm {
    ($cr:ident, types: $types:expr, funcs: $funcs:expr, func_addrs: $fa:expr, $args:expr) => {{
        use $cr::exec::Vm;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        let mut store = Store::new();
        for f in $funcs { store.funcs.push(f); }
        let mut mi = ModuleInstance::new($types);
        for a in $fa { mi.add_func_addr(a); }
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, $args)
    }};
    ($cr:ident, types: $types:expr, funcs: $funcs:expr, func_addrs: $fa:expr,
     table: $tbl:expr, table_elems: $elems:expr, $args:expr) => {{
        use $cr::exec::Vm;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        use $cr::table::Table;
        let mut store = Store::new();
        for f in $funcs { store.funcs.push(f); }
        let mut tbl = Table::new($tbl, None);
        for (i, v) in $elems { tbl.set(i, v).unwrap(); }
        store.tables.push(tbl);
        let mut mi = ModuleInstance::new($types);
        for a in $fa { mi.add_func_addr(a); }
        mi.add_table_addr(0);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, $args)
    }};
}

// ─── Call tests ──────────────────────────────────────────────────────

// 1. Simple call: func0 calls func1 which returns 42
#[test]
fn test_call_simple() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        let types = vec![
            FuncType { params: vec![], results: vec![ValueType::I32] },
            FuncType { params: vec![], results: vec![ValueType::I32] },
        ];
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![I::Call(1), I::End], locals: vec![] };
        let f1 = FuncInstance::Local { type_idx: 1, module_idx: 0, code: vec![I::I32Const(42), I::End], locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0, f1], func_addrs: vec![0, 1], vec![])
    }}; }
    compare_three!("call_simple", go!(w1), go!(w2), go!(w3));
}

// 2. Call with parameters: func0 pushes a,b then calls func1(a,b)->a+b
#[test]
fn test_call_with_params() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        let types = vec![
            FuncType { params: vec![], results: vec![ValueType::I32] },
            FuncType { params: vec![ValueType::I32, ValueType::I32], results: vec![ValueType::I32] },
        ];
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![
            I::I32Const(10), I::I32Const(32), I::Call(1), I::End,
        ], locals: vec![] };
        let f1 = FuncInstance::Local { type_idx: 1, module_idx: 0, code: vec![
            I::GetLocal(0), I::GetLocal(1), I::I32Add, I::End,
        ], locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0, f1], func_addrs: vec![0, 1], vec![])
    }}; }
    compare_three!("call_params", go!(w1), go!(w2), go!(w3));
}

// 3. Recursive countdown: func0(n) -> if n==0 return 0 else call func0(n-1)+n
#[test]
fn test_call_recursive() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType, BlockType};
        use $cr::func_instance::FuncInstance;
        use $cr::values::Value;
        // sum(n) = n + sum(n-1), sum(0) = 0  → sum(5) = 15
        let types = vec![
            FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] },
        ];
        let code = vec![
            I::GetLocal(0),
            I::I32Const(0),
            I::I32Eq,
            I::If(BlockType::Value(ValueType::I32)),
              I::I32Const(0),
            I::Else,
              I::GetLocal(0),
              I::GetLocal(0),
              I::I32Const(1),
              I::I32Sub,
              I::Call(0),
              I::I32Add,
            I::End,
            I::End,
        ];
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code, locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0], func_addrs: vec![0],
            vec![Value::I32(5)])
    }}; }
    compare_three!("call_recursive", go!(w1), go!(w2), go!(w3));
}

// 4. Call result used by caller
#[test]
fn test_call_result_used() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        let types = vec![
            FuncType { params: vec![], results: vec![ValueType::I32] },
            FuncType { params: vec![], results: vec![ValueType::I32] },
        ];
        // func0: call func1, push 100, i32_add → 142
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![
            I::Call(1), I::I32Const(100), I::I32Add, I::End,
        ], locals: vec![] };
        let f1 = FuncInstance::Local { type_idx: 1, module_idx: 0, code: vec![
            I::I32Const(42), I::End,
        ], locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0, f1], func_addrs: vec![0, 1], vec![])
    }}; }
    compare_three!("call_result_used", go!(w1), go!(w2), go!(w3));
}

// ─── BrTable tests ──────────────────────────────────────────────────

macro_rules! run_vm {
    ($cr:ident, $params:expr, $results:expr, $code:expr, $args:expr) => {{
        use $cr::exec::Vm;
        use $cr::func_instance::FuncInstance;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        use $cr::types::FuncType;
        let ft = FuncType { params: $params, results: $results };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local { type_idx: 0, module_idx: 0, code: $code, locals: vec![] });
        let mi = ModuleInstance::new(vec![ft]);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, $args)
    }};
}

// 5. BrTable index 0 → first target
#[test]
fn test_brtable_index0() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(10),
        $cr::instruction::Instruction::I32Const(0),
        $cr::instruction::Instruction::BrTable { targets: vec![0, 1], default: 1 },
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::I32Add,
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("brtable_idx0", go!(w1), go!(w2), go!(w3));
}

// 6. BrTable index 1 → second target
#[test]
fn test_brtable_index1() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(10),
        $cr::instruction::Instruction::I32Const(1),
        $cr::instruction::Instruction::BrTable { targets: vec![0, 1], default: 1 },
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::I32Add,
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("brtable_idx1", go!(w1), go!(w2), go!(w3));
}

// 7. BrTable out-of-range → default target
#[test]
fn test_brtable_default() {
    macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
        $cr::instruction::Instruction::I32Const(10),
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::BrTable { targets: vec![0, 1], default: 1 },
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::I32Const(99),
        $cr::instruction::Instruction::I32Add,
        $cr::instruction::Instruction::End,
        $cr::instruction::Instruction::End,
    ], vec![]) }; }
    compare_three!("brtable_default", go!(w1), go!(w2), go!(w3));
}

// 8. BrTable randomized indices
#[test]
fn test_brtable_random() {
    let mut rng = Lfsr64::new(0xBAADF00D);
    for round in 0..20 {
        let idx = (rng.next_u32() % 5) as i32; // 0..4, targets has 3 entries so 3,4 → default
        macro_rules! go { ($cr:ident) => { run_vm!($cr, vec![], vec![$cr::types::ValueType::I32], vec![
            $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
            $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
            $cr::instruction::Instruction::Block($cr::types::BlockType::Value($cr::types::ValueType::I32)),
            $cr::instruction::Instruction::I32Const(round),
            $cr::instruction::Instruction::I32Const(idx),
            $cr::instruction::Instruction::BrTable { targets: vec![0, 1, 2], default: 2 },
            $cr::instruction::Instruction::End,
            $cr::instruction::Instruction::I32Const(100),
            $cr::instruction::Instruction::I32Add,
            $cr::instruction::Instruction::End,
            $cr::instruction::Instruction::I32Const(200),
            $cr::instruction::Instruction::I32Add,
            $cr::instruction::Instruction::End,
            $cr::instruction::Instruction::End,
        ], vec![]) }; }
        compare_three!(&format!("brtable_rand_{}", round), go!(w1), go!(w2), go!(w3));
    }
}

// ─── CallIndirect tests ─────────────────────────────────────────────

// 9. CallIndirect: table lookup and call
#[test]
fn test_call_indirect() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        let types = vec![
            FuncType { params: vec![], results: vec![ValueType::I32] },
            FuncType { params: vec![], results: vec![ValueType::I32] },
        ];
        // func0: push table index 0, call_indirect type 1
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![
            I::I32Const(0), I::CallIndirect(1), I::End,
        ], locals: vec![] };
        let f1 = FuncInstance::Local { type_idx: 1, module_idx: 0, code: vec![
            I::I32Const(77), I::End,
        ], locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0, f1], func_addrs: vec![0, 1],
            table: 4, table_elems: vec![(0u32, Some(1u32))], vec![])
    }}; }
    compare_three!("call_indirect", go!(w1), go!(w2), go!(w3));
}

// 10. CallIndirect type mismatch → trap
#[test]
fn test_call_indirect_type_mismatch() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        let types = vec![
            FuncType { params: vec![], results: vec![ValueType::I32] },
            // type 1 expects (i32)->i32, but func1 actually has type 0 (()->i32)
            FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] },
        ];
        let f0 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![
            I::I32Const(0), I::CallIndirect(1), I::End,
        ], locals: vec![] };
        // func1 has type_idx 0: ()->i32, but call_indirect expects type 1: (i32)->i32
        let f1 = FuncInstance::Local { type_idx: 0, module_idx: 0, code: vec![
            I::I32Const(77), I::End,
        ], locals: vec![] };
        run_call_vm!($cr, types: types, funcs: vec![f0, f1], func_addrs: vec![0, 1],
            table: 4, table_elems: vec![(0u32, Some(1u32))], vec![])
    }}; }
    compare_three!("call_indirect_mismatch", go!(w1), go!(w2), go!(w3));
}
