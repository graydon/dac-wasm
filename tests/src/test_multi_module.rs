use crate::compare_three;

/// Macro to build an ImportEntry for a given crate.
macro_rules! make_import {
    ($cr:ident, $mod_name:expr, $field:expr, Function($tidx:expr)) => {
        $cr::decode_import::ImportEntry {
            module: $mod_name.into(),
            field: $field.into(),
            kind: $cr::decode_import::ImportKind::Function($tidx),
        }
    };
    ($cr:ident, $mod_name:expr, $field:expr, Memory(min: $min:expr, max: $max:expr)) => {
        $cr::decode_import::ImportEntry {
            module: $mod_name.into(),
            field: $field.into(),
            kind: $cr::decode_import::ImportKind::Memory($cr::types::MemoryType {
                limits: $cr::types::Limits { min: $min, max: $max },
            }),
        }
    };
}

/// Macro to build a Module for a given crate.
macro_rules! build_module {
    ($cr:ident,
     types: $types:expr,
     imports: $imports:expr,
     functions: $functions:expr,
     memories: $memories:expr,
     exports: $exports:expr,
     code: $code:expr $(,)?
    ) => {{
        $cr::module::Module {
            types: $types,
            imports: $imports,
            functions: $functions,
            tables: vec![],
            memories: $memories,
            globals: vec![],
            exports: $exports,
            start: None,
            elements: vec![],
            code: $code,
            data: vec![],
        }
    }};
}

// ─── Test 1: Two-module function link ───────────────────────────────

#[test]
fn test_two_module_function_link() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType, ExternalKind};
        use $cr::store::Store;
        use $cr::exec::Vm;

        // Module A: exports "add_one" (i32) -> i32 = get_local 0; i32.const 1; i32.add; end
        let ft = FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] };
        let module_a = build_module!($cr,
            types: vec![ft.clone()],
            imports: vec![],
            functions: vec![0],
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "add_one".into(),
                kind: ExternalKind::Function,
                index: 0,
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // get_local 0; i32.const 1; i32.add; end
                code: vec![0x20, 0x00, 0x41, 0x01, 0x6A, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        // Module B: imports "A"::"add_one", exports "call_add" which calls it with i32.const 10.
        // B has one import (func idx 0) and one local func (func idx 1).
        let ft_b = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft.clone(), ft_b],
            imports: vec![make_import!($cr, "A", "add_one", Function(0))],
            functions: vec![1], // local func uses type index 1
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "call_add".into(),
                kind: ExternalKind::Function,
                index: 1, // import=0, local=1
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // i32.const 10; call 0; end
                code: vec![0x41, 0x0A, 0x10, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        let mut vm = Vm::new(Store::new(), vec![]);
        vm.add_module("A", &module_a).unwrap();
        let b_idx = vm.add_module("B", &module_b).unwrap();

        // Find B's "call_add" export and invoke it.
        let (_, export_idx) = vm.modules[b_idx as usize].find_export("call_add").unwrap();
        let func_addr = vm.modules[b_idx as usize].func_addrs[export_idx as usize];
        let result = vm.invoke(func_addr, vec![]).unwrap();
        // add_one(10) = 11
        format!("{:?}", result)
    }}; }
    compare_three!("two_module_func_link", go!(w1), go!(w2), go!(w3));
}

// ─── Test 2: Cross-module memory ────────────────────────────────────

#[test]
fn test_cross_module_memory() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType, ExternalKind, MemoryType, Limits};
        use $cr::store::Store;
        use $cr::exec::Vm;

        // Module A: defines memory(1 page), exports "mem" and "store_val".
        // store_val: i32.const 0; i32.const 0x42; i32.store align=2 offset=0; end
        let ft_void = FuncType { params: vec![], results: vec![] };
        let module_a = build_module!($cr,
            types: vec![ft_void],
            imports: vec![],
            functions: vec![0],
            memories: vec![MemoryType { limits: Limits { min: 1, max: None } }],
            exports: vec![
                $cr::decode_export::ExportEntry {
                    name: "mem".into(),
                    kind: ExternalKind::Memory,
                    index: 0,
                },
                $cr::decode_export::ExportEntry {
                    name: "store_val".into(),
                    kind: ExternalKind::Function,
                    index: 0,
                },
            ],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // i32.const 0; i32.const 0x42; i32.store align=2 offset=0; end
                code: vec![0x41, 0x00, 0x41, 0x42, 0x36, 0x02, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        let mut vm = Vm::new(Store::new(), vec![]);
        let a_idx = vm.add_module("A", &module_a).unwrap();

        // Invoke A's store_val to write 0x42 at offset 0.
        let (_, sv_idx) = vm.modules[a_idx as usize].find_export("store_val").unwrap();
        let sv_addr = vm.modules[a_idx as usize].func_addrs[sv_idx as usize];
        vm.invoke(sv_addr, vec![]).unwrap();

        // Module B: imports A's memory, exports "load_val" that reads i32 at offset 0.
        let ft_ret = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft_ret],
            imports: vec![make_import!($cr, "A", "mem", Memory(min: 1, max: None))],
            functions: vec![0],
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "load_val".into(),
                kind: ExternalKind::Function,
                index: 0, // no function imports, local func is idx 0
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // i32.const 0; i32.load align=2 offset=0; end
                code: vec![0x41, 0x00, 0x28, 0x02, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        let b_idx = vm.add_module("B", &module_b).unwrap();
        let (_, lv_idx) = vm.modules[b_idx as usize].find_export("load_val").unwrap();
        let lv_addr = vm.modules[b_idx as usize].func_addrs[lv_idx as usize];
        let result = vm.invoke(lv_addr, vec![]).unwrap();
        // Should read 0x42 = 66
        format!("{:?}", result)
    }}; }
    compare_three!("cross_module_memory", go!(w1), go!(w2), go!(w3));
}

// ─── Test 3: Missing export error ───────────────────────────────────

#[test]
fn test_missing_export_error() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::store::Store;
        use $cr::exec::Vm;

        // Module A: no exports.
        let module_a = build_module!($cr,
            types: vec![],
            imports: vec![],
            functions: vec![],
            memories: vec![],
            exports: vec![],
            code: vec![],
        );

        // Module B: imports "A"::"nonexistent".
        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft],
            imports: vec![make_import!($cr, "A", "nonexistent", Function(0))],
            functions: vec![],
            memories: vec![],
            exports: vec![],
            code: vec![],
        );

        let mut vm = Vm::new(Store::new(), vec![]);
        vm.add_module("A", &module_a).unwrap();
        let result = vm.add_module("B", &module_b);
        assert!(result.is_err(), "expected Trap for missing export");
        format!("{:?}", result.err().unwrap())
    }}; }
    compare_three!("missing_export_error", go!(w1), go!(w2), go!(w3));
}

// ─── Test 4: Three-module chain ─────────────────────────────────────

#[test]
fn test_three_module_chain() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType, ExternalKind};
        use $cr::store::Store;
        use $cr::exec::Vm;

        // A exports "double": (i32) -> i32 = get_local 0; get_local 0; i32.add; end
        let ft = FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] };
        let module_a = build_module!($cr,
            types: vec![ft.clone()],
            imports: vec![],
            functions: vec![0],
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "double".into(),
                kind: ExternalKind::Function,
                index: 0,
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // get_local 0; get_local 0; i32.add; end
                code: vec![0x20, 0x00, 0x20, 0x00, 0x6A, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        // B imports A::"double", re-exports it as "double_b".
        // B has one import (func idx 0) and one local func (func idx 1) that
        // calls the import and returns result.
        let ft_b = FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft.clone(), ft_b],
            imports: vec![make_import!($cr, "A", "double", Function(0))],
            functions: vec![1], // local func uses type 1
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "double_b".into(),
                kind: ExternalKind::Function,
                index: 1, // local func at module idx 1
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // get_local 0; call 0 (imported double); end
                code: vec![0x20, 0x00, 0x10, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        // C imports B::"double_b", exports "run" that calls it with i32.const 7.
        let ft_c = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_c = build_module!($cr,
            types: vec![ft.clone(), ft_c],
            imports: vec![make_import!($cr, "B", "double_b", Function(0))],
            functions: vec![1],
            memories: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "run".into(),
                kind: ExternalKind::Function,
                index: 1,
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // i32.const 7; call 0 (imported double_b); end
                code: vec![0x41, 0x07, 0x10, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
        );

        let mut vm = Vm::new(Store::new(), vec![]);
        vm.add_module("A", &module_a).unwrap();
        vm.add_module("B", &module_b).unwrap();
        let c_idx = vm.add_module("C", &module_c).unwrap();

        let (_, run_idx) = vm.modules[c_idx as usize].find_export("run").unwrap();
        let run_addr = vm.modules[c_idx as usize].func_addrs[run_idx as usize];
        let result = vm.invoke(run_addr, vec![]).unwrap();
        // double(7) = 14
        format!("{:?}", result)
    }}; }
    compare_three!("three_module_chain", go!(w1), go!(w2), go!(w3));
}
