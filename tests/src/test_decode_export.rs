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

fn encode_string(buf: &mut Vec<u8>, s: &str) {
    leb128_encode_u32(buf, s.len() as u32);
    buf.extend_from_slice(s.as_bytes());
}

fn encode_export_section(exports: &[(&str, u8, u32)]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, exports.len() as u32);
    for &(name, kind, index) in exports {
        encode_string(&mut buf, name);
        buf.push(kind);
        leb128_encode_u32(&mut buf, index);
    }
    buf
}

const EK_FUNCTION: u8 = 0;
const EK_TABLE: u8 = 1;
const EK_MEMORY: u8 = 2;
const EK_GLOBAL: u8 = 3;

#[test]
fn empty_export_section() {
    let data = encode_export_section(&[]);
    let r1 = w1::decode_export::decode_export_section(&data);
    let r2 = w2::decode_export::decode_export_section(&data);
    let r3 = w3::decode_export::decode_export_section(&data);
    compare_three!("empty_export", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_function_export() {
    let data = encode_export_section(&[("main", EK_FUNCTION, 0)]);
    let r1 = w1::decode_export::decode_export_section(&data);
    let r2 = w2::decode_export::decode_export_section(&data);
    let r3 = w3::decode_export::decode_export_section(&data);
    compare_three!("single_function_export", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].name, "main");
}

#[test]
fn multiple_exports() {
    let data = encode_export_section(&[
        ("func0", EK_FUNCTION, 0),
        ("tbl",   EK_TABLE,    0),
        ("mem",   EK_MEMORY,   0),
        ("g",     EK_GLOBAL,   7),
    ]);
    let r1 = w1::decode_export::decode_export_section(&data);
    let r2 = w2::decode_export::decode_export_section(&data);
    let r3 = w3::decode_export::decode_export_section(&data);
    compare_three!("multiple_exports", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 4);
}

#[test]
fn invalid_kind_byte() {
    let data = encode_export_section(&[("bad", 0xFF, 0)]);
    let r1 = w1::decode_export::decode_export_section(&data);
    let r2 = w2::decode_export::decode_export_section(&data);
    let r3 = w3::decode_export::decode_export_section(&data);
    compare_three!("invalid_kind", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn truncated_export() {
    let data: Vec<u8> = vec![0x01]; // count=1 but no data
    let r1 = w1::decode_export::decode_export_section(&data);
    let r2 = w2::decode_export::decode_export_section(&data);
    let r3 = w3::decode_export::decode_export_section(&data);
    compare_three!("truncated_export", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz_export() {
    let mut rng = Lfsr64::new(0xBEEF_DEAD_E001);
    for i in 0..200 {
        let len = (rng.next_u32() % 48) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::decode_export::decode_export_section(&payload);
        let r2 = w2::decode_export::decode_export_section(&payload);
        let r3 = w3::decode_export::decode_export_section(&payload);
        compare_three!(format!("lfsr_fuzz_export_{}", i), r1, r2, r3);
    }
}
