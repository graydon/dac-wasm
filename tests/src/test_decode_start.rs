use crate::compare_three;
use crate::helpers::Lfsr64;

#[test]
fn valid_start_index() {
    let data: Vec<u8> = vec![0x05]; // index = 5
    let r1 = w1::decode_start::decode_start_section(&data);
    let r2 = w2::decode_start::decode_start_section(&data);
    let r3 = w3::decode_start::decode_start_section(&data);
    compare_three!("valid_start_index", r1, r2, r3);
    assert_eq!(r1.unwrap(), 5);
}

#[test]
fn zero_start_index() {
    let data: Vec<u8> = vec![0x00];
    let r1 = w1::decode_start::decode_start_section(&data);
    let r2 = w2::decode_start::decode_start_section(&data);
    let r3 = w3::decode_start::decode_start_section(&data);
    compare_three!("zero_start_index", r1, r2, r3);
    assert_eq!(r1.unwrap(), 0);
}

#[test]
fn large_start_index() {
    // 624485 encoded as LEB128: [0xE5, 0x8E, 0x26]
    let data: Vec<u8> = vec![0xE5, 0x8E, 0x26];
    let r1 = w1::decode_start::decode_start_section(&data);
    let r2 = w2::decode_start::decode_start_section(&data);
    let r3 = w3::decode_start::decode_start_section(&data);
    compare_three!("large_start_index", r1, r2, r3);
    assert_eq!(r1.unwrap(), 624485);
}

#[test]
fn empty_start_payload() {
    let data: Vec<u8> = vec![];
    let r1 = w1::decode_start::decode_start_section(&data);
    let r2 = w2::decode_start::decode_start_section(&data);
    let r3 = w3::decode_start::decode_start_section(&data);
    compare_three!("empty_start_payload", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_start() {
    let mut rng = Lfsr64::new(0xDEAD_00AA_0001);
    for i in 0..200 {
        let len = (rng.next_u32() % 12) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::decode_start::decode_start_section(&payload);
        let r2 = w2::decode_start::decode_start_section(&payload);
        let r3 = w3::decode_start::decode_start_section(&payload);
        compare_three!(format!("lfsr_fuzz_start_{}", i), r1, r2, r3);
    }
}
