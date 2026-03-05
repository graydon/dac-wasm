use crate::compare_three;

/// Macro to build identical import entries for each crate.
macro_rules! make_import {
    ($cr:ident, $mod_name:expr, $field:expr, Function($tidx:expr)) => {
        $cr::decode_import::ImportEntry {
            module: $mod_name.into(),
            field: $field.into(),
            kind: $cr::decode_import::ImportKind::Function($tidx),
        }
    };
}

/// Macro to build a Module with imports for a single crate.
macro_rules! build_module {
    ($cr:ident,
     types: $types:expr,
     imports: $imports:expr,
     functions: $functions:expr,
     exports: $exports:expr,
     code: $code:expr $(,)?
    ) => {{
        $cr::module::Module {
            types: $types,
            imports: $imports,
            functions: $functions,
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: $exports,
            start: None,
            elements: vec![],
            code: $code,
            data: vec![],
        }
    }};
}

// ─── Test 1: Basic function import ──────────────────────────────────

#[test]
fn test_basic_function_import() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        use $cr::store::Store;

        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };

        // Pre-add a FuncInstance to the store (the "host" side).
        let mut store = Store::new();
        let host_func = FuncInstance::Local {
            type_idx: 0,
            module_idx: 99, // sentinel
            code: vec![$cr::instruction::Instruction::I32Const(7), $cr::instruction::Instruction::End],
            locals: vec![],
        };
        let func_addr = store.add_func(host_func);

        // Module declares one function import.
        let module = build_module!($cr,
            types: vec![ft],
            imports: vec![make_import!($cr, "env", "get_seven", Function(0))],
            functions: vec![],
            exports: vec![],
            code: vec![],
        );

        let inst = $cr::instantiate::instantiate(&module, &mut store, 0, &[$cr::instantiate::ImportValue::Function(func_addr)]).unwrap();
        // The imported function should be at func_addrs[0].
        assert_eq!(inst.func_addrs.len(), 1);
        assert_eq!(inst.func_addrs[0], func_addr);
        format!("{:?}", inst.func_addrs)
    }}; }
    compare_three!("basic_import", go!(w1), go!(w2), go!(w3));
}

// ─── Test 2: Imported + local functions ─────────────────────────────

#[test]
fn test_imported_plus_local_functions() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::func_instance::FuncInstance;
        use $cr::store::Store;

        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };

        let mut store = Store::new();
        // Pre-add the imported function.
        let host_func = FuncInstance::Local {
            type_idx: 0,
            module_idx: 99,
            code: vec![$cr::instruction::Instruction::I32Const(100), $cr::instruction::Instruction::End],
            locals: vec![],
        };
        let imported_addr = store.add_func(host_func);

        // Module: 1 import (type 0) + 1 local function (type 0).
        let module = build_module!($cr,
            types: vec![ft],
            imports: vec![make_import!($cr, "env", "imported", Function(0))],
            functions: vec![0],  // one local function referencing type 0
            exports: vec![],
            code: vec![$cr::decode_code::FunctionBody { locals: vec![], code: vec![0x41, 0x2A, 0x0B], parsed_instructions: None }], // i32.const 42; end
        );

        let inst = $cr::instantiate::instantiate(&module, &mut store, 0, &[$cr::instantiate::ImportValue::Function(imported_addr)]).unwrap();

        // Expect 2 func_addrs: import at index 0, local at index 1.
        assert_eq!(inst.func_addrs.len(), 2);
        assert_eq!(inst.func_addrs[0], imported_addr);
        // The local function should have a different (higher) address.
        assert!(inst.func_addrs[1] != imported_addr);
        format!("{:?}", inst.func_addrs)
    }}; }
    compare_three!("import_plus_local", go!(w1), go!(w2), go!(w3));
}

// ─── Test 3: Call imported function across modules ──────────────────

#[test]
fn test_call_imported_function() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType, ExternalKind};
        use $cr::store::Store;
        use $cr::exec::Vm;

        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };

        let mut store = Store::new();

        // --- Module A: exports "get_val" which returns i32.const 42 ---
        let module_a = build_module!($cr,
            types: vec![ft.clone()],
            imports: vec![],
            functions: vec![0],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "get_val".into(),
                kind: ExternalKind::Function,
                index: 0,
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                code: vec![0x41, 0x2A, 0x0B], // i32.const 42; end
                parsed_instructions: None,
            }],
        );
        let inst_a = $cr::instantiate::instantiate(&module_a, &mut store, 0, &[]).unwrap();

        // Get the exported function address from module A.
        let (kind, export_idx) = inst_a.find_export("get_val").unwrap();
        assert_eq!(kind, ExternalKind::Function);
        let exported_func_addr = inst_a.func_addrs[export_idx as usize];

        // --- Module B: imports "get_val", exports "call_it" which calls the import ---
        let ft_b = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft_b],
            imports: vec![make_import!($cr, "A", "get_val", Function(0))],
            functions: vec![0], // local func at module-level index 1
            exports: vec![$cr::decode_export::ExportEntry {
                name: "call_it".into(),
                kind: ExternalKind::Function,
                index: 1, // module-level index: import=0, local=1
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // call 0 (the imported function); end
                code: vec![0x10, 0x00, 0x0B],
                parsed_instructions: None,
            }],
        );
        let inst_b = $cr::instantiate::instantiate(&module_b, &mut store, 1, &[$cr::instantiate::ImportValue::Function(exported_func_addr)]).unwrap();

        // Invoke module B's "call_it".
        let (_, call_idx) = inst_b.find_export("call_it").unwrap();
        let call_addr = inst_b.func_addrs[call_idx as usize];

        let mut vm = Vm::new(store, vec![inst_a, inst_b]);
        let result = vm.invoke(call_addr, vec![]).unwrap();
        format!("{:?}", result)
    }}; }
    compare_three!("call_imported", go!(w1), go!(w2), go!(w3));
}

// ─── Test 4: Wrong number of imports → error ────────────────────────

#[test]
fn test_wrong_number_of_imports() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::store::Store;

        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };
        let mut store = Store::new();

        // Module declares one function import but we pass zero imports.
        let module = build_module!($cr,
            types: vec![ft],
            imports: vec![make_import!($cr, "env", "missing", Function(0))],
            functions: vec![],
            exports: vec![],
            code: vec![],
        );

        let result = $cr::instantiate::instantiate(&module, &mut store, 0, &[]);
        assert!(result.is_err(), "expected error for missing imports");
        format!("{:?}", result.err().unwrap())
    }}; }
    compare_three!("wrong_import_count", go!(w1), go!(w2), go!(w3));
}
