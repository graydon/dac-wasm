use crate::compare_three;

/// Helper macro to build an identical Module struct for each crate.
macro_rules! make_modules {
    (
        types: $types:expr,
        imports: $imports:expr,
        functions: $functions:expr,
        tables: $tables:expr,
        memories: $memories:expr,
        globals: $globals:expr,
        exports: $exports:expr,
        start: $start:expr,
        elements: $elements:expr,
        code: $code:expr,
        data: $data:expr $(,)?
    ) => {{
        let m1 = w1::module::Module {
            types: $types, imports: $imports, functions: $functions,
            tables: $tables, memories: $memories, globals: $globals,
            exports: $exports, start: $start, elements: $elements,
            code: $code, data: $data,
        };
        let m2 = w2::module::Module {
            types: m1.types.clone().into_iter().map(|t| w2::types::FuncType { params: t.params.into_iter().map(|v| unsafe { std::mem::transmute(v) }).collect(), results: t.results.into_iter().map(|v| unsafe { std::mem::transmute(v) }).collect() }).collect(),
            imports: vec![],
            functions: m1.functions.clone(),
            tables: m1.tables.iter().map(|t| w2::types::TableType { element_type: w2::types::ElemType::FuncRef, limits: w2::types::Limits { min: t.limits.min, max: t.limits.max } }).collect(),
            memories: m1.memories.iter().map(|m| w2::types::MemoryType { limits: w2::types::Limits { min: m.limits.min, max: m.limits.max } }).collect(),
            globals: m1.globals.iter().map(|g| w2::decode_global::GlobalEntry { global_type: w2::types::GlobalType { value_type: unsafe { std::mem::transmute(g.global_type.value_type) }, mutable_: g.global_type.mutable_ }, init: clone_init_w2(&g.init) }).collect(),
            exports: m1.exports.iter().map(|e| w2::decode_export::ExportEntry { name: e.name.clone(), kind: unsafe { std::mem::transmute(e.kind) }, index: e.index }).collect(),
            start: m1.start,
            elements: m1.elements.iter().map(|e| w2::decode_element::ElementSegment { table_index: e.table_index, offset: clone_init_w2(&e.offset), func_indices: e.func_indices.clone() }).collect(),
            code: m1.code.iter().map(|b| w2::decode_code::FunctionBody { locals: b.locals.iter().map(|l| w2::decode_code::LocalEntry { count: l.count, value_type: unsafe { std::mem::transmute(l.value_type) } }).collect(), code: b.code.clone(), parsed_instructions: None }).collect(),
            data: m1.data.iter().map(|d| w2::decode_data::DataSegment { memory_index: d.memory_index, offset: clone_init_w2(&d.offset), data: d.data.clone() }).collect(),
        };
        let m3 = w3::module::Module {
            types: m1.types.clone().into_iter().map(|t| w3::types::FuncType { params: t.params.into_iter().map(|v| unsafe { std::mem::transmute(v) }).collect(), results: t.results.into_iter().map(|v| unsafe { std::mem::transmute(v) }).collect() }).collect(),
            imports: vec![],
            functions: m1.functions.clone(),
            tables: m1.tables.iter().map(|t| w3::types::TableType { element_type: w3::types::ElemType::FuncRef, limits: w3::types::Limits { min: t.limits.min, max: t.limits.max } }).collect(),
            memories: m1.memories.iter().map(|m| w3::types::MemoryType { limits: w3::types::Limits { min: m.limits.min, max: m.limits.max } }).collect(),
            globals: m1.globals.iter().map(|g| w3::decode_global::GlobalEntry { global_type: w3::types::GlobalType { value_type: unsafe { std::mem::transmute(g.global_type.value_type) }, mutable_: g.global_type.mutable_ }, init: clone_init_w3(&g.init) }).collect(),
            exports: m1.exports.iter().map(|e| w3::decode_export::ExportEntry { name: e.name.clone(), kind: unsafe { std::mem::transmute(e.kind) }, index: e.index }).collect(),
            start: m1.start,
            elements: m1.elements.iter().map(|e| w3::decode_element::ElementSegment { table_index: e.table_index, offset: clone_init_w3(&e.offset), func_indices: e.func_indices.clone() }).collect(),
            code: m1.code.iter().map(|b| w3::decode_code::FunctionBody { locals: b.locals.iter().map(|l| w3::decode_code::LocalEntry { count: l.count, value_type: unsafe { std::mem::transmute(l.value_type) } }).collect(), code: b.code.clone(), parsed_instructions: None }).collect(),
            data: m1.data.iter().map(|d| w3::decode_data::DataSegment { memory_index: d.memory_index, offset: clone_init_w3(&d.offset), data: d.data.clone() }).collect(),
        };
        (m1, m2, m3)
    }};
}

fn clone_init_w2(e: &w1::decode_init_expr::InitExpr) -> w2::decode_init_expr::InitExpr {
    match e {
        w1::decode_init_expr::InitExpr::I32Const(v) => w2::decode_init_expr::InitExpr::I32Const(*v),
        w1::decode_init_expr::InitExpr::I64Const(v) => w2::decode_init_expr::InitExpr::I64Const(*v),
        w1::decode_init_expr::InitExpr::F32Const(v) => w2::decode_init_expr::InitExpr::F32Const(*v),
        w1::decode_init_expr::InitExpr::F64Const(v) => w2::decode_init_expr::InitExpr::F64Const(*v),
        w1::decode_init_expr::InitExpr::GlobalGet(v) => w2::decode_init_expr::InitExpr::GlobalGet(*v),
    }
}

fn clone_init_w3(e: &w1::decode_init_expr::InitExpr) -> w3::decode_init_expr::InitExpr {
    match e {
        w1::decode_init_expr::InitExpr::I32Const(v) => w3::decode_init_expr::InitExpr::I32Const(*v),
        w1::decode_init_expr::InitExpr::I64Const(v) => w3::decode_init_expr::InitExpr::I64Const(*v),
        w1::decode_init_expr::InitExpr::F32Const(v) => w3::decode_init_expr::InitExpr::F32Const(*v),
        w1::decode_init_expr::InitExpr::F64Const(v) => w3::decode_init_expr::InitExpr::F64Const(*v),
        w1::decode_init_expr::InitExpr::GlobalGet(v) => w3::decode_init_expr::InitExpr::GlobalGet(*v),
    }
}

fn empty_module() -> (w1::module::Module, w2::module::Module, w3::module::Module) {
    make_modules! {
        types: vec![],
        imports: vec![],
        functions: vec![],
        tables: vec![],
        memories: vec![],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![],
        data: vec![],
    }
}

#[test]
fn test_instantiate_empty_module() {
    let (m1, m2, m3) = empty_module();
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("empty instance", i1, i2, i3);
    compare_three!("empty store", s1, s2, s3);
}

#[test]
fn test_instantiate_one_memory() {
    let (m1, m2, m3) = make_modules! {
        types: vec![],
        imports: vec![],
        functions: vec![],
        tables: vec![],
        memories: vec![w1::types::MemoryType { limits: w1::types::Limits { min: 1, max: Some(4) } }],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("memory instance", i1, i2, i3);
    assert_eq!(i1.memory_addrs.len(), 1);
}

#[test]
fn test_instantiate_one_table() {
    let (m1, m2, m3) = make_modules! {
        types: vec![],
        imports: vec![],
        functions: vec![],
        tables: vec![w1::types::TableType { element_type: w1::types::ElemType::FuncRef, limits: w1::types::Limits { min: 10, max: None } }],
        memories: vec![],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("table instance", i1, i2, i3);
    assert_eq!(i1.table_addrs.len(), 1);
}

#[test]
fn test_instantiate_globals() {
    let (m1, m2, m3) = make_modules! {
        types: vec![],
        imports: vec![],
        functions: vec![],
        tables: vec![],
        memories: vec![],
        globals: vec![
            w1::decode_global::GlobalEntry {
                global_type: w1::types::GlobalType { value_type: w1::types::ValueType::I32, mutable_: false },
                init: w1::decode_init_expr::InitExpr::I32Const(42),
            },
            w1::decode_global::GlobalEntry {
                global_type: w1::types::GlobalType { value_type: w1::types::ValueType::I64, mutable_: true },
                init: w1::decode_init_expr::InitExpr::I64Const(100),
            },
        ],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("globals instance", i1, i2, i3);
    compare_three!("globals store", s1, s2, s3);
    assert_eq!(i1.global_addrs.len(), 2);
}

#[test]
fn test_instantiate_functions() {
    let ft = w1::types::FuncType { params: vec![w1::types::ValueType::I32], results: vec![w1::types::ValueType::I32] };
    let (m1, m2, m3) = make_modules! {
        types: vec![ft],
        imports: vec![],
        functions: vec![0],
        tables: vec![],
        memories: vec![],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![w1::decode_code::FunctionBody { locals: vec![], code: vec![0x0B], parsed_instructions: None }],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("func instance", i1, i2, i3);
    assert_eq!(i1.func_addrs.len(), 1);
    assert_eq!(s1.funcs.len(), 1);
}

#[test]
fn test_instantiate_exports() {
    let ft = w1::types::FuncType { params: vec![], results: vec![] };
    let (m1, m2, m3) = make_modules! {
        types: vec![ft],
        imports: vec![],
        functions: vec![0],
        tables: vec![],
        memories: vec![w1::types::MemoryType { limits: w1::types::Limits { min: 1, max: None } }],
        globals: vec![],
        exports: vec![
            w1::decode_export::ExportEntry { name: "main".into(), kind: w1::types::ExternalKind::Function, index: 0 },
            w1::decode_export::ExportEntry { name: "mem".into(), kind: w1::types::ExternalKind::Memory, index: 0 },
        ],
        start: None,
        elements: vec![],
        code: vec![w1::decode_code::FunctionBody { locals: vec![], code: vec![0x0B], parsed_instructions: None }],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("exports instance", i1, i2, i3);
    let (kind, idx) = i1.find_export("main").unwrap();
    assert_eq!(kind, w1::types::ExternalKind::Function);
    assert_eq!(idx, 0);
    assert!(i1.find_export("nonexistent").is_none());
}

#[test]
fn test_instantiate_data_segment() {
    let payload = vec![0xDE, 0xAD, 0xBE, 0xEF];
    let (m1, m2, m3) = make_modules! {
        types: vec![],
        imports: vec![],
        functions: vec![],
        tables: vec![],
        memories: vec![w1::types::MemoryType { limits: w1::types::Limits { min: 1, max: None } }],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![],
        code: vec![],
        data: vec![w1::decode_data::DataSegment { memory_index: 0, offset: w1::decode_init_expr::InitExpr::I32Const(8), data: payload }],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let _i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let _i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let _i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("data store", s1, s2, s3);
    let mem = s1.memory(0).unwrap();
    assert_eq!(mem.read_bytes(8, 1).unwrap(), &[0xDE]);
    assert_eq!(mem.read_bytes(11, 1).unwrap(), &[0xEF]);
}

#[test]
fn test_instantiate_element_segment() {
    let (m1, m2, m3) = make_modules! {
        types: vec![w1::types::FuncType { params: vec![], results: vec![] }],
        imports: vec![],
        functions: vec![0, 0],
        tables: vec![w1::types::TableType { element_type: w1::types::ElemType::FuncRef, limits: w1::types::Limits { min: 10, max: None } }],
        memories: vec![],
        globals: vec![],
        exports: vec![],
        start: None,
        elements: vec![w1::decode_element::ElementSegment { table_index: 0, offset: w1::decode_init_expr::InitExpr::I32Const(2), func_indices: vec![0, 1] }],
        code: vec![
            w1::decode_code::FunctionBody { locals: vec![], code: vec![0x0B], parsed_instructions: None },
            w1::decode_code::FunctionBody { locals: vec![], code: vec![0x0B], parsed_instructions: None },
        ],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let _i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let _i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let _i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("elem store", s1, s2, s3);
    let tbl = s1.table(0).unwrap();
    assert_eq!(tbl.get(2), Ok(Some(0)));
    assert_eq!(tbl.get(3), Ok(Some(1)));
    assert_eq!(tbl.get(0), Ok(None)); // untouched slot
}

#[test]
fn test_instantiate_start_function() {
    let ft = w1::types::FuncType { params: vec![], results: vec![] };
    let (m1, m2, m3) = make_modules! {
        types: vec![ft],
        imports: vec![],
        functions: vec![0],
        tables: vec![],
        memories: vec![],
        globals: vec![],
        exports: vec![],
        start: Some(0),
        elements: vec![],
        code: vec![w1::decode_code::FunctionBody { locals: vec![], code: vec![0x0B], parsed_instructions: None }],
        data: vec![],
    };
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    let i1 = w1::instantiate::instantiate(&m1, &mut s1, 0, &[]).unwrap();
    let i2 = w2::instantiate::instantiate(&m2, &mut s2, 0, &[]).unwrap();
    let i3 = w3::instantiate::instantiate(&m3, &mut s3, 0, &[]).unwrap();
    compare_three!("start instance", i1, i2, i3);
    assert_eq!(i1.start_func, Some(0));
}
