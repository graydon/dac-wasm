use crate::compare_three;
use crate::helpers::Lfsr64;

/// Helper: encode a u32 as unsigned LEB128.
fn encode_varuint32(mut val: u32) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        buf.push(byte);
        if val == 0 {
            break;
        }
    }
    buf
}

/// Helper: encode an i32 as signed LEB128.
fn encode_varint32(mut val: i32) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let byte = (val & 0x7F) as u8;
        val >>= 7;
        let done = (val == 0 && byte & 0x40 == 0) || (val == -1 && byte & 0x40 != 0);
        if done {
            buf.push(byte);
            break;
        } else {
            buf.push(byte | 0x80);
        }
    }
    buf
}

/// Helper: encode an i64 as signed LEB128.
fn encode_varint64(mut val: i64) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let byte = (val & 0x7F) as u8;
        val >>= 7;
        let done = (val == 0 && byte & 0x40 == 0) || (val == -1 && byte & 0x40 != 0);
        if done {
            buf.push(byte);
            break;
        } else {
            buf.push(byte | 0x80);
        }
    }
    buf
}

// ---- read_varuint32 known values ----

#[test]
fn varuint32_known_values() {
    let cases: &[u32] = &[0, 1, 127, 128, 255, 256, 16384, 65535, 0x0FFF_FFFF, u32::MAX];
    for &val in cases {
        let input = encode_varuint32(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint32() };
        compare_three!(format!("varuint32({})", val), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varuint32_empty_input() {
    let input: &[u8] = &[];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint32() };
    compare_three!("varuint32 empty", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varuint32_truncated() {
    // Two continuation bytes, then nothing
    let input: &[u8] = &[0x80, 0x80];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint32() };
    compare_three!("varuint32 truncated", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varuint32_too_many_bytes() {
    // 6 continuation bytes — more than the 5-byte limit
    let input: &[u8] = &[0x80, 0x80, 0x80, 0x80, 0x80, 0x00];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint32() };
    compare_three!("varuint32 too many bytes", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varuint32_overflow_fifth_byte() {
    // 5th byte has upper bits set (overflow)
    let input: &[u8] = &[0x80, 0x80, 0x80, 0x80, 0x10];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint32() };
    compare_three!("varuint32 overflow 5th byte", r1, r2, r3);
    assert!(r1.is_err());
}

// ---- read_varint32 known values ----

#[test]
fn varint32_known_values() {
    let cases: &[i32] = &[0, 1, -1, 127, -128, 128, -129, i32::MIN, i32::MAX, 12345, -12345];
    for &val in cases {
        let input = encode_varint32(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint32() };
        compare_three!(format!("varint32({})", val), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varint32_empty_input() {
    let input: &[u8] = &[];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint32() };
    compare_three!("varint32 empty", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varint32_truncated() {
    let input: &[u8] = &[0x80, 0x80, 0x80];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint32() };
    compare_three!("varint32 truncated", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varint32_overflow_fifth_byte_positive() {
    // 5th byte indicates positive but has invalid upper bits
    let input: &[u8] = &[0x80, 0x80, 0x80, 0x80, 0x18];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint32() };
    compare_three!("varint32 overflow 5th byte pos", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varint32_overflow_fifth_byte_negative() {
    // 5th byte indicates negative but has invalid upper bits
    let input: &[u8] = &[0x80, 0x80, 0x80, 0x80, 0x48];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint32() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint32() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint32() };
    compare_three!("varint32 overflow 5th byte neg", r1, r2, r3);
    assert!(r1.is_err());
}

// ---- read_varint64 known values ----

#[test]
fn varint64_known_values() {
    let cases: &[i64] = &[0, 1, -1, 127, -128, i64::MIN, i64::MAX, 0x7FFF_FFFF, -0x8000_0000];
    for &val in cases {
        let input = encode_varint64(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint64() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint64() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint64() };
        compare_three!(format!("varint64({})", val), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varint64_empty_input() {
    let input: &[u8] = &[];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint64() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint64() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint64() };
    compare_three!("varint64 empty", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varint64_truncated() {
    let input: &[u8] = &[0x80; 5];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint64() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint64() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint64() };
    compare_three!("varint64 truncated", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn varint64_too_many_bytes() {
    // 11 continuation bytes
    let input: &[u8] = &[0x80; 11];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varint64() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varint64() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varint64() };
    compare_three!("varint64 too many bytes", r1, r2, r3);
    assert!(r1.is_err());
}

// ---- read_varuint7 ----

#[test]
fn varuint7_valid_values() {
    for val in 0u8..=127 {
        let input = [val];
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint7() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint7() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint7() };
        compare_three!(format!("varuint7({})", val), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varuint7_invalid_high_bit() {
    for val in 128u8..=255 {
        let input = [val];
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint7() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint7() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint7() };
        compare_three!(format!("varuint7({})", val), r1, r2, r3);
        assert!(r1.is_err());
    }
}

#[test]
fn varuint7_empty() {
    let input: &[u8] = &[];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint7() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint7() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint7() };
    compare_three!("varuint7 empty", r1, r2, r3);
    assert!(r1.is_err());
}

// ---- read_varuint1 ----

#[test]
fn varuint1_valid() {
    for &(byte, expected) in &[(0u8, false), (1u8, true)] {
        let input = [byte];
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint1() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint1() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint1() };
        compare_three!(format!("varuint1({})", byte), r1, r2, r3);
        assert_eq!(r1.unwrap(), expected);
    }
}

#[test]
fn varuint1_invalid() {
    for byte in 2u8..=255 {
        let input = [byte];
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint1() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint1() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint1() };
        compare_three!(format!("varuint1({})", byte), r1, r2, r3);
        assert!(r1.is_err());
    }
}

#[test]
fn varuint1_empty() {
    let input: &[u8] = &[];
    let r1 = { let mut r = w1::binary::BinaryReader::new(input); r.read_varuint1() };
    let r2 = { let mut r = w2::binary::BinaryReader::new(input); r.read_varuint1() };
    let r3 = { let mut r = w3::binary::BinaryReader::new(input); r.read_varuint1() };
    compare_three!("varuint1 empty", r1, r2, r3);
    assert!(r1.is_err());
}

// ---- LFSR fuzz: random byte sequences ----

#[test]
fn varuint32_lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_CAFE_1234);
    for i in 0..500 {
        let len = (rng.next() % 8) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint32() };
        compare_three!(format!("varuint32 fuzz #{}", i), r1, r2, r3);
    }
}

#[test]
fn varint32_lfsr_fuzz() {
    let mut rng = Lfsr64::new(0x1234_5678_9ABC_DEF0);
    for i in 0..500 {
        let len = (rng.next() % 8) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint32() };
        compare_three!(format!("varint32 fuzz #{}", i), r1, r2, r3);
    }
}

#[test]
fn varint64_lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xAAAA_BBBB_CCCC_DDDD);
    for i in 0..500 {
        let len = (rng.next() % 14) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint64() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint64() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint64() };
        compare_three!(format!("varint64 fuzz #{}", i), r1, r2, r3);
    }
}

#[test]
fn varuint32_lfsr_roundtrip() {
    let mut rng = Lfsr64::new(0xFEED_FACE_0000_0001);
    for i in 0..200 {
        let val = rng.next_u32();
        let input = encode_varuint32(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varuint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varuint32() };
        compare_three!(format!("varuint32 roundtrip #{}", i), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varint32_lfsr_roundtrip() {
    let mut rng = Lfsr64::new(0x0BAD_F00D_0000_0002);
    for i in 0..200 {
        let val = rng.next_i32();
        let input = encode_varint32(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint32() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint32() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint32() };
        compare_three!(format!("varint32 roundtrip #{}", i), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}

#[test]
fn varint64_lfsr_roundtrip() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_0000_0003);
    for i in 0..200 {
        let val = rng.next_i64();
        let input = encode_varint64(val);
        let r1 = { let mut r = w1::binary::BinaryReader::new(&input); r.read_varint64() };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&input); r.read_varint64() };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&input); r.read_varint64() };
        compare_three!(format!("varint64 roundtrip #{}", i), r1, r2, r3);
        assert_eq!(r1.unwrap(), val);
    }
}
