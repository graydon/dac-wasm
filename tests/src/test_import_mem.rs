use crate::compare_three;

/// Macro to build identical import entries for each crate, supporting all ImportKind variants.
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
    ($cr:ident, $mod_name:expr, $field:expr, Table(min: $min:expr, max: $max:expr)) => {
        $cr::decode_import::ImportEntry {
            module: $mod_name.into(),
            field: $field.into(),
            kind: $cr::decode_import::ImportKind::Table($cr::types::TableType {
                element_type: $cr::types::ElemType::FuncRef,
                limits: $cr::types::Limits { min: $min, max: $max },
            }),
        }
    };
    ($cr:ident, $mod_name:expr, $field:expr, Global(vt: $vt:ident, mutable: $mut:expr)) => {
        $cr::decode_import::ImportEntry {
            module: $mod_name.into(),
            field: $field.into(),
            kind: $cr::decode_import::ImportKind::Global($cr::types::GlobalType {
                value_type: $cr::types::ValueType::$vt,
                mutable_: $mut,
            }),
        }
    };
}

/// Helper macro to build a Module for a single crate.
macro_rules! build_module {
    ($cr:ident,
     types: $types:expr,
     imports: $imports:expr,
     functions: $functions:expr,
     tables: $tables:expr,
     memories: $memories:expr,
     globals: $globals:expr,
     exports: $exports:expr,
     code: $code:expr,
     data: $data:expr $(,)?
    ) => {{
        $cr::module::Module {
            types: $types,
            imports: $imports,
            functions: $functions,
            tables: $tables,
            memories: $memories,
            globals: $globals,
            exports: $exports,
            start: None,
            elements: vec![],
            code: $code,
            data: $data,
        }
    }};
}

// ─── Test 1: Memory import ──────────────────────────────────────────

#[test]
fn test_memory_import() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::memory::Memory;
        use $cr::store::Store;

        let mut store = Store::new();
        let mem = Memory::new(1, Some(4));
        let mem_addr = store.add_memory(mem);

        let module = build_module!($cr,
            types: vec![],
            imports: vec![make_import!($cr, "env", "mem", Memory(min: 1, max: Some(4)))],
            functions: vec![],
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![],
            code: vec![],
            data: vec![],
        );

        let inst = $cr::instantiate::instantiate(
            &module, &mut store, 0,
            &[$cr::instantiate::ImportValue::Memory(mem_addr)],
        ).unwrap();

        assert_eq!(inst.memory_addrs.len(), 1);
        assert_eq!(inst.memory_addr(0), Some(mem_addr));
        format!("{:?}", inst.memory_addrs)
    }}; }
    compare_three!("memory_import", go!(w1), go!(w2), go!(w3));
}

// ─── Test 2: Global import ──────────────────────────────────────────

#[test]
fn test_global_import() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::global::GlobalInstance;
        use $cr::values::Value;
        use $cr::store::Store;

        let mut store = Store::new();
        let global = GlobalInstance::new(Value::I32(99), false);
        let global_addr = store.add_global(global);

        let module = build_module!($cr,
            types: vec![],
            imports: vec![make_import!($cr, "env", "g", Global(vt: I32, mutable: false))],
            functions: vec![],
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![],
            code: vec![],
            data: vec![],
        );

        let inst = $cr::instantiate::instantiate(
            &module, &mut store, 0,
            &[$cr::instantiate::ImportValue::Global(global_addr)],
        ).unwrap();

        assert_eq!(inst.global_addrs.len(), 1);
        assert_eq!(inst.global_addr(0), Some(global_addr));
        format!("{:?}", inst.global_addrs)
    }}; }
    compare_three!("global_import", go!(w1), go!(w2), go!(w3));
}

// ─── Test 3: Table import ───────────────────────────────────────────

#[test]
fn test_table_import() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::table::Table;
        use $cr::store::Store;

        let mut store = Store::new();
        let tbl = Table::new(10, None);
        let tbl_addr = store.add_table(tbl);

        let module = build_module!($cr,
            types: vec![],
            imports: vec![make_import!($cr, "env", "tbl", Table(min: 10, max: None))],
            functions: vec![],
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![],
            code: vec![],
            data: vec![],
        );

        let inst = $cr::instantiate::instantiate(
            &module, &mut store, 0,
            &[$cr::instantiate::ImportValue::Table(tbl_addr)],
        ).unwrap();

        assert_eq!(inst.table_addrs.len(), 1);
        assert_eq!(inst.table_addr(0), Some(tbl_addr));
        format!("{:?}", inst.table_addrs)
    }}; }
    compare_three!("table_import", go!(w1), go!(w2), go!(w3));
}

// ─── Test 4: Import kind mismatch (Memory for Function) ────────────

#[test]
fn test_import_kind_mismatch() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::memory::Memory;
        use $cr::store::Store;

        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };

        let mut store = Store::new();
        // Add a memory so address 0 is valid in the store.
        let mem = Memory::new(1, None);
        let mem_addr = store.add_memory(mem);

        // Module declares a *function* import...
        let module = build_module!($cr,
            types: vec![ft],
            imports: vec![make_import!($cr, "env", "f", Function(0))],
            functions: vec![],
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![],
            code: vec![],
            data: vec![],
        );

        // ...but we pass a Memory import value → should fail.
        let result = $cr::instantiate::instantiate(
            &module, &mut store, 0,
            &[$cr::instantiate::ImportValue::Memory(mem_addr)],
        );
        assert!(result.is_err(), "expected error for import kind mismatch");
        format!("{:?}", result.err().unwrap())
    }}; }
    compare_three!("import_kind_mismatch", go!(w1), go!(w2), go!(w3));
}

// ─── Test 5: Cross-module memory sharing ────────────────────────────

#[test]
fn test_cross_module_memory_sharing() {
    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType, ExternalKind, MemoryType, Limits};
        use $cr::store::Store;
        use $cr::exec::Vm;

        let mut store = Store::new();

        // --- Module A: defines a memory and exports it, plus a function
        //     that stores i32 value 42 at offset 0. ---
        let ft_void = FuncType { params: vec![], results: vec![] };
        let module_a = build_module!($cr,
            types: vec![ft_void],
            imports: vec![],
            functions: vec![0], // store_val function
            tables: vec![],
            memories: vec![MemoryType { limits: Limits { min: 1, max: None } }],
            globals: vec![],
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
                // i32.const 0; i32.const 42; i32.store align=2 offset=0; end
                code: vec![0x41, 0x00, 0x41, 0x2A, 0x36, 0x02, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
            data: vec![],
        );
        let inst_a = $cr::instantiate::instantiate(&module_a, &mut store, 0, &[]).unwrap();

        // Invoke module A's store_val to write 42 at offset 0.
        let (_, store_idx) = inst_a.find_export("store_val").unwrap();
        let store_func_addr = inst_a.func_addrs[store_idx as usize];
        {
            let mut vm = Vm::new(store, vec![inst_a.clone()]);
            vm.invoke(store_func_addr, vec![]).unwrap();
            // Move store back out via the public field.
            store = vm.store;
        }

        // Get the exported memory address from module A.
        let (kind, mem_export_idx) = inst_a.find_export("mem").unwrap();
        assert_eq!(kind, ExternalKind::Memory);
        let shared_mem_addr = inst_a.memory_addrs[mem_export_idx as usize];

        // --- Module B: imports that memory, has a function that reads
        //     the i32 at offset 0 and returns it. ---
        let ft_ret = FuncType { params: vec![], results: vec![ValueType::I32] };
        let module_b = build_module!($cr,
            types: vec![ft_ret],
            imports: vec![make_import!($cr, "A", "mem", Memory(min: 1, max: None))],
            functions: vec![0], // read_val function (module-level func index 0)
            tables: vec![],
            memories: vec![],
            globals: vec![],
            exports: vec![$cr::decode_export::ExportEntry {
                name: "read_val".into(),
                kind: ExternalKind::Function,
                index: 0, // no function imports, so local func is at index 0
            }],
            code: vec![$cr::decode_code::FunctionBody {
                locals: vec![],
                // i32.const 0; i32.load align=2 offset=0; end
                code: vec![0x41, 0x00, 0x28, 0x02, 0x00, 0x0B],
            
                parsed_instructions: None,
            }],
            data: vec![],
        );
        let inst_b = $cr::instantiate::instantiate(
            &module_b, &mut store, 1,
            &[$cr::instantiate::ImportValue::Memory(shared_mem_addr)],
        ).unwrap();

        // Module B's memory_addrs[0] should be the same shared address.
        assert_eq!(inst_b.memory_addrs[0], shared_mem_addr);

        // Invoke module B's read_val — should read 42 from shared memory.
        let (_, read_idx) = inst_b.find_export("read_val").unwrap();
        let read_addr = inst_b.func_addrs[read_idx as usize];
        let mut vm = Vm::new(store, vec![inst_a, inst_b]);
        let result = vm.invoke(read_addr, vec![]).unwrap();
        format!("{:?}", result)
    }}; }
    compare_three!("cross_module_memory_sharing", go!(w1), go!(w2), go!(w3));
}
