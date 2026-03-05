use crate::compare_three;

/// Helper: build a Vm, optionally with globals and a start func, then run_start
/// and return (run_start result, global values).
macro_rules! build_and_run_start {
    ($cr:ident, funcs: $funcs:expr, types: $types:expr,
     func_addrs: $fa:expr, globals: $globals:expr,
     global_addrs: $ga:expr, start: $start:expr) => {{
        use $cr::exec::Vm;
        use $cr::global::GlobalInstance;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        let mut store = Store::new();
        for f in $funcs { store.funcs.push(f); }
        for g in $globals { store.globals.push(g); }
        let mut mi = ModuleInstance::new($types);
        for a in $fa { mi.add_func_addr(a); }
        for a in $ga { mi.add_global_addr(a); }
        let start_opt: Option<u32> = $start;
        if let Some(s) = start_opt { mi.set_start(s); }
        let mut vm = Vm::new(store, vec![mi]);
        let res = vm.run_start(0);
        let gvals: Vec<String> = $ga.iter()
            .map(|&idx: &u32| format!("{:?}", vm.store().global(idx).unwrap().get()))
            .collect();
        (res, gvals)
    }};
}

/// Helper: invoke with recursion to test call stack depth.
macro_rules! run_recursive_vm {
    ($cr:ident) => {{
        use $cr::exec::Vm;
        use $cr::func_instance::FuncInstance;
        use $cr::instruction::Instruction as I;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        use $cr::types::FuncType;
        // func 0: calls itself unconditionally
        let types = vec![
            FuncType { params: vec![], results: vec![] },
        ];
        let f0 = FuncInstance::Local {
            type_idx: 0, module_idx: 0,
            code: vec![I::Call(0), I::End],
            locals: vec![],
        };
        let mut store = Store::new();
        store.funcs.push(f0);
        let mut mi = ModuleInstance::new(types);
        mi.add_func_addr(0);
        let mut vm = Vm::new(store, vec![mi]);
        vm.invoke(0, vec![])
    }};
}

// ─── 1. Call stack depth guard ───────────────────────────────────────

#[test]
fn test_call_stack_exhausted() {
    let r1 = run_recursive_vm!(w1);
    let r2 = run_recursive_vm!(w2);
    let r3 = run_recursive_vm!(w3);

    // All must be Err
    assert!(r1.is_err(), "w1 should trap");
    assert!(r2.is_err(), "w2 should trap");
    assert!(r3.is_err(), "w3 should trap");

    compare_three!(
        "call_stack_exhausted",
        format!("{}", r1.clone().unwrap_err()),
        format!("{}", r2.unwrap_err()),
        format!("{}", r3.unwrap_err())
    );
    // Verify it's specifically the right trap
    assert_eq!(format!("{}", r1.unwrap_err()), "call stack exhausted");
}

// ─── 2. Start function writes to global ──────────────────────────────

#[test]
fn test_start_function_sets_global() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::func_instance::FuncInstance;
        use $cr::global::GlobalInstance;
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        // func 0: set global 0 to 99
        let types = vec![
            FuncType { params: vec![], results: vec![] },
        ];
        let f0 = FuncInstance::Local {
            type_idx: 0, module_idx: 0,
            code: vec![I::I32Const(99), I::SetGlobal(0), I::End],
            locals: vec![],
        };
        let globals = vec![GlobalInstance::new(Value::I32(0), true)];
        build_and_run_start!($cr,
            funcs: vec![f0], types: types,
            func_addrs: vec![0u32], globals: globals,
            global_addrs: vec![0u32], start: Some(0))
    }}; }
    let (r1, g1) = go!(w1);
    let (r2, g2) = go!(w2);
    let (r3, g3) = go!(w3);

    compare_three!("start_func_result", r1, r2, r3);
    compare_three!("start_func_global", g1, g2, g3);
    // Verify the global was actually changed
    assert_eq!(g1, vec!["I32(99)"]);
}

// ─── 3. No start function ────────────────────────────────────────────

#[test]
fn test_no_start_function() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::func_instance::FuncInstance;
        use $cr::global::GlobalInstance;
        use $cr::instruction::Instruction as I;
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let types = vec![
            FuncType { params: vec![], results: vec![] },
        ];
        let f0 = FuncInstance::Local {
            type_idx: 0, module_idx: 0,
            code: vec![I::I32Const(99), I::SetGlobal(0), I::End],
            locals: vec![],
        };
        let globals = vec![GlobalInstance::new(Value::I32(0), true)];
        build_and_run_start!($cr,
            funcs: vec![f0], types: types,
            func_addrs: vec![0u32], globals: globals,
            global_addrs: vec![0u32], start: None)
    }}; }
    let (r1, g1) = go!(w1);
    let (r2, g2) = go!(w2);
    let (r3, g3) = go!(w3);

    compare_three!("no_start_result", r1, r2, r3);
    compare_three!("no_start_global", g1, g2, g3);
    // Global should remain at initial value
    assert_eq!(g1, vec!["I32(0)"]);
    assert!(r1.is_ok());
}
