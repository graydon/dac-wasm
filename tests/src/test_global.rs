/// Differential tests for GlobalInstance struct across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const _SEED: u64 = 0xA10B_A1FA_CE55_AABB;

// ---------------------------------------------------------------------------
// new() + get() for each Value type
// ---------------------------------------------------------------------------

#[test]
fn new_get_i32() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(42), false);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(42), false);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(42), false);
    compare_three!("get I32", g1.get(), g2.get(), g3.get());
}

#[test]
fn new_get_i64() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::I64(-999), false);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::I64(-999), false);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::I64(-999), false);
    compare_three!("get I64", g1.get(), g2.get(), g3.get());
}

#[test]
fn new_get_f32() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::F32(3.14), false);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::F32(3.14), false);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::F32(3.14), false);
    compare_three!("get F32", g1.get(), g2.get(), g3.get());
}

#[test]
fn new_get_f64() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::F64(2.718281828), false);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::F64(2.718281828), false);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::F64(2.718281828), false);
    compare_three!("get F64", g1.get(), g2.get(), g3.get());
}

// ---------------------------------------------------------------------------
// is_mutable()
// ---------------------------------------------------------------------------

#[test]
fn is_mutable_true() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(0), true);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(0), true);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(0), true);
    compare_three!("is_mutable true", g1.is_mutable(), g2.is_mutable(), g3.is_mutable());
    assert!(g1.is_mutable());
}

#[test]
fn is_mutable_false() {
    let g1 = w1::global::GlobalInstance::new(w1::values::Value::I64(1), false);
    let g2 = w2::global::GlobalInstance::new(w2::values::Value::I64(1), false);
    let g3 = w3::global::GlobalInstance::new(w3::values::Value::I64(1), false);
    compare_three!("is_mutable false", g1.is_mutable(), g2.is_mutable(), g3.is_mutable());
    assert!(!g1.is_mutable());
}

// ---------------------------------------------------------------------------
// value_type()
// ---------------------------------------------------------------------------

#[test]
fn value_type_all_variants() {
    let cases: &[(w1::values::Value, w2::values::Value, w3::values::Value)] = &[
        (w1::values::Value::I32(0), w2::values::Value::I32(0), w3::values::Value::I32(0)),
        (w1::values::Value::I64(0), w2::values::Value::I64(0), w3::values::Value::I64(0)),
        (w1::values::Value::F32(0.0), w2::values::Value::F32(0.0), w3::values::Value::F32(0.0)),
        (w1::values::Value::F64(0.0), w2::values::Value::F64(0.0), w3::values::Value::F64(0.0)),
    ];
    for (v1, v2, v3) in cases {
        let g1 = w1::global::GlobalInstance::new(v1.clone(), false);
        let g2 = w2::global::GlobalInstance::new(v2.clone(), false);
        let g3 = w3::global::GlobalInstance::new(v3.clone(), false);
        compare_three!(
            format!("value_type {:?}", v1),
            g1.value_type(), g2.value_type(), g3.value_type()
        );
    }
}

// ---------------------------------------------------------------------------
// set() on mutable global succeeds and updates value
// ---------------------------------------------------------------------------

#[test]
fn set_mutable_succeeds() {
    let mut g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(0), true);
    let mut g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(0), true);
    let mut g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(0), true);
    let r1 = g1.set(w1::values::Value::I32(77));
    let r2 = g2.set(w2::values::Value::I32(77));
    let r3 = g3.set(w3::values::Value::I32(77));
    compare_three!("set ok", r1.is_ok(), r2.is_ok(), r3.is_ok());
    assert!(r1.is_ok());
    compare_three!("get after set", g1.get(), g2.get(), g3.get());
}

// ---------------------------------------------------------------------------
// set() on immutable global returns Trap
// ---------------------------------------------------------------------------

#[test]
fn set_immutable_traps() {
    let mut g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(10), false);
    let mut g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(10), false);
    let mut g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(10), false);
    let r1 = g1.set(w1::values::Value::I32(20));
    let r2 = g2.set(w2::values::Value::I32(20));
    let r3 = g3.set(w3::values::Value::I32(20));
    compare_three!("set immutable err", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
    // Value unchanged
    compare_three!("value unchanged", g1.get(), g2.get(), g3.get());
}

// ---------------------------------------------------------------------------
// set() with type mismatch returns Trap
// ---------------------------------------------------------------------------

#[test]
fn set_type_mismatch_traps() {
    let mut g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(0), true);
    let mut g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(0), true);
    let mut g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(0), true);
    // Try setting an I64 value into an I32 global
    let r1 = g1.set(w1::values::Value::I64(1));
    let r2 = g2.set(w2::values::Value::I64(1));
    let r3 = g3.set(w3::values::Value::I64(1));
    compare_three!("type mismatch err", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());

    // Try F32 into I32
    let r1 = g1.set(w1::values::Value::F32(1.0));
    let r2 = g2.set(w2::values::Value::F32(1.0));
    let r3 = g3.set(w3::values::Value::F32(1.0));
    compare_three!("type mismatch f32", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

// ---------------------------------------------------------------------------
// set() then get() round-trip
// ---------------------------------------------------------------------------

#[test]
fn set_get_roundtrip() {
    let mut g1 = w1::global::GlobalInstance::new(w1::values::Value::F64(0.0), true);
    let mut g2 = w2::global::GlobalInstance::new(w2::values::Value::F64(0.0), true);
    let mut g3 = w3::global::GlobalInstance::new(w3::values::Value::F64(0.0), true);
    for &val in &[1.0_f64, -0.0, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
        g1.set(w1::values::Value::F64(val)).unwrap();
        g2.set(w2::values::Value::F64(val)).unwrap();
        g3.set(w3::values::Value::F64(val)).unwrap();
        compare_three!(format!("roundtrip {}", val), g1.get(), g2.get(), g3.get());
    }
}

// ---------------------------------------------------------------------------
// Randomized get/set patterns using Lfsr64
// ---------------------------------------------------------------------------

#[test]
fn randomized_set_get() {
    let mut rng = Lfsr64::new(0xABCD_EF01_2345_6789);

    let mut g1 = w1::global::GlobalInstance::new(w1::values::Value::I32(0), true);
    let mut g2 = w2::global::GlobalInstance::new(w2::values::Value::I32(0), true);
    let mut g3 = w3::global::GlobalInstance::new(w3::values::Value::I32(0), true);

    for i in 0..200 {
        let v = rng.next_i32();
        let r1 = g1.set(w1::values::Value::I32(v));
        let r2 = g2.set(w2::values::Value::I32(v));
        let r3 = g3.set(w3::values::Value::I32(v));
        compare_three!(format!("rnd set {}", i), r1.is_ok(), r2.is_ok(), r3.is_ok());
        compare_three!(format!("rnd get {}", i), g1.get(), g2.get(), g3.get());
    }
}

#[test]
fn randomized_mixed_types() {
    let mut rng = Lfsr64::new(0x1234_5678_9ABC_DEF0);

    for _ in 0..100 {
        let kind = rng.next() % 4;
        let (v1, v2, v3) = match kind {
            0 => {
                let n = rng.next_i32();
                (w1::values::Value::I32(n), w2::values::Value::I32(n), w3::values::Value::I32(n))
            }
            1 => {
                let n = rng.next_i64();
                (w1::values::Value::I64(n), w2::values::Value::I64(n), w3::values::Value::I64(n))
            }
            2 => {
                let n = rng.next_f32();
                (w1::values::Value::F32(n), w2::values::Value::F32(n), w3::values::Value::F32(n))
            }
            _ => {
                let n = rng.next_f64();
                (w1::values::Value::F64(n), w2::values::Value::F64(n), w3::values::Value::F64(n))
            }
        };

        let mut g1 = w1::global::GlobalInstance::new(v1.clone(), true);
        let mut g2 = w2::global::GlobalInstance::new(v2.clone(), true);
        let mut g3 = w3::global::GlobalInstance::new(v3.clone(), true);

        compare_three!("rnd init get", g1.get(), g2.get(), g3.get());
        compare_three!("rnd value_type", g1.value_type(), g2.value_type(), g3.value_type());

        // Set same type again
        let (u1, u2, u3) = match kind {
            0 => {
                let n = rng.next_i32();
                (w1::values::Value::I32(n), w2::values::Value::I32(n), w3::values::Value::I32(n))
            }
            1 => {
                let n = rng.next_i64();
                (w1::values::Value::I64(n), w2::values::Value::I64(n), w3::values::Value::I64(n))
            }
            2 => {
                let n = rng.next_f32();
                (w1::values::Value::F32(n), w2::values::Value::F32(n), w3::values::Value::F32(n))
            }
            _ => {
                let n = rng.next_f64();
                (w1::values::Value::F64(n), w2::values::Value::F64(n), w3::values::Value::F64(n))
            }
        };

        let r1 = g1.set(u1);
        let r2 = g2.set(u2);
        let r3 = g3.set(u3);
        compare_three!("rnd set ok", r1.is_ok(), r2.is_ok(), r3.is_ok());
        compare_three!("rnd get after set", g1.get(), g2.get(), g3.get());
    }
}
