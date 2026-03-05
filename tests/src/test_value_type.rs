/// Differential tests for ValueType across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xDEAD_BEEF_CAFE_1234;

/// Valid ValueType encoding bytes.
const VALID_VT_BYTES: [u8; 4] = [0x7f, 0x7e, 0x7d, 0x7c];

#[test]
fn from_byte_valid() {
    for &b in &VALID_VT_BYTES {
        let r1 = w1::types::ValueType::from_byte(b);
        let r2 = w2::types::ValueType::from_byte(b);
        let r3 = w3::types::ValueType::from_byte(b);
        assert!(r1.is_some(), "w1 returned None for valid byte 0x{:02x}", b);
        assert!(r2.is_some(), "w2 returned None for valid byte 0x{:02x}", b);
        assert!(r3.is_some(), "w3 returned None for valid byte 0x{:02x}", b);
        compare_three!(
            format!("ValueType::from_byte(0x{:02x})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn to_byte_roundtrip() {
    for &b in &VALID_VT_BYTES {
        let v1 = w1::types::ValueType::from_byte(b).unwrap();
        let v2 = w2::types::ValueType::from_byte(b).unwrap();
        let v3 = w3::types::ValueType::from_byte(b).unwrap();
        compare_three!(
            format!("ValueType::to_byte roundtrip for 0x{:02x}", b),
            v1.to_byte(),
            v2.to_byte(),
            v3.to_byte()
        );
        // Verify the roundtrip gives back the original byte.
        assert_eq!(v1.to_byte(), b, "w1 roundtrip mismatch for 0x{:02x}", b);
    }
}

#[test]
fn from_byte_invalid_known() {
    let invalid: [u8; 8] = [0x00, 0x01, 0x7b, 0x80, 0xff, 0x40, 0x70, 0x50];
    for &b in &invalid {
        let r1 = w1::types::ValueType::from_byte(b);
        let r2 = w2::types::ValueType::from_byte(b);
        let r3 = w3::types::ValueType::from_byte(b);
        compare_three!(
            format!("ValueType::from_byte(0x{:02x}) invalid", b),
            r1, r2, r3
        );
        assert!(r1.is_none(), "w1 should return None for 0x{:02x}", b);
    }
}

#[test]
fn debug_variants_match() {
    for &b in &VALID_VT_BYTES {
        let d1 = format!("{:?}", w1::types::ValueType::from_byte(b).unwrap());
        let d2 = format!("{:?}", w2::types::ValueType::from_byte(b).unwrap());
        let d3 = format!("{:?}", w3::types::ValueType::from_byte(b).unwrap());
        compare_three!(
            format!("ValueType Debug for 0x{:02x}", b),
            d1, d2, d3
        );
    }
}

#[test]
fn from_byte_exhaustive_all_256() {
    for b in 0u16..=255 {
        let b = b as u8;
        let r1 = w1::types::ValueType::from_byte(b);
        let r2 = w2::types::ValueType::from_byte(b);
        let r3 = w3::types::ValueType::from_byte(b);
        compare_three!(
            format!("ValueType::from_byte(0x{:02x})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn from_byte_random_lfsr() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..500 {
        let b = rng.next_u8();
        let r1 = w1::types::ValueType::from_byte(b);
        let r2 = w2::types::ValueType::from_byte(b);
        let r3 = w3::types::ValueType::from_byte(b);
        compare_three!(
            format!("LFSR ValueType::from_byte iter={} byte=0x{:02x}", i, b),
            r1, r2, r3
        );
    }
}
