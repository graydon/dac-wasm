use crate::compare_three;
use crate::helpers::Lfsr64;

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

/// Encode a function section payload: count + type indices as LEB128.
fn encode_function_section(indices: &[u32]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, indices.len() as u32);
    for &idx in indices {
        leb128_encode_u32(&mut buf, idx);
    }
    buf
}

#[test]
fn empty_section() {
    let data = encode_function_section(&[]);
    let r1 = w1::decode_function::decode_function_section(&data);
    let r2 = w2::decode_function::decode_function_section(&data);
    let r3 = w3::decode_function::decode_function_section(&data);
    compare_three!("empty_function_section", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_index() {
    let data = encode_function_section(&[42]);
    let r1 = w1::decode_function::decode_function_section(&data);
    let r2 = w2::decode_function::decode_function_section(&data);
    let r3 = w3::decode_function::decode_function_section(&data);
    compare_three!("single_index", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0], 42);
}

#[test]
fn multiple_indices() {
    let data = encode_function_section(&[0, 1, 2, 300, 0xFFFF]);
    let r1 = w1::decode_function::decode_function_section(&data);
    let r2 = w2::decode_function::decode_function_section(&data);
    let r3 = w3::decode_function::decode_function_section(&data);
    compare_three!("multiple_indices", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 5);
    assert_eq!(v[3], 300);
    assert_eq!(v[4], 0xFFFF);
}

#[test]
fn truncated_payload() {
    // count says 2 entries but only provide 1
    let data: Vec<u8> = vec![0x02, 0x00];
    let r1 = w1::decode_function::decode_function_section(&data);
    let r2 = w2::decode_function::decode_function_section(&data);
    let r3 = w3::decode_function::decode_function_section(&data);
    compare_three!("truncated_function", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xF00D_CAFE_0001);
    for i in 0..200 {
        let len = (rng.next_u32() % 24) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();

        let r1 = w1::decode_function::decode_function_section(&payload);
        let r2 = w2::decode_function::decode_function_section(&payload);
        let r3 = w3::decode_function::decode_function_section(&payload);
        compare_three!(format!("lfsr_fuzz_func_{}", i), r1, r2, r3);
    }
}
