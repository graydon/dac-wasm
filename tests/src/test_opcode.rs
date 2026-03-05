/// Differential tests for Opcode across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xDEAD_BEEF_CAFE_1234;

/// All valid opcode bytes in the MVP (0x00–0xBF, with gaps).
const VALID_OPCODE_BYTES: [u8; 172] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05,
    0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11,
    0x1a, 0x1b,
    0x20, 0x21, 0x22, 0x23, 0x24,
    0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f,
    0x30, 0x31, 0x32, 0x33, 0x34, 0x35,
    0x36, 0x37, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e,
    0x3f, 0x40,
    0x41, 0x42, 0x43, 0x44,
    0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a,
    0x5b, 0x5c, 0x5d, 0x5e, 0x5f, 0x60,
    0x61, 0x62, 0x63, 0x64, 0x65, 0x66,
    0x67, 0x68, 0x69, 0x6a, 0x6b, 0x6c, 0x6d, 0x6e, 0x6f,
    0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78,
    0x79, 0x7a, 0x7b, 0x7c, 0x7d, 0x7e, 0x7f,
    0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a,
    0x8b, 0x8c, 0x8d, 0x8e, 0x8f,
    0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98,
    0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f,
    0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6,
    0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf,
    0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6,
    0xb7, 0xb8, 0xb9, 0xba, 0xbb,
    0xbc, 0xbd, 0xbe, 0xbf,
];

#[test]
fn from_byte_valid_opcodes() {
    for &b in &VALID_OPCODE_BYTES {
        let r1 = w1::opcode::Opcode::from_byte(b);
        let r2 = w2::opcode::Opcode::from_byte(b);
        let r3 = w3::opcode::Opcode::from_byte(b);
        assert!(r1.is_some(), "w1 returned None for valid opcode 0x{:02x}", b);
        assert!(r2.is_some(), "w2 returned None for valid opcode 0x{:02x}", b);
        assert!(r3.is_some(), "w3 returned None for valid opcode 0x{:02x}", b);
        compare_three!(
            format!("Opcode::from_byte(0x{:02x})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn to_byte_roundtrip() {
    for &b in &VALID_OPCODE_BYTES {
        let o1 = w1::opcode::Opcode::from_byte(b).unwrap();
        let o2 = w2::opcode::Opcode::from_byte(b).unwrap();
        let o3 = w3::opcode::Opcode::from_byte(b).unwrap();
        compare_three!(
            format!("Opcode::to_byte roundtrip 0x{:02x}", b),
            o1.to_byte(),
            o2.to_byte(),
            o3.to_byte()
        );
        assert_eq!(o1.to_byte(), b, "w1 roundtrip mismatch for 0x{:02x}", b);
    }
}

#[test]
fn to_byte_values_match() {
    for &b in &VALID_OPCODE_BYTES {
        let o1 = w1::opcode::Opcode::from_byte(b).unwrap();
        let o2 = w2::opcode::Opcode::from_byte(b).unwrap();
        let o3 = w3::opcode::Opcode::from_byte(b).unwrap();
        let b1 = o1.to_byte();
        let b2 = o2.to_byte();
        let b3 = o3.to_byte();
        compare_three!(
            format!("Opcode to_byte for 0x{:02x}", b),
            b1, b2, b3
        );
    }
}

#[test]
fn from_byte_invalid_high_range() {
    for b in 0xC0u8..=0xFF {
        let r1 = w1::opcode::Opcode::from_byte(b);
        let r2 = w2::opcode::Opcode::from_byte(b);
        let r3 = w3::opcode::Opcode::from_byte(b);
        compare_three!(
            format!("Opcode::from_byte(0x{:02x}) invalid", b),
            r1, r2, r3
        );
        assert!(r1.is_none(), "w1 should return None for 0x{:02x}", b);
    }
}

#[test]
fn from_byte_invalid_gaps() {
    // Known gap bytes that are NOT valid opcodes.
    let gaps: [u8; 16] = [
        0x06, 0x07, 0x08, 0x09, 0x0a,
        0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19,
        0x1c, 0x1d, 0x1e,
    ];
    for &b in &gaps {
        let r1 = w1::opcode::Opcode::from_byte(b);
        let r2 = w2::opcode::Opcode::from_byte(b);
        let r3 = w3::opcode::Opcode::from_byte(b);
        compare_three!(
            format!("Opcode::from_byte(0x{:02x}) gap", b),
            r1, r2, r3
        );
        assert!(r1.is_none(), "w1 should return None for gap byte 0x{:02x}", b);
    }
}

#[test]
fn from_byte_exhaustive_all_256() {
    for b in 0u16..=255 {
        let b = b as u8;
        let r1 = w1::opcode::Opcode::from_byte(b);
        let r2 = w2::opcode::Opcode::from_byte(b);
        let r3 = w3::opcode::Opcode::from_byte(b);
        compare_three!(
            format!("Opcode::from_byte(0x{:02x})", b),
            r1, r2, r3
        );
    }
}

#[test]
fn from_byte_random_lfsr() {
    let mut rng = Lfsr64::new(SEED);
    for i in 0..1000 {
        let b = rng.next_u8();
        let r1 = w1::opcode::Opcode::from_byte(b);
        let r2 = w2::opcode::Opcode::from_byte(b);
        let r3 = w3::opcode::Opcode::from_byte(b);
        compare_three!(
            format!("LFSR Opcode::from_byte iter={} byte=0x{:02x}", i, b),
            r1, r2, r3
        );
    }
}

#[test]
fn debug_names_match() {
    for &b in &VALID_OPCODE_BYTES {
        let d1 = format!("{:?}", w1::opcode::Opcode::from_byte(b).unwrap());
        let d2 = format!("{:?}", w2::opcode::Opcode::from_byte(b).unwrap());
        let d3 = format!("{:?}", w3::opcode::Opcode::from_byte(b).unwrap());
        compare_three!(
            format!("Opcode debug name for 0x{:02x}", b),
            d1, d2, d3
        );
    }
}
