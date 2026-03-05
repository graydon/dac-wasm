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

/// Encode a type section payload from (params, results) slices.
fn encode_type_section(types: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, types.len() as u32);
    for (params, results) in types {
        buf.push(0x60); // form byte
        leb128_encode_u32(&mut buf, params.len() as u32);
        buf.extend_from_slice(params);
        leb128_encode_u32(&mut buf, results.len() as u32);
        buf.extend_from_slice(results);
    }
    buf
}

const I32: u8 = 0x7f;
const I64: u8 = 0x7e;
const F32: u8 = 0x7d;
const F64: u8 = 0x7c;

#[test]
fn empty_type_section() {
    let data = encode_type_section(&[]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("empty_type_section", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn single_void_func() {
    let data = encode_type_section(&[(&[], &[])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("single_void_func", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(format!("{:?}", v[0].params), "[]");
    assert_eq!(format!("{:?}", v[0].results), "[]");
}

#[test]
fn single_i32_to_i32() {
    let data = encode_type_section(&[(&[I32], &[I32])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("single_i32_to_i32", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
}

#[test]
fn multi_param_func() {
    let data = encode_type_section(&[(&[I32, I64, F32, F64], &[I32])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("multi_param_func", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].params.len(), 4);
    assert_eq!(v[0].results.len(), 1);
}

#[test]
fn multiple_types() {
    let data = encode_type_section(&[
        (&[], &[]),
        (&[I32], &[I32]),
        (&[I64, F32], &[F64]),
    ]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("multiple_types", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 3);
}

#[test]
fn no_return_value() {
    let data = encode_type_section(&[(&[I32, I64], &[])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("no_return_value", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v[0].results.len(), 0);
}

#[test]
fn invalid_form_byte() {
    // Use form byte 0x50 instead of 0x60
    let mut data = Vec::new();
    leb128_encode_u32(&mut data, 1);
    data.push(0x50); // wrong form byte
    leb128_encode_u32(&mut data, 0);
    leb128_encode_u32(&mut data, 0);

    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("invalid_form_byte", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn invalid_param_type() {
    // 0xFF is not a valid value type
    let data = encode_type_section(&[(&[0xFF], &[])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("invalid_param_type", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn too_many_returns() {
    // 2 return values — violates MVP limit of at most 1
    let data = encode_type_section(&[(&[], &[I32, I32])]);
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("too_many_returns", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn truncated_payload() {
    // count says 1 entry but data is empty after that
    let data: Vec<u8> = vec![0x01];
    let r1 = w1::decode_type::decode_type_section(&data);
    let r2 = w2::decode_type::decode_type_section(&data);
    let r3 = w3::decode_type::decode_type_section(&data);
    compare_three!("truncated_payload", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xDECAF_0042);
    for i in 0..200 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();

        let r1 = w1::decode_type::decode_type_section(&payload);
        let r2 = w2::decode_type::decode_type_section(&payload);
        let r3 = w3::decode_type::decode_type_section(&payload);
        compare_three!(format!("lfsr_fuzz_{}", i), r1, r2, r3);
    }
}
