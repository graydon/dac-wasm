/// Differential tests for Value across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xDEAD_BEEF_CAFE_1234;

/// The four valid ValueType bytes.
const VT_BYTES: [u8; 4] = [0x7f, 0x7e, 0x7d, 0x7c];

#[test]
fn value_type_of_each_variant() {
    // I32
    compare_three!(
        "Value::I32(0).value_type()",
        w1::values::Value::I32(0).value_type(),
        w2::values::Value::I32(0).value_type(),
        w3::values::Value::I32(0).value_type()
    );
    // I64
    compare_three!(
        "Value::I64(0).value_type()",
        w1::values::Value::I64(0).value_type(),
        w2::values::Value::I64(0).value_type(),
        w3::values::Value::I64(0).value_type()
    );
    // F32
    compare_three!(
        "Value::F32(0.0).value_type()",
        w1::values::Value::F32(0.0).value_type(),
        w2::values::Value::F32(0.0).value_type(),
        w3::values::Value::F32(0.0).value_type()
    );
    // F64
    compare_three!(
        "Value::F64(0.0).value_type()",
        w1::values::Value::F64(0.0).value_type(),
        w2::values::Value::F64(0.0).value_type(),
        w3::values::Value::F64(0.0).value_type()
    );
}

#[test]
fn default_for_each_value_type() {
    for &b in &VT_BYTES {
        let vt1 = w1::types::ValueType::from_byte(b).unwrap();
        let vt2 = w2::types::ValueType::from_byte(b).unwrap();
        let vt3 = w3::types::ValueType::from_byte(b).unwrap();
        let d1 = w1::values::Value::default_for(vt1);
        let d2 = w2::values::Value::default_for(vt2);
        let d3 = w3::values::Value::default_for(vt3);
        compare_three!(
            format!("Value::default_for(vt byte 0x{:02x})", b),
            d1, d2, d3
        );
    }
}

#[test]
fn default_for_value_type_matches() {
    for &b in &VT_BYTES {
        let vt1 = w1::types::ValueType::from_byte(b).unwrap();
        let vt2 = w2::types::ValueType::from_byte(b).unwrap();
        let vt3 = w3::types::ValueType::from_byte(b).unwrap();
        let d1 = w1::values::Value::default_for(vt1);
        let d2 = w2::values::Value::default_for(vt2);
        let d3 = w3::values::Value::default_for(vt3);
        // The value_type() of the default should match the input type.
        compare_three!(
            format!("default_for(0x{:02x}).value_type()", b),
            d1.value_type(),
            d2.value_type(),
            d3.value_type()
        );
    }
}

#[test]
fn random_i32_value_type() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..200 {
        let v = rng.next_i32();
        compare_three!(
            format!("Value::I32({}).value_type() iter={}", v, i),
            w1::values::Value::I32(v).value_type(),
            w2::values::Value::I32(v).value_type(),
            w3::values::Value::I32(v).value_type()
        );
    }
}

#[test]
fn random_i64_value_type() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..200 {
        let v = rng.next_i64();
        compare_three!(
            format!("Value::I64({}).value_type() iter={}", v, i),
            w1::values::Value::I64(v).value_type(),
            w2::values::Value::I64(v).value_type(),
            w3::values::Value::I64(v).value_type()
        );
    }
}

#[test]
fn random_f32_value_type() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..200 {
        let v = rng.next_f32();
        compare_three!(
            format!("Value::F32 iter={}", i),
            w1::values::Value::F32(v).value_type(),
            w2::values::Value::F32(v).value_type(),
            w3::values::Value::F32(v).value_type()
        );
    }
}

#[test]
fn random_f64_value_type() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..200 {
        let v = rng.next_f64();
        compare_three!(
            format!("Value::F64 iter={}", i),
            w1::values::Value::F64(v).value_type(),
            w2::values::Value::F64(v).value_type(),
            w3::values::Value::F64(v).value_type()
        );
    }
}

#[test]
fn random_value_debug_repr() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..200 {
        let i32v = rng.next_i32();
        let i64v = rng.next_i64();
        let f32v = rng.next_f32();
        let f64v = rng.next_f64();
        compare_three!(
            format!("Value::I32({}) debug iter={}", i32v, i),
            w1::values::Value::I32(i32v),
            w2::values::Value::I32(i32v),
            w3::values::Value::I32(i32v)
        );
        compare_three!(
            format!("Value::I64({}) debug iter={}", i64v, i),
            w1::values::Value::I64(i64v),
            w2::values::Value::I64(i64v),
            w3::values::Value::I64(i64v)
        );
        compare_three!(
            format!("Value::F32 debug iter={}", i),
            w1::values::Value::F32(f32v),
            w2::values::Value::F32(f32v),
            w3::values::Value::F32(f32v)
        );
        compare_three!(
            format!("Value::F64 debug iter={}", i),
            w1::values::Value::F64(f64v),
            w2::values::Value::F64(f64v),
            w3::values::Value::F64(f64v)
        );
    }
}
