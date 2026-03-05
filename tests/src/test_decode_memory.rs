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

fn encode_memory_section(mems: &[(u32, Option<u32>)]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, mems.len() as u32);
    for &(min, max) in mems {
        encode_limits(&mut buf, min, max);
    }
    buf
}

#[test]
fn empty_memory_section() {
    let data = encode_memory_section(&[]);
    let r1 = w1::decode_memory::decode_memory_section(&data);
    let r2 = w2::decode_memory::decode_memory_section(&data);
    let r3 = w3::decode_memory::decode_memory_section(&data);
    compare_three!("empty_memory", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_memory_no_max() {
    let data = encode_memory_section(&[(1, None)]);
    let r1 = w1::decode_memory::decode_memory_section(&data);
    let r2 = w2::decode_memory::decode_memory_section(&data);
    let r3 = w3::decode_memory::decode_memory_section(&data);
    compare_three!("single_memory_no_max", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn single_memory_with_max() {
    let data = encode_memory_section(&[(1, Some(256))]);
    let r1 = w1::decode_memory::decode_memory_section(&data);
    let r2 = w2::decode_memory::decode_memory_section(&data);
    let r3 = w3::decode_memory::decode_memory_section(&data);
    compare_three!("single_memory_with_max", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn truncated_memory() {
    let data: Vec<u8> = vec![0x01]; // count=1 but no limits
    let r1 = w1::decode_memory::decode_memory_section(&data);
    let r2 = w2::decode_memory::decode_memory_section(&data);
    let r3 = w3::decode_memory::decode_memory_section(&data);
    compare_three!("truncated_memory", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_memory() {
    let mut rng = Lfsr64::new(0xCAFE_0000_AE01);
    for i in 0..200 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::decode_memory::decode_memory_section(&payload);
        let r2 = w2::decode_memory::decode_memory_section(&payload);
        let r3 = w3::decode_memory::decode_memory_section(&payload);
        compare_three!(format!("lfsr_fuzz_memory_{}", i), r1, r2, r3);
    }
}
