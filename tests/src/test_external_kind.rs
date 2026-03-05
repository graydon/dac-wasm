/// Differential tests for ExternalKind across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xDEAD_BEEF_CAFE_1234;

/// Valid ExternalKind bytes: 0..=3
const VALID_EK_BYTES: [u8; 4] = [0, 1, 2, 3];

#[test]
fn from_byte_valid() {
    for &b in &VALID_EK_BYTES {
        let r1 = w1::types::ExternalKind::from_byte(b);
        let r2 = w2::types::ExternalKind::from_byte(b);
        let r3 = w3::types::ExternalKind::from_byte(b);
        assert!(r1.is_some(), "w1 returned None for valid EK byte {}", b);
        assert!(r2.is_some(), "w2 returned None for valid EK byte {}", b);
        assert!(r3.is_some(), "w3 returned None for valid EK byte {}", b);
        compare_three!(
            format!("ExternalKind::from_byte({})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn to_byte_roundtrip() {
    for &b in &VALID_EK_BYTES {
        let e1 = w1::types::ExternalKind::from_byte(b).unwrap();
        let e2 = w2::types::ExternalKind::from_byte(b).unwrap();
        let e3 = w3::types::ExternalKind::from_byte(b).unwrap();
        compare_three!(
            format!("ExternalKind::to_byte roundtrip for {}", b),
            e1.to_byte(),
            e2.to_byte(),
            e3.to_byte()
        );
        assert_eq!(e1.to_byte(), b, "w1 roundtrip mismatch for EK byte {}", b);
    }
}

#[test]
fn from_byte_invalid_known() {
    let invalid: [u8; 6] = [4, 5, 10, 128, 255, 100];
    for &b in &invalid {
        let r1 = w1::types::ExternalKind::from_byte(b);
        let r2 = w2::types::ExternalKind::from_byte(b);
        let r3 = w3::types::ExternalKind::from_byte(b);
        compare_three!(
            format!("ExternalKind::from_byte({}) invalid", b),
            r1, r2, r3
        );
        assert!(r1.is_none(), "w1 should return None for EK byte {}", b);
    }
}

#[test]
fn from_byte_exhaustive_all_256() {
    for b in 0u16..=255 {
        let b = b as u8;
        let r1 = w1::types::ExternalKind::from_byte(b);
        let r2 = w2::types::ExternalKind::from_byte(b);
        let r3 = w3::types::ExternalKind::from_byte(b);
        compare_three!(
            format!("ExternalKind::from_byte({})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn debug_variants_match() {
    for &b in &VALID_EK_BYTES {
        let d1 = format!("{:?}", w1::types::ExternalKind::from_byte(b).unwrap());
        let d2 = format!("{:?}", w2::types::ExternalKind::from_byte(b).unwrap());
        let d3 = format!("{:?}", w3::types::ExternalKind::from_byte(b).unwrap());
        compare_three!(
            format!("ExternalKind debug for byte {}", b),
            d1, d2, d3
        );
    }
}

#[test]
fn from_byte_random_lfsr() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..500 {
        let b = rng.next_u8();
        let r1 = w1::types::ExternalKind::from_byte(b);
        let r2 = w2::types::ExternalKind::from_byte(b);
        let r3 = w3::types::ExternalKind::from_byte(b);
        compare_three!(
            format!("LFSR ExternalKind::from_byte iter={} byte={}", i, b),
            r1, r2, r3
        );
    }
}
