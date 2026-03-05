use crate::compare_three;
use crate::helpers::Lfsr64;

fn leb128_encode_u32(buf: &mut Vec<u8>, mut val: u32) {
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 { byte |= 0x80; }
        buf.push(byte);
        if val == 0 { break; }
    }
}

fn encode_limits(buf: &mut Vec<u8>, min: u32, max: Option<u32>) {
    match max {
        Some(m) => { buf.push(0x01); leb128_encode_u32(buf, min); leb128_encode_u32(buf, m); }
        None    => { buf.push(0x00); leb128_encode_u32(buf, min); }
    }
}

fn encode_table_section(tables: &[(u8, u32, Option<u32>)]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, tables.len() as u32);
    for &(elem_type, min, max) in tables {
        buf.push(elem_type);
        encode_limits(&mut buf, min, max);
    }
    buf
}

#[test]
fn empty_table_section() {
    let data = encode_table_section(&[]);
    let r1 = w1::decode_table::decode_table_section(&data);
    let r2 = w2::decode_table::decode_table_section(&data);
    let r3 = w3::decode_table::decode_table_section(&data);
    compare_three!("empty_table", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_table() {
    let data = encode_table_section(&[(0x70, 10, None)]);
    let r1 = w1::decode_table::decode_table_section(&data);
    let r2 = w2::decode_table::decode_table_section(&data);
    let r3 = w3::decode_table::decode_table_section(&data);
    compare_three!("single_table", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn table_with_max() {
    let data = encode_table_section(&[(0x70, 5, Some(100))]);
    let r1 = w1::decode_table::decode_table_section(&data);
    let r2 = w2::decode_table::decode_table_section(&data);
    let r3 = w3::decode_table::decode_table_section(&data);
    compare_three!("table_with_max", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn invalid_elem_type() {
    let data = encode_table_section(&[(0xFF, 1, None)]);
    let r1 = w1::decode_table::decode_table_section(&data);
    let r2 = w2::decode_table::decode_table_section(&data);
    let r3 = w3::decode_table::decode_table_section(&data);
    compare_three!("invalid_elem_type", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn truncated_table() {
    let data: Vec<u8> = vec![0x01]; // count=1 but no table type data
    let r1 = w1::decode_table::decode_table_section(&data);
    let r2 = w2::decode_table::decode_table_section(&data);
    let r3 = w3::decode_table::decode_table_section(&data);
    compare_three!("truncated_table", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_table() {
    let mut rng = Lfsr64::new(0xCAFE_AB1E_0001);
    for i in 0..200 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::decode_table::decode_table_section(&payload);
        let r2 = w2::decode_table::decode_table_section(&payload);
        let r3 = w3::decode_table::decode_table_section(&payload);
        compare_three!(format!("lfsr_fuzz_table_{}", i), r1, r2, r3);
    }
}
