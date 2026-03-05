/// Differential tests for Table struct across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xDEAD_FACE_1234_5678;

#[test]
fn new_size() {
    for &(min, max) in &[(0u32, None), (1, None), (5, Some(10)), (0, Some(0)), (3, Some(3))] {
        let t1 = w1::table::Table::new(min, max);
        let t2 = w2::table::Table::new(min, max);
        let t3 = w3::table::Table::new(min, max);
        compare_three!(
            format!("size after new({}, {:?})", min, max),
            t1.size(), t2.size(), t3.size()
        );
        assert_eq!(t1.size(), min);
    }
}

#[test]
fn get_in_bounds_initially_none() {
    let t1 = w1::table::Table::new(4, None);
    let t2 = w2::table::Table::new(4, None);
    let t3 = w3::table::Table::new(4, None);
    for i in 0..4u32 {
        let r1 = t1.get(i);
        let r2 = t2.get(i);
        let r3 = t3.get(i);
        compare_three!(format!("get({}) initial", i), r1, r2, r3);
        assert_eq!(r1.unwrap(), None);
    }
}

#[test]
fn get_out_of_bounds_traps() {
    let t1 = w1::table::Table::new(2, Some(5));
    let t2 = w2::table::Table::new(2, Some(5));
    let t3 = w3::table::Table::new(2, Some(5));
    for &idx in &[2, 3, 100, u32::MAX] {
        let r1 = t1.get(idx);
        let r2 = t2.get(idx);
        let r3 = t3.get(idx);
        compare_three!(format!("get({}) oob", idx), r1, r2, r3);
        assert!(r1.is_err());
    }
}

#[test]
fn set_then_get_round_trip() {
    let mut t1 = w1::table::Table::new(3, None);
    let mut t2 = w2::table::Table::new(3, None);
    let mut t3 = w3::table::Table::new(3, None);
    let vals: &[(u32, Option<u32>)] = &[(0, Some(42)), (1, Some(0)), (2, None), (0, Some(99))];
    for &(idx, val) in vals {
        let s1 = t1.set(idx, val);
        let s2 = t2.set(idx, val);
        let s3 = t3.set(idx, val);
        compare_three!(format!("set({}, {:?})", idx, val), s1, s2, s3);
        assert!(s1.is_ok());
        let g1 = t1.get(idx);
        let g2 = t2.get(idx);
        let g3 = t3.get(idx);
        compare_three!(format!("get({}) after set", idx), g1, g2, g3);
        assert_eq!(g1.unwrap(), val);
    }
}

#[test]
fn set_out_of_bounds_traps() {
    let mut t1 = w1::table::Table::new(1, Some(2));
    let mut t2 = w2::table::Table::new(1, Some(2));
    let mut t3 = w3::table::Table::new(1, Some(2));
    for &idx in &[1, 5, u32::MAX] {
        let r1 = t1.set(idx, Some(10));
        let r2 = t2.set(idx, Some(10));
        let r3 = t3.set(idx, Some(10));
        compare_three!(format!("set({}) oob", idx), r1, r2, r3);
        assert!(r1.is_err());
    }
}

#[test]
fn grow_success_returns_old_size() {
    let mut t1 = w1::table::Table::new(2, Some(6));
    let mut t2 = w2::table::Table::new(2, Some(6));
    let mut t3 = w3::table::Table::new(2, Some(6));
    let r1 = t1.grow(3, None);
    let r2 = t2.grow(3, None);
    let r3 = t3.grow(3, None);
    compare_three!("grow(3) return", r1, r2, r3);
    assert_eq!(r1, 2); // old size
    compare_three!("size after grow", t1.size(), t2.size(), t3.size());
    assert_eq!(t1.size(), 5);
}

#[test]
fn grow_exceeds_max_returns_neg1() {
    let mut t1 = w1::table::Table::new(2, Some(3));
    let mut t2 = w2::table::Table::new(2, Some(3));
    let mut t3 = w3::table::Table::new(2, Some(3));
    let r1 = t1.grow(2, None);
    let r2 = t2.grow(2, None);
    let r3 = t3.grow(2, None);
    compare_three!("grow past max", r1, r2, r3);
    assert_eq!(r1, -1);
    // Size unchanged
    compare_three!("size unchanged", t1.size(), t2.size(), t3.size());
    assert_eq!(t1.size(), 2);
}

#[test]
fn grow_with_init_value() {
    let mut t1 = w1::table::Table::new(1, Some(4));
    let mut t2 = w2::table::Table::new(1, Some(4));
    let mut t3 = w3::table::Table::new(1, Some(4));
    let r1 = t1.grow(2, Some(77));
    let r2 = t2.grow(2, Some(77));
    let r3 = t3.grow(2, Some(77));
    compare_three!("grow with init return", r1, r2, r3);
    assert_eq!(r1, 1);
    // Original slot still None
    compare_three!("slot 0", t1.get(0), t2.get(0), t3.get(0));
    assert_eq!(t1.get(0).unwrap(), None);
    // New slots have init value
    for i in 1..3u32 {
        let g1 = t1.get(i);
        let g2 = t2.get(i);
        let g3 = t3.get(i);
        compare_three!(format!("slot {} after grow", i), g1, g2, g3);
        assert_eq!(g1.unwrap(), Some(77));
    }
}

#[test]
fn grow_overflow_returns_neg1() {
    let mut t1 = w1::table::Table::new(1, None);
    let mut t2 = w2::table::Table::new(1, None);
    let mut t3 = w3::table::Table::new(1, None);
    let r1 = t1.grow(u32::MAX, None);
    let r2 = t2.grow(u32::MAX, None);
    let r3 = t3.grow(u32::MAX, None);
    compare_three!("grow overflow", r1, r2, r3);
    assert_eq!(r1, -1);
    compare_three!("size after overflow", t1.size(), t2.size(), t3.size());
    assert_eq!(t1.size(), 1);
}

#[test]
fn grow_zero_delta() {
    let mut t1 = w1::table::Table::new(3, Some(5));
    let mut t2 = w2::table::Table::new(3, Some(5));
    let mut t3 = w3::table::Table::new(3, Some(5));
    let r1 = t1.grow(0, None);
    let r2 = t2.grow(0, None);
    let r3 = t3.grow(0, None);
    compare_three!("grow(0) return", r1, r2, r3);
    assert_eq!(r1, 3);
    assert_eq!(t1.size(), 3);
}

#[test]
fn randomized_set_get() {
    let mut rng = Lfsr64::new(SEED);
    let mut t1 = w1::table::Table::new(16, Some(32));
    let mut t2 = w2::table::Table::new(16, Some(32));
    let mut t3 = w3::table::Table::new(16, Some(32));

    for i in 0..200 {
        let idx = rng.next_u32() % 20; // some in-bounds, some out-of-bounds
        let val = if rng.next_u32() % 3 == 0 {
            None
        } else {
            Some(rng.next_u32())
        };

        let s1 = t1.set(idx, val);
        let s2 = t2.set(idx, val);
        let s3 = t3.set(idx, val);
        compare_three!(format!("rng set iter {} idx {}", i, idx), s1, s2, s3);

        let g1 = t1.get(idx);
        let g2 = t2.get(idx);
        let g3 = t3.get(idx);
        compare_three!(format!("rng get iter {} idx {}", i, idx), g1, g2, g3);
    }

    // Grow and continue random ops
    let gr1 = t1.grow(8, Some(555));
    let gr2 = t2.grow(8, Some(555));
    let gr3 = t3.grow(8, Some(555));
    compare_three!("rng grow", gr1, gr2, gr3);

    for i in 0..100 {
        let idx = rng.next_u32() % 30;
        let g1 = t1.get(idx);
        let g2 = t2.get(idx);
        let g3 = t3.get(idx);
        compare_three!(format!("rng post-grow get iter {} idx {}", i, idx), g1, g2, g3);
    }
}
