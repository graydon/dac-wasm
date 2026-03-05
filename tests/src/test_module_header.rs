use crate::compare_three;
use crate::helpers::Lfsr64;

/// Helper: call validate_header on all three impls and return Debug strings.
fn validate_all(input: &[u8]) -> (String, String, String) {
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    (format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3))
}

#[test]
fn valid_header() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("valid header", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn invalid_magic_all_zeros() {
    let input: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("invalid magic zeros", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn invalid_magic_elf() {
    // ELF magic instead of wasm
    let input: &[u8] = &[0x7F, 0x45, 0x4C, 0x46, 0x01, 0x00, 0x00, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("invalid magic ELF", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn invalid_version_zero() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0x00, 0x00, 0x00, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("invalid version 0", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn invalid_version_two() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0x02, 0x00, 0x00, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("invalid version 2", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn invalid_version_large() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0xFF, 0xFF, 0xFF, 0xFF];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("invalid version large", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn truncated_header_4_bytes() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("truncated 4 bytes", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn truncated_header_6_bytes() {
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0x01, 0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("truncated 6 bytes", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn empty_input() {
    let input: &[u8] = &[];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("empty input", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn single_byte_input() {
    let input: &[u8] = &[0x00];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("single byte", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn header_lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xABCD_EF01_2345_6789);
    for i in 0..500 {
        let len = (rng.next() % 12) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let (a, b, c) = validate_all(&input);
        assert!(
            a == b && b == c,
            "header fuzz #{}: w1={}, w2={}, w3={}",
            i, a, b, c
        );
    }
}

#[test]
fn header_with_extra_trailing_bytes() {
    // Valid header followed by extra bytes — should still succeed
    let input: &[u8] = &[0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00, 0xFF, 0xFF];
    let r1 = {
        let mut r = w1::binary::BinaryReader::new(input);
        w1::module_header::validate_header(&mut r)
    };
    let r2 = {
        let mut r = w2::binary::BinaryReader::new(input);
        w2::module_header::validate_header(&mut r)
    };
    let r3 = {
        let mut r = w3::binary::BinaryReader::new(input);
        w3::module_header::validate_header(&mut r)
    };
    compare_three!("header with trailing", r1, r2, r3);
    assert!(r1.is_ok());
}
