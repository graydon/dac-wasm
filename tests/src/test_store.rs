/// Differential tests for Store struct across w1, w2, w3.

use crate::compare_three;

// ---------------------------------------------------------------------------
// new() creates empty store
// ---------------------------------------------------------------------------

#[test]
fn new_store_empty() {
    let s1 = w1::store::Store::new();
    let s2 = w2::store::Store::new();
    let s3 = w3::store::Store::new();
    compare_three!("empty store", s1, s2, s3);
}

// ---------------------------------------------------------------------------
// add_memory returns sequential indices
// ---------------------------------------------------------------------------

#[test]
fn add_memory_sequential_indices() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();

    for i in 0u32..3 {
        let r1 = s1.add_memory(w1::memory::Memory::new(1, None));
        let r2 = s2.add_memory(w2::memory::Memory::new(1, None));
        let r3 = s3.add_memory(w3::memory::Memory::new(1, None));
        compare_three!(format!("add_memory idx {}", i), r1, r2, r3);
        assert_eq!(r1, i);
    }
}

// ---------------------------------------------------------------------------
// add_table returns sequential indices
// ---------------------------------------------------------------------------

#[test]
fn add_table_sequential_indices() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();

    for i in 0u32..3 {
        let r1 = s1.add_table(w1::table::Table::new(2, Some(8)));
        let r2 = s2.add_table(w2::table::Table::new(2, Some(8)));
        let r3 = s3.add_table(w3::table::Table::new(2, Some(8)));
        compare_three!(format!("add_table idx {}", i), r1, r2, r3);
        assert_eq!(r1, i);
    }
}

// ---------------------------------------------------------------------------
// add_global returns sequential indices
// ---------------------------------------------------------------------------

#[test]
fn add_global_sequential_indices() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();

    for i in 0u32..3 {
        let r1 = s1.add_global(w1::global::GlobalInstance::new(w1::values::Value::I32(i as i32), true));
        let r2 = s2.add_global(w2::global::GlobalInstance::new(w2::values::Value::I32(i as i32), true));
        let r3 = s3.add_global(w3::global::GlobalInstance::new(w3::values::Value::I32(i as i32), true));
        compare_three!(format!("add_global idx {}", i), r1, r2, r3);
        assert_eq!(r1, i);
    }
}

// ---------------------------------------------------------------------------
// memory()/table()/global() accessors return correct refs
// ---------------------------------------------------------------------------

#[test]
fn memory_accessor() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_memory(w1::memory::Memory::new(2, Some(4)));
    s2.add_memory(w2::memory::Memory::new(2, Some(4)));
    s3.add_memory(w3::memory::Memory::new(2, Some(4)));

    let pc1 = s1.memory(0).map(|m| m.page_count());
    let pc2 = s2.memory(0).map(|m| m.page_count());
    let pc3 = s3.memory(0).map(|m| m.page_count());
    compare_three!("memory(0) page_count", pc1, pc2, pc3);
    assert_eq!(pc1, Some(2));
}

#[test]
fn table_accessor() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_table(w1::table::Table::new(5, None));
    s2.add_table(w2::table::Table::new(5, None));
    s3.add_table(w3::table::Table::new(5, None));

    let sz1 = s1.table(0).map(|t| t.size());
    let sz2 = s2.table(0).map(|t| t.size());
    let sz3 = s3.table(0).map(|t| t.size());
    compare_three!("table(0) size", sz1, sz2, sz3);
    assert_eq!(sz1, Some(5));
}

#[test]
fn global_accessor() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_global(w1::global::GlobalInstance::new(w1::values::Value::I64(99), false));
    s2.add_global(w2::global::GlobalInstance::new(w2::values::Value::I64(99), false));
    s3.add_global(w3::global::GlobalInstance::new(w3::values::Value::I64(99), false));

    let v1 = s1.global(0).map(|g| g.get());
    let v2 = s2.global(0).map(|g| g.get());
    let v3 = s3.global(0).map(|g| g.get());
    compare_three!("global(0) get", v1, v2, v3);
}

// ---------------------------------------------------------------------------
// memory_mut/table_mut/global_mut allow mutation
// ---------------------------------------------------------------------------

#[test]
fn memory_mut_allows_grow() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_memory(w1::memory::Memory::new(1, Some(5)));
    s2.add_memory(w2::memory::Memory::new(1, Some(5)));
    s3.add_memory(w3::memory::Memory::new(1, Some(5)));

    let g1 = s1.memory_mut(0).map(|m| m.grow(2));
    let g2 = s2.memory_mut(0).map(|m| m.grow(2));
    let g3 = s3.memory_mut(0).map(|m| m.grow(2));
    compare_three!("memory_mut grow", g1, g2, g3);
    assert_eq!(g1, Some(1));
}

#[test]
fn table_mut_allows_set() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_table(w1::table::Table::new(3, None));
    s2.add_table(w2::table::Table::new(3, None));
    s3.add_table(w3::table::Table::new(3, None));

    let r1 = s1.table_mut(0).map(|t| t.set(1, Some(42)));
    let r2 = s2.table_mut(0).map(|t| t.set(1, Some(42)));
    let r3 = s3.table_mut(0).map(|t| t.set(1, Some(42)));
    compare_three!("table_mut set", r1, r2, r3);
}

#[test]
fn global_mut_allows_set() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_global(w1::global::GlobalInstance::new(w1::values::Value::I32(0), true));
    s2.add_global(w2::global::GlobalInstance::new(w2::values::Value::I32(0), true));
    s3.add_global(w3::global::GlobalInstance::new(w3::values::Value::I32(0), true));

    let r1 = s1.global_mut(0).map(|g| g.set(w1::values::Value::I32(77)));
    let r2 = s2.global_mut(0).map(|g| g.set(w2::values::Value::I32(77)));
    let r3 = s3.global_mut(0).map(|g| g.set(w3::values::Value::I32(77)));
    compare_three!("global_mut set", r1, r2, r3);
}

// ---------------------------------------------------------------------------
// Out-of-bounds accessors return None
// ---------------------------------------------------------------------------

#[test]
fn oob_memory_returns_none() {
    let s1 = w1::store::Store::new();
    let s2 = w2::store::Store::new();
    let s3 = w3::store::Store::new();
    compare_three!("memory(0) on empty", s1.memory(0).is_none(), s2.memory(0).is_none(), s3.memory(0).is_none());
    assert!(s1.memory(0).is_none());
}

#[test]
fn oob_table_returns_none() {
    let s1 = w1::store::Store::new();
    let s2 = w2::store::Store::new();
    let s3 = w3::store::Store::new();
    compare_three!("table(0) on empty", s1.table(0).is_none(), s2.table(0).is_none(), s3.table(0).is_none());
    assert!(s1.table(0).is_none());
}

#[test]
fn oob_global_returns_none() {
    let s1 = w1::store::Store::new();
    let s2 = w2::store::Store::new();
    let s3 = w3::store::Store::new();
    compare_three!("global(0) on empty", s1.global(0).is_none(), s2.global(0).is_none(), s3.global(0).is_none());
    assert!(s1.global(0).is_none());
}

#[test]
fn oob_high_index_returns_none() {
    let mut s1 = w1::store::Store::new();
    let mut s2 = w2::store::Store::new();
    let mut s3 = w3::store::Store::new();
    s1.add_memory(w1::memory::Memory::new(1, None));
    s2.add_memory(w2::memory::Memory::new(1, None));
    s3.add_memory(w3::memory::Memory::new(1, None));

    compare_three!("memory(99) oob", s1.memory(99).is_none(), s2.memory(99).is_none(), s3.memory(99).is_none());
    assert!(s1.memory(99).is_none());
}
