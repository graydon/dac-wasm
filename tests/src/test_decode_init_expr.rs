use crate::compare_three;
use crate::helpers::Lfsr64;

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

/// Build an init expr byte sequence: opcode + immediate + 0x0B end byte.
fn make_init_expr(opcode: u8, immediate: &[u8]) -> Vec<u8> {
    let mut buf = vec![opcode];
    buf.extend_from_slice(immediate);
    buf.push(0x0B);
    buf
}

macro_rules! decode_init_expr_three {
    ($data:expr) => {{
        let d = $data;
        let r1 = { let mut r = w1::binary::BinaryReader::new(&d); w1::decode_init_expr::decode_init_expr(&mut r) };
        let r2 = { let mut r = w2::binary::BinaryReader::new(&d); w2::decode_init_expr::decode_init_expr(&mut r) };
        let r3 = { let mut r = w3::binary::BinaryReader::new(&d); w3::decode_init_expr::decode_init_expr(&mut r) };
        (r1, r2, r3)
    }};
}

#[test]
fn i32_const_zero() {
    let data = make_init_expr(0x41, &encode_varint32(0));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i32_const_zero", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i32_const_neg1() {
    let data = make_init_expr(0x41, &encode_varint32(-1));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i32_const_neg1", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i32_const_max() {
    let data = make_init_expr(0x41, &encode_varint32(i32::MAX));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i32_const_max", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i32_const_min() {
    let data = make_init_expr(0x41, &encode_varint32(i32::MIN));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i32_const_min", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i64_const_zero() {
    let data = make_init_expr(0x42, &encode_varint64(0));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i64_const_zero", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i64_const_neg1() {
    let data = make_init_expr(0x42, &encode_varint64(-1));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i64_const_neg1", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i64_const_max() {
    let data = make_init_expr(0x42, &encode_varint64(i64::MAX));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i64_const_max", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn i64_const_min() {
    let data = make_init_expr(0x42, &encode_varint64(i64::MIN));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("i64_const_min", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn f32_const_pi() {
    let bytes = 3.14f32.to_le_bytes();
    let data = make_init_expr(0x43, &bytes);
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("f32_const_pi", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn f32_const_zero() {
    let bytes = 0.0f32.to_le_bytes();
    let data = make_init_expr(0x43, &bytes);
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("f32_const_zero", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn f64_const_pi() {
    let bytes = 3.14f64.to_le_bytes();
    let data = make_init_expr(0x44, &bytes);
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("f64_const_pi", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn f64_const_zero() {
    let bytes = 0.0f64.to_le_bytes();
    let data = make_init_expr(0x44, &bytes);
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("f64_const_zero", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn global_get_zero() {
    let data = make_init_expr(0x23, &encode_varuint32(0));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("global_get_zero", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn global_get_large() {
    let data = make_init_expr(0x23, &encode_varuint32(1000));
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("global_get_large", r1, r2, r3);
    assert!(r1.is_ok());
}

#[test]
fn invalid_opcode() {
    let data: Vec<u8> = vec![0x00, 0x0B];
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("invalid_opcode", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn missing_end_byte() {
    // Valid i32.const(0) but no 0x0B terminator
    let data: Vec<u8> = vec![0x41, 0x00];
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("missing_end_byte", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn wrong_end_byte() {
    // Valid i32.const(0) but wrong terminator byte
    let data: Vec<u8> = vec![0x41, 0x00, 0xFF];
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("wrong_end_byte", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn empty_input() {
    let data: Vec<u8> = vec![];
    let (r1, r2, r3) = decode_init_expr_three!(data);
    compare_three!("empty_input", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_init_expr() {
    let mut rng = Lfsr64::new(0xBEEF_CAFE_0007);
    for i in 0..500 {
        let len = (rng.next_u32() % 16) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let (r1, r2, r3) = decode_init_expr_three!(payload);
        compare_three!(format!("lfsr_fuzz_init_expr_{}", i), r1, r2, r3);
    }
}
