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

/// Encode an element segment: table_index(LEB), init_expr bytes, count(LEB), func indices(LEBs).
fn encode_element_segment(buf: &mut Vec<u8>, table_index: u32, init_expr: &[u8], func_indices: &[u32]) {
    leb128_encode_u32(buf, table_index);
    buf.extend_from_slice(init_expr);
    leb128_encode_u32(buf, func_indices.len() as u32);
    for &idx in func_indices {
        leb128_encode_u32(buf, idx);
    }
}

/// Encode a full element section payload with the given segments.
fn encode_element_section(segments: &[(u32, &[u8], &[u32])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, segments.len() as u32);
    for &(table_index, init_expr, func_indices) in segments {
        encode_element_segment(&mut buf, table_index, init_expr, func_indices);
    }
    buf
}

/// An i32.const init expr: opcode 0x41, value as signed LEB128, then 0x0B end.
fn i32_const_expr(val: i32) -> Vec<u8> {
    let mut buf = vec![0x41];
    leb128_encode_i32(&mut buf, val);
    buf.push(0x0B);
    buf
}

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

macro_rules! decode_element_three {
    ($data:expr) => {{
        let d = $data;
        let r1 = w1::decode_element::decode_element_section(&d);
        let r2 = w2::decode_element::decode_element_section(&d);
        let r3 = w3::decode_element::decode_element_section(&d);
        (r1, r2, r3)
    }};
}

#[test]
fn empty_element_section() {
    let data = encode_element_section(&[]);
    let (r1, r2, r3) = decode_element_three!(data);
    compare_three!("empty_element_section", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 0);
}

#[test]
fn single_segment_one_func() {
    let expr = i32_const_expr(0);
    let data = encode_element_section(&[(0, &expr, &[42])]);
    let (r1, r2, r3) = decode_element_three!(data);
    compare_three!("single_segment_one_func", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0].func_indices.len(), 1);
}

#[test]
fn multiple_segments() {
    let expr0 = i32_const_expr(0);
    let expr1 = i32_const_expr(10);
    let data = encode_element_section(&[
        (0, &expr0, &[1, 2, 3]),
        (0, &expr1, &[100]),
    ]);
    let (r1, r2, r3) = decode_element_three!(data);
    compare_three!("multiple_segments", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs.len(), 2);
}

#[test]
fn multiple_func_indices() {
    let expr = i32_const_expr(5);
    let data = encode_element_section(&[(0, &expr, &[0, 1, 2, 3, 4, 5, 6, 7])]);
    let (r1, r2, r3) = decode_element_three!(data);
    compare_three!("multiple_func_indices", r1, r2, r3);
    let segs = r1.unwrap();
    assert_eq!(segs[0].func_indices.len(), 8);
}

#[test]
fn truncated_element_section() {
    // count says 1 but no segment data follows
    let data: Vec<u8> = vec![0x01];
    let (r1, r2, r3) = decode_element_three!(data);
    compare_three!("truncated_element", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_element() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_0009);
    for i in 0..500 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let (r1, r2, r3) = decode_element_three!(payload);
        compare_three!(format!("lfsr_fuzz_element_{}", i), r1, r2, r3);
    }
}
