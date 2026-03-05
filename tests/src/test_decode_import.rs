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

/// Encode a length-prefixed UTF-8 string.
fn encode_string(buf: &mut Vec<u8>, s: &str) {
    leb128_encode_u32(buf, s.len() as u32);
    buf.extend_from_slice(s.as_bytes());
}

/// Encode a full import section payload from a list of import descriptors.
/// Each descriptor: (module, field, external_kind_byte, extra_bytes).
fn encode_import_section(imports: &[(&str, &str, u8, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, imports.len() as u32);
    for &(module, field, kind, extra) in imports {
        encode_string(&mut buf, module);
        encode_string(&mut buf, field);
        buf.push(kind);
        buf.extend_from_slice(extra);
    }
    buf
}

/// Encode resizable limits: flags byte + min + optional max (all LEB128).
fn encode_limits(buf: &mut Vec<u8>, min: u32, max: Option<u32>) {
    match max {
        Some(m) => {
            buf.push(0x01);
            leb128_encode_u32(buf, min);
            leb128_encode_u32(buf, m);
        }
        None => {
            buf.push(0x00);
            leb128_encode_u32(buf, min);
        }
    }
}

// External kind constants
const EK_FUNCTION: u8 = 0;
const EK_TABLE: u8 = 1;
const EK_MEMORY: u8 = 2;
const EK_GLOBAL: u8 = 3;

#[test]
fn empty_imports() {
    let data = encode_import_section(&[]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("empty_imports", r1, r2, r3);
    assert!(r1.unwrap().is_empty());
}

#[test]
fn function_import() {
    // Function import: type index 5
    let mut extra = Vec::new();
    leb128_encode_u32(&mut extra, 5);
    let data = encode_import_section(&[("env", "foo", EK_FUNCTION, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("function_import", r1, r2, r3);
    let v = r1.unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].module, "env");
    assert_eq!(v[0].field, "foo");
}

#[test]
fn table_import() {
    // Table import: elem_type=0x70 (FuncRef), limits min=10
    let mut extra = Vec::new();
    extra.push(0x70); // FuncRef
    encode_limits(&mut extra, 10, None);
    let data = encode_import_section(&[("js", "tbl", EK_TABLE, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("table_import", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn memory_import_no_max() {
    // Memory import: limits min=1, no max
    let mut extra = Vec::new();
    encode_limits(&mut extra, 1, None);
    let data = encode_import_section(&[("env", "mem", EK_MEMORY, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("memory_import_no_max", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn memory_import_with_max() {
    // Memory import: limits min=1, max=256
    let mut extra = Vec::new();
    encode_limits(&mut extra, 1, Some(256));
    let data = encode_import_section(&[("env", "mem", EK_MEMORY, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("memory_import_with_max", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn global_import_immutable() {
    // Global import: i32, immutable
    let extra: Vec<u8> = vec![0x7f, 0x00]; // i32, mutable=false
    let data = encode_import_section(&[("env", "g", EK_GLOBAL, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("global_import_immutable", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn global_import_mutable() {
    // Global import: f64, mutable
    let extra: Vec<u8> = vec![0x7c, 0x01]; // f64, mutable=true
    let data = encode_import_section(&[("env", "g2", EK_GLOBAL, &extra)]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("global_import_mutable", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 1);
}

#[test]
fn multiple_imports() {
    let mut func_extra = Vec::new();
    leb128_encode_u32(&mut func_extra, 0);

    let mut mem_extra = Vec::new();
    encode_limits(&mut mem_extra, 2, Some(10));

    let data = encode_import_section(&[
        ("env", "fn0", EK_FUNCTION, &func_extra),
        ("env", "mem0", EK_MEMORY, &mem_extra),
    ]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("multiple_imports", r1, r2, r3);
    assert_eq!(r1.unwrap().len(), 2);
}

#[test]
fn invalid_external_kind() {
    // External kind 0xFF is invalid
    let data = encode_import_section(&[("env", "bad", 0xFF, &[])]);
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("invalid_external_kind", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn invalid_utf8_module_name() {
    // Manually build payload with invalid UTF-8 in module name
    let mut data = Vec::new();
    leb128_encode_u32(&mut data, 1); // 1 import
    // module name: 2 bytes of invalid UTF-8
    leb128_encode_u32(&mut data, 2);
    data.push(0xFF);
    data.push(0xFE);
    // field name: valid
    encode_string(&mut data, "f");
    data.push(EK_FUNCTION);
    leb128_encode_u32(&mut data, 0);

    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("invalid_utf8_module", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn truncated_payload() {
    // count says 1 import but no data follows
    let data: Vec<u8> = vec![0x01];
    let r1 = w1::decode_import::decode_import_section(&data);
    let r2 = w2::decode_import::decode_import_section(&data);
    let r3 = w3::decode_import::decode_import_section(&data);
    compare_three!("truncated_import", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn lfsr_fuzz() {
    let mut rng = Lfsr64::new(0xBEEF_DEAD_0002);
    for i in 0..200 {
        let len = (rng.next_u32() % 48) as usize;
        let payload: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();

        let r1 = w1::decode_import::decode_import_section(&payload);
        let r2 = w2::decode_import::decode_import_section(&payload);
        let r3 = w3::decode_import::decode_import_section(&payload);
        compare_three!(format!("lfsr_fuzz_import_{}", i), r1, r2, r3);
    }
}
