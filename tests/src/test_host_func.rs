use crate::compare_three;

/// Construct a `FuncInstance::Host` for each crate, handling w1's extra `module_idx` field.
macro_rules! make_host_func {
    (w1, type_idx: $ty:expr, host_index: $hi:expr, name: $name:expr) => {
        w1::func_instance::FuncInstance::Host {
            type_idx: $ty,
            module_idx: 0,
            host_index: $hi,
            name: $name.into(),
        }
    };
    (w2, type_idx: $ty:expr, host_index: $hi:expr, name: $name:expr) => {
        w2::func_instance::FuncInstance::Host {
            type_idx: $ty,
            host_index: $hi,
            name: $name.into(),
        }
    };
    (w3, type_idx: $ty:expr, host_index: $hi:expr, name: $name:expr) => {
        w3::func_instance::FuncInstance::Host {
            type_idx: $ty,
            host_index: $hi,
            name: $name.into(),
        }
    };
}

/// Build a VM with a host func registered, a store containing the given FuncInstance entries,
/// a module instance with the given types and func addrs, then invoke func_addr 0 with args.
macro_rules! build_host_vm {
    ($cr:ident, types: $types:expr, funcs: $funcs:expr,
     func_addrs: $fa:expr, host_fns: $hfs:expr, args: $args:expr) => {{
        use $cr::exec::Vm;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        let mut store = Store::new();
        for f in $funcs {
            store.funcs.push(f);
        }
        let mut mi = ModuleInstance::new($types);
        for a in $fa {
            mi.add_func_addr(a);
        }
        let mut vm = Vm::new(store, vec![mi]);
        for hf in $hfs {
            vm.register_host_func(hf);
        }
        vm.invoke(0, $args)
    }};
}

// ─── 1. Basic host function returning I32(42) with no args ──────────

#[test]
fn test_host_func_basic() {
    macro_rules! go {
        ($cr:ident) => {{
            use $cr::types::FuncType;
            use $cr::values::Value;
            let types = vec![FuncType {
                params: vec![],
                results: vec![$cr::types::ValueType::I32],
            }];
            let hf: Box<dyn Fn(&[$cr::values::Value]) -> Result<Vec<$cr::values::Value>, $cr::trap::Trap>> =
                Box::new(|_args| Ok(vec![Value::I32(42)]));
            let host_fi = make_host_func!($cr, type_idx: 0, host_index: 0, name: "const42");
            build_host_vm!($cr,
                types: types,
                funcs: vec![host_fi],
                func_addrs: vec![0u32],
                host_fns: vec![hf],
                args: vec![])
        }};
    }
    let r1 = go!(w1);
    let r2 = go!(w2);
    let r3 = go!(w3);
    compare_three!("host_basic", r1, r2, r3);
    assert_eq!(
        format!("{:?}", r1.unwrap()),
        format!("{:?}", vec![w1::values::Value::I32(42)])
    );
}

// ─── 2. Host function with args (sum of two I32) ────────────────────

#[test]
fn test_host_func_with_args() {
    macro_rules! go {
        ($cr:ident) => {{
            use $cr::types::{FuncType, ValueType};
            use $cr::values::Value;
            // type 0: (i32, i32) -> i32  — the host func type
            // type 1: (i32, i32) -> i32  — the local wrapper
            let types = vec![
                FuncType { params: vec![ValueType::I32, ValueType::I32], results: vec![ValueType::I32] },
                FuncType { params: vec![ValueType::I32, ValueType::I32], results: vec![ValueType::I32] },
            ];
            let hf: Box<dyn Fn(&[$cr::values::Value]) -> Result<Vec<$cr::values::Value>, $cr::trap::Trap>> =
                Box::new(|args| {
                    if let (Value::I32(a), Value::I32(b)) = (&args[0], &args[1]) {
                        Ok(vec![Value::I32(a + b)])
                    } else {
                        Err($cr::trap::Trap::Other("bad args".into()))
                    }
                });
            let host_fi = make_host_func!($cr, type_idx: 0, host_index: 0, name: "add");
            // Local func (addr 1, type 1): get_local 0, get_local 1, call 0 (host), end
            use $cr::instruction::Instruction as I;
            use $cr::func_instance::FuncInstance;
            let local_fn = FuncInstance::Local {
                type_idx: 1,
                module_idx: 0,
                code: vec![I::GetLocal(0), I::GetLocal(1), I::Call(0), I::End],
                locals: vec![],
            };
            // Store order: [0] = host, [1] = local
            // We invoke func_addr index 1 (the local wrapper)
            use $cr::exec::Vm;
            use $cr::module_instance::ModuleInstance;
            use $cr::store::Store;
            let mut store = Store::new();
            store.funcs.push(host_fi);
            store.funcs.push(local_fn);
            let mut mi = ModuleInstance::new(types);
            mi.add_func_addr(0); // func idx 0 -> store addr 0 (host)
            mi.add_func_addr(1); // func idx 1 -> store addr 1 (local)
            let mut vm = Vm::new(store, vec![mi]);
            vm.register_host_func(hf);
            vm.invoke(1, vec![Value::I32(10), Value::I32(32)])
        }};
    }
    let r1 = go!(w1);
    let r2 = go!(w2);
    let r3 = go!(w3);
    compare_three!("host_with_args", r1, r2, r3);
    assert_eq!(
        format!("{:?}", r1.unwrap()),
        format!("{:?}", vec![w1::values::Value::I32(42)])
    );
}

// ─── 3. Host function that traps ─────────────────────────────────────

#[test]
fn test_host_func_traps() {
    macro_rules! go {
        ($cr:ident) => {{
            use $cr::types::FuncType;
            use $cr::values::Value;
            let types = vec![FuncType {
                params: vec![],
                results: vec![],
            }];
            let hf: Box<dyn Fn(&[$cr::values::Value]) -> Result<Vec<$cr::values::Value>, $cr::trap::Trap>> =
                Box::new(|_args| Err($cr::trap::Trap::Unreachable));
            let host_fi = make_host_func!($cr, type_idx: 0, host_index: 0, name: "boom");
            build_host_vm!($cr,
                types: types,
                funcs: vec![host_fi],
                func_addrs: vec![0u32],
                host_fns: vec![hf],
                args: vec![])
        }};
    }
    let r1 = go!(w1);
    let r2 = go!(w2);
    let r3 = go!(w3);
    assert!(r1.is_err(), "w1 should trap");
    assert!(r2.is_err(), "w2 should trap");
    assert!(r3.is_err(), "w3 should trap");
    compare_three!(
        "host_trap",
        format!("{}", r1.unwrap_err()),
        format!("{}", r2.unwrap_err()),
        format!("{}", r3.unwrap_err())
    );
}

// ─── 4. Host function called from wasm (imported func) ──────────────

#[test]
fn test_host_func_called_from_wasm() {
    macro_rules! go {
        ($cr:ident) => {{
            use $cr::exec::Vm;
            use $cr::func_instance::FuncInstance;
            use $cr::instruction::Instruction as I;
            use $cr::module_instance::ModuleInstance;
            use $cr::store::Store;
            use $cr::types::{FuncType, ValueType};
            use $cr::values::Value;

            // Type 0: () -> i32 — shared by host and local wrapper
            let types = vec![FuncType {
                params: vec![],
                results: vec![ValueType::I32],
            }];

            // Host func: returns I32(7)
            let hf: Box<dyn Fn(&[$cr::values::Value]) -> Result<Vec<$cr::values::Value>, $cr::trap::Trap>> =
                Box::new(|_args| Ok(vec![Value::I32(7)]));
            let host_fi = make_host_func!($cr, type_idx: 0, host_index: 0, name: "get_seven");

            // Local func (idx 1): calls func idx 0 (the host import) and returns its result
            let local_fn = FuncInstance::Local {
                type_idx: 0,
                module_idx: 0,
                code: vec![I::Call(0), I::End],
                locals: vec![],
            };

            let mut store = Store::new();
            store.funcs.push(host_fi);  // store addr 0
            store.funcs.push(local_fn); // store addr 1
            let mut mi = ModuleInstance::new(types);
            mi.add_func_addr(0); // func idx 0 -> host
            mi.add_func_addr(1); // func idx 1 -> local
            let mut vm = Vm::new(store, vec![mi]);
            vm.register_host_func(hf);
            // Invoke the local wrapper (store addr 1)
            vm.invoke(1, vec![])
        }};
    }
    let r1 = go!(w1);
    let r2 = go!(w2);
    let r3 = go!(w3);
    compare_three!("host_from_wasm", r1, r2, r3);
    assert_eq!(
        format!("{:?}", r1.unwrap()),
        format!("{:?}", vec![w1::values::Value::I32(7)])
    );
}
