use crate::compare_three;
use crate::helpers::Lfsr64;

/// Helper: encode a u32 as unsigned LEB128.
fn leb128_encode_u32(buf: &mut Vec<u8>, mut val: u32) {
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

/// Helper: encode an i32 as signed LEB128.
fn leb128_encode_i32(buf: &mut Vec<u8>, mut val: i32) {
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
}

/// An i32.const init expr: opcode 0x41, value as signed LEB128, then 0x0B end.
fn i32_const_expr(val: i32) -> Vec<u8> {
    let mut buf = vec![0x41];
    leb128_encode_i32(&mut buf, val);
    buf.push(0x0B);
    buf
}

/// Encode a data segment: memory_index(LEB), init_expr bytes, size(LEB), raw bytes.
fn encode_data_segment(buf: &mut Vec<u8>, memory_index: u32, init_expr: &[u8], data: &[u8]) {
    leb128_encode_u32(buf, memory_index);
    buf.extend_from_slice(init_expr);
    leb128_encode_u32(buf, data.len() as u32);
    buf.extend_from_slice(data);
}

/// Encode a full data section payload with the given segments.
fn encode_data_section(segments: &[(u32, &[u8], &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, segments.len() as u32);
    for &(memory_index, init_expr, data) in segments {
        encode_data_segment(&mut buf, memory_index, init_expr, data);
    }
    buf
}

macro_rules! decode_data_three {
    ($data:expr) => {{
        let d = $data;
        let r1 = w1::decode_data::decode_data_section(&d);
        let r2 = w2::decode_data::decode_data_section(&d);
        let r3 = w3::decode_data::decode_data_section(&d);
        (r1, r2, r3)
    }};
}

#[test]
fn empty_data_section() {
    let data = encode_data_section(&[]);
    let (r1, r2, r3) = decode_data_three!(data);
    compare_three!("empty_data_section", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 0);
}

#[test]
fn single_segment_with_data() {
    let expr = i32_const_expr(0);
    let payload = b"hello wasm";
    let data = encode_data_section(&[(0, &expr, payload)]);
    let (r1, r2, r3) = decode_data_three!(data);
    compare_three!("single_segment_with_data", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0].data, payload);
}

#[test]
fn empty_data_payload() {
    let expr = i32_const_expr(0);
    let data = encode_data_section(&[(0, &expr, &[])]);
    let (r1, r2, r3) = decode_data_three!(data);
    compare_three!("empty_data_payload", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0].data.len(), 0);
}

#[test]
fn multiple_data_segments() {
    let expr0 = i32_const_expr(0);
    let expr1 = i32_const_expr(256);
    let data = encode_data_section(&[
        (0, &expr0, b"first"),
        (0, &expr1, b"second segment"),
    ]);
    let (r1, r2, r3) = decode_data_three!(data);
    compare_three!("multiple_data_segments", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs.len(), 2);
}

#[test]
fn truncated_data_section() {
    // count says 1 but no segment data follows
    let data: Vec<u8> = vec![0x01];
    let (r1, r2, r3) = decode_data_three!(data);
    compare_three!("truncated_data", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_data() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_000A);
    for i in 0..500 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let (r1, r2, r3) = decode_data_three!(payload);
        compare_three!(format!("lfsr_fuzz_data_{}", i), r1, r2, r3);
    }
}
