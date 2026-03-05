/// Differential tests for FuncInstance and ModuleInstance across w1, w2, w3.

use crate::compare_three;

// ===========================================================================
// FuncInstance tests
// ===========================================================================

#[test]
fn func_instance_local_type_index() {
    let f1 = w1::func_instance::FuncInstance::Local {
        type_idx: 7,
        module_idx: 0,
        code: vec![w1::instruction::Instruction::Nop],
        locals: vec![],
    };
    let f2 = w2::func_instance::FuncInstance::Local {
        type_idx: 7,
        module_idx: 0,
        code: vec![w2::instruction::Instruction::Nop],
        locals: vec![],
    };
    let f3 = w3::func_instance::FuncInstance::Local {
        type_idx: 7,
        module_idx: 0,
        code: vec![w3::instruction::Instruction::Nop],
        locals: vec![],
    };
    compare_three!("Local type_index", f1.type_index(), f2.type_index(), f3.type_index());
    assert_eq!(f1.type_index(), 7);
}

#[test]
fn func_instance_host_type_index() {
    let f1 = w1::func_instance::FuncInstance::Host {
        type_idx: 3,
        module_idx: 0,
        host_index: 0,
        name: "env.print".to_string(),
    };
    let f2 = w2::func_instance::FuncInstance::Host {
        type_idx: 3,
        name: "env.print".to_string(),
        host_index: 0,
    };
    let f3 = w3::func_instance::FuncInstance::Host {
        type_idx: 3,
        name: "env.print".to_string(),
        host_index: 0,
    };
    compare_three!("Host type_index", f1.type_index(), f2.type_index(), f3.type_index());
    assert_eq!(f1.type_index(), 3);
}

#[test]
fn func_instance_debug_local() {
    let f1 = w1::func_instance::FuncInstance::Local {
        type_idx: 0,
        module_idx: 1,
        code: vec![],
        locals: vec![],
    };
    let f2 = w2::func_instance::FuncInstance::Local {
        type_idx: 0,
        module_idx: 1,
        code: vec![],
        locals: vec![],
    };
    let f3 = w3::func_instance::FuncInstance::Local {
        type_idx: 0,
        module_idx: 1,
        code: vec![],
        locals: vec![],
    };
    compare_three!("Local debug", f1, f2, f3);
}

#[test]
fn func_instance_debug_host() {
    let f1 = w1::func_instance::FuncInstance::Host { type_idx: 5, module_idx: 0, host_index: 0, name: "host_fn".into() };
    let f2 = w2::func_instance::FuncInstance::Host { type_idx: 5, name: "host_fn".into(), host_index: 0 };
    let f3 = w3::func_instance::FuncInstance::Host { type_idx: 5, name: "host_fn".into(), host_index: 0 };
    // w1 Host has extra module_idx field so debug representations diverge; compare semantics instead
    compare_three!("Host type_index", f1.type_index(), f2.type_index(), f3.type_index());
    // Verify debug output is non-empty for each crate
    assert!(format!("{:?}", f1).contains("host_fn"));
    assert!(format!("{:?}", f2).contains("host_fn"));
    assert!(format!("{:?}", f3).contains("host_fn"));
}

// ===========================================================================
// ModuleInstance tests
// ===========================================================================

fn make_types_w1() -> Vec<w1::types::FuncType> {
    vec![
        w1::types::FuncType { params: vec![w1::types::ValueType::I32], results: vec![] },
        w1::types::FuncType { params: vec![], results: vec![w1::types::ValueType::I64] },
    ]
}
fn make_types_w2() -> Vec<w2::types::FuncType> {
    vec![
        w2::types::FuncType { params: vec![w2::types::ValueType::I32], results: vec![] },
        w2::types::FuncType { params: vec![], results: vec![w2::types::ValueType::I64] },
    ]
}
fn make_types_w3() -> Vec<w3::types::FuncType> {
    vec![
        w3::types::FuncType { params: vec![w3::types::ValueType::I32], results: vec![] },
        w3::types::FuncType { params: vec![], results: vec![w3::types::ValueType::I64] },
    ]
}

#[test]
fn module_instance_new_has_types_and_empty_addrs() {
    let m1 = w1::module_instance::ModuleInstance::new(make_types_w1());
    let m2 = w2::module_instance::ModuleInstance::new(make_types_w2());
    let m3 = w3::module_instance::ModuleInstance::new(make_types_w3());
    compare_three!("new module_instance", m1, m2, m3);
    assert_eq!(m1.func_addrs.len(), 0);
    assert_eq!(m1.types.len(), 2);
    assert!(m1.start_func.is_none());
}

#[test]
fn add_func_addr_and_getter() {
    let mut m1 = w1::module_instance::ModuleInstance::new(make_types_w1());
    let mut m2 = w2::module_instance::ModuleInstance::new(make_types_w2());
    let mut m3 = w3::module_instance::ModuleInstance::new(make_types_w3());

    for addr in [10u32, 20, 30] {
        m1.add_func_addr(addr);
        m2.add_func_addr(addr);
        m3.add_func_addr(addr);
    }
    for i in 0u32..3 {
        compare_three!(format!("func_addr({})", i), m1.func_addr(i), m2.func_addr(i), m3.func_addr(i));
    }
    assert_eq!(m1.func_addr(0), Some(10));
    assert_eq!(m1.func_addr(1), Some(20));
    assert_eq!(m1.func_addr(2), Some(30));
}

#[test]
fn add_table_addr_and_getter() {
    let mut m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let mut m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let mut m3 = w3::module_instance::ModuleInstance::new(vec![]);
    m1.add_table_addr(5);
    m2.add_table_addr(5);
    m3.add_table_addr(5);
    compare_three!("table_addr(0)", m1.table_addr(0), m2.table_addr(0), m3.table_addr(0));
    assert_eq!(m1.table_addr(0), Some(5));
}

#[test]
fn add_memory_addr_and_getter() {
    let mut m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let mut m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let mut m3 = w3::module_instance::ModuleInstance::new(vec![]);
    m1.add_memory_addr(0);
    m2.add_memory_addr(0);
    m3.add_memory_addr(0);
    m1.add_memory_addr(1);
    m2.add_memory_addr(1);
    m3.add_memory_addr(1);
    compare_three!("memory_addr(0)", m1.memory_addr(0), m2.memory_addr(0), m3.memory_addr(0));
    compare_three!("memory_addr(1)", m1.memory_addr(1), m2.memory_addr(1), m3.memory_addr(1));
    assert_eq!(m1.memory_addr(0), Some(0));
    assert_eq!(m1.memory_addr(1), Some(1));
}

#[test]
fn add_global_addr_and_getter() {
    let mut m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let mut m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let mut m3 = w3::module_instance::ModuleInstance::new(vec![]);
    m1.add_global_addr(42);
    m2.add_global_addr(42);
    m3.add_global_addr(42);
    compare_three!("global_addr(0)", m1.global_addr(0), m2.global_addr(0), m3.global_addr(0));
    assert_eq!(m1.global_addr(0), Some(42));
}

#[test]
fn add_export_and_find_export() {
    let mut m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let mut m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let mut m3 = w3::module_instance::ModuleInstance::new(vec![]);
    m1.add_export("main".into(), w1::types::ExternalKind::Function, 0);
    m2.add_export("main".into(), w2::types::ExternalKind::Function, 0);
    m3.add_export("main".into(), w3::types::ExternalKind::Function, 0);
    m1.add_export("mem".into(), w1::types::ExternalKind::Memory, 0);
    m2.add_export("mem".into(), w2::types::ExternalKind::Memory, 0);
    m3.add_export("mem".into(), w3::types::ExternalKind::Memory, 0);

    compare_three!("find main", m1.find_export("main"), m2.find_export("main"), m3.find_export("main"));
    compare_three!("find mem", m1.find_export("mem"), m2.find_export("mem"), m3.find_export("mem"));
    assert_eq!(m1.find_export("main"), Some((w1::types::ExternalKind::Function, 0)));
    assert_eq!(m1.find_export("mem"), Some((w1::types::ExternalKind::Memory, 0)));
}

#[test]
fn set_start() {
    let mut m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let mut m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let mut m3 = w3::module_instance::ModuleInstance::new(vec![]);
    compare_three!("start before set", m1.start_func, m2.start_func, m3.start_func);
    assert!(m1.start_func.is_none());

    m1.set_start(7);
    m2.set_start(7);
    m3.set_start(7);
    compare_three!("start after set", m1.start_func, m2.start_func, m3.start_func);
    assert_eq!(m1.start_func, Some(7));
}

#[test]
fn find_export_returns_none_for_missing() {
    let m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let m3 = w3::module_instance::ModuleInstance::new(vec![]);
    compare_three!("missing export", m1.find_export("nope"), m2.find_export("nope"), m3.find_export("nope"));
    assert!(m1.find_export("nope").is_none());
}

#[test]
fn func_addr_returns_none_for_oob() {
    let m1 = w1::module_instance::ModuleInstance::new(vec![]);
    let m2 = w2::module_instance::ModuleInstance::new(vec![]);
    let m3 = w3::module_instance::ModuleInstance::new(vec![]);
    compare_three!("func_addr oob", m1.func_addr(0), m2.func_addr(0), m3.func_addr(0));
    assert!(m1.func_addr(0).is_none());
    compare_three!("func_addr oob 99", m1.func_addr(99), m2.func_addr(99), m3.func_addr(99));
    assert!(m1.func_addr(99).is_none());
}
