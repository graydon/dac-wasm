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

/// Encode a global section payload.
/// Each entry: (value_type_byte, mutable, init_opcode, init_immediate_bytes).
fn encode_global_section(entries: &[(u8, bool, u8, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, entries.len() as u32);
    for &(vt, mutable, opcode, imm) in entries {
        buf.push(vt); // value_type
        buf.push(if mutable { 1 } else { 0 }); // mutability
        buf.push(opcode); // init expr opcode
        buf.extend_from_slice(imm); // immediate
        buf.push(0x0B); // end byte
    }
    buf
}

/// Helper: encode i32 value as signed LEB128 bytes.
fn i32_imm(val: i32) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_i32(&mut buf, val);
    buf
}

macro_rules! decode_global_three {
    ($data:expr) => {{
        let d = $data;
        let r1 = w1::decode_global::decode_global_section(&d);
        let r2 = w2::decode_global::decode_global_section(&d);
        let r3 = w3::decode_global::decode_global_section(&d);
        (r1, r2, r3)
    }};
}

#[test]
fn empty_global_section() {
    let data = encode_global_section(&[]);
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("empty_global_section", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 0);
}

#[test]
fn single_mutable_i32() {
    let imm = i32_imm(42);
    let data = encode_global_section(&[(0x7f, true, 0x41, &imm)]);
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("single_mutable_i32", r1, r2, r3);
    let entries = r1.unwrap();
    assert_eq!(entries.len(), 1);
}

#[test]
fn single_immutable_f64() {
    let imm = 3.14f64.to_le_bytes();
    let data = encode_global_section(&[(0x7c, false, 0x44, &imm)]);
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("single_immutable_f64", r1, r2, r3);
    let entries = r1.unwrap();
    assert_eq!(entries.len(), 1);
}

#[test]
fn multiple_globals() {
    let imm_i32 = i32_imm(100);
    let imm_f32 = 2.5f32.to_le_bytes();
    let imm_i64_bytes = {
        let mut buf = Vec::new();
        // encode i64 value 999 as signed LEB128
        let mut val: i64 = 999;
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
    };
    let data = encode_global_section(&[
        (0x7f, true, 0x41, &imm_i32),   // mutable i32
        (0x7d, false, 0x43, &imm_f32),  // immutable f32
        (0x7e, false, 0x42, &imm_i64_bytes), // immutable i64
    ]);
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("multiple_globals", r1, r2, r3);
    let entries = r1.unwrap();
    assert_eq!(entries.len(), 3);
}

#[test]
fn invalid_init_expr_in_global() {
    // valid global type (i32, mutable) but invalid init opcode 0x00
    let mut data = Vec::new();
    leb128_encode_u32(&mut data, 1); // count = 1
    data.push(0x7f); // value_type = i32
    data.push(0x01); // mutable = true
    data.push(0x00); // invalid opcode
    data.push(0x0B); // end byte
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("invalid_init_expr", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn truncated_global_section() {
    // count says 1 but no data follows
    let data: Vec<u8> = vec![0x01];
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("truncated_global", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn empty_payload() {
    let data: Vec<u8> = vec![];
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("empty_payload", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn global_with_global_get_init() {
    // A global initialized via global.get(3)
    let mut imm = Vec::new();
    leb128_encode_u32(&mut imm, 3);
    let data = encode_global_section(&[(0x7f, false, 0x23, &imm)]);
    let (r1, r2, r3) = decode_global_three!(data);
    compare_three!("global_get_init", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn lfsr_fuzz_global() {
    let mut rng = Lfsr64::new(0xCAFE_BABE_0006);
    for i in 0..500 {
        let len = (rng.next_u32() % 32) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let (r1, r2, r3) = decode_global_three!(payload);
        compare_three!(format!("lfsr_fuzz_global_{}", i), r1, r2, r3);
    }
}
