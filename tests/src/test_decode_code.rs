use crate::compare_three;
use crate::helpers::Lfsr64;

/// Helper: append a u32 as unsigned LEB128 to `buf`.
fn leb128_u32_to(buf: &mut Vec<u8>, mut val: u32) {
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
}

/// Helper: return a u32 encoded as unsigned LEB128 bytes.
fn leb128_u32(val: u32) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_u32_to(&mut buf, val);
    buf
}

/// Build a single function body payload (body_size prefixed).
/// `locals` is a slice of (count, value_type_byte) pairs.
/// `code` is the raw bytecode (should end with 0x0B for valid bodies).
fn encode_body(locals: &[(u32, u8)], code: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    leb128_u32_to(&mut body, locals.len() as u32);
    for &(count, vtype) in locals {
        leb128_u32_to(&mut body, count);
        body.push(vtype);
    }
    body.extend_from_slice(code);

    // prepend body_size
    let mut result = leb128_u32(body.len() as u32);
    result.extend(body);
    result
}

/// Encode a full code section payload from pre-encoded bodies.
fn encode_code_section(bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut data = leb128_u32(bodies.len() as u32);
    for b in bodies {
        data.extend(b);
    }
    data
}

// -----------------------------------------------------------------------

#[test]
fn empty_code_section() {
    let data = encode_code_section(&[]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("empty_code_section", r1, r2, r3);
    assert!(r1.is_ok());
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_body_no_locals() {
    let body = encode_body(&[], &[0x0B]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("single_body_no_locals", r1, r2, r3);
    let bodies = r1.unwrap();
    assert_eq!(bodies.len(), 1);
    assert!(bodies[0].locals.is_empty());
    assert_eq!(bodies[0].code, vec![0x0B]);
}

#[test]
fn single_body_with_locals() {
    // 1 local entry: count=3, type=i32 (0x7F)
    let body = encode_body(&[(3, 0x7F)], &[0x0B]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("single_body_with_locals", r1, r2, r3);
    let bodies = r1.unwrap();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0].locals.len(), 1);
    assert_eq!(bodies[0].code, vec![0x0B]);
}

#[test]
fn single_body_multiple_local_entries() {
    // 2 local entries: (2, i32=0x7F), (5, i64=0x7E)
    let body = encode_body(&[(2, 0x7F), (5, 0x7E)], &[0x0B]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("single_body_multiple_local_entries", r1, r2, r3);
    let bodies = r1.unwrap();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0].locals.len(), 2);
}

#[test]
fn body_with_nontrivial_code() {
    // locals: (1, f32=0x7D)
    // code: i32.const 42 (0x41 0x2A), drop (0x1A), end (0x0B)
    let body = encode_body(&[(1, 0x7D)], &[0x41, 0x2A, 0x1A, 0x0B]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("body_with_nontrivial_code", r1, r2, r3);
    let bodies = r1.unwrap();
    assert_eq!(bodies[0].code, vec![0x41, 0x2A, 0x1A, 0x0B]);
}

#[test]
fn multiple_bodies() {
    let b1 = encode_body(&[], &[0x0B]);
    let b2 = encode_body(&[(3, 0x7F)], &[0x01, 0x0B]);
    let b3 = encode_body(&[(1, 0x7E), (2, 0x7C)], &[0x41, 0x00, 0x1A, 0x0B]);
    let data = encode_code_section(&[b1, b2, b3]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("multiple_bodies", r1, r2, r3);
    let bodies = r1.unwrap();
    assert_eq!(bodies.len(), 3);
    assert!(bodies[0].locals.is_empty());
    assert_eq!(bodies[1].locals.len(), 1);
    assert_eq!(bodies[2].locals.len(), 2);
}

#[test]
fn error_missing_end() {
    // Code that doesn't end with 0x0B
    let body = encode_body(&[], &[0x01]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("error_missing_end", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn error_bad_value_type() {
    // Invalid value type byte 0xFF in locals
    let body = encode_body(&[(1, 0xFF)], &[0x0B]);
    let data = encode_code_section(&[body]);
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("error_bad_value_type", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn error_truncated_body() {
    // body_size says 100 but only 2 bytes follow
    let mut data = leb128_u32(1); // count = 1
    data.extend(leb128_u32(100)); // body_size = 100
    data.extend(&[0x00, 0x0B]);   // only 2 bytes of body
    let r1 = w1::decode_code::decode_code_section(&data);
    let r2 = w2::decode_code::decode_code_section(&data);
    let r3 = w3::decode_code::decode_code_section(&data);
    compare_three!("error_truncated_body", r1, r2, r3);
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_C0DE_0009);
    for i in 0..200 {
        let len = (rng.next_u32() % 64) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::decode_code::decode_code_section(&payload);
        let r2 = w2::decode_code::decode_code_section(&payload);
        let r3 = w3::decode_code::decode_code_section(&payload);
        compare_three!(&format!("lfsr_fuzz[{}]", i), r1, r2, r3);
    }
}
