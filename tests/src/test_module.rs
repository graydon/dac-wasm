use crate::compare_three;
use crate::helpers::Lfsr64;

// ── helpers ──────────────────────────────────────────────────────────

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

fn leb128_u32(val: u32) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, val);
    buf
}

/// Encode a type section payload from (params, results) slices.
fn encode_type_section_payload(types: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, types.len() as u32);
    for (params, results) in types {
        buf.push(0x60);
        leb128_encode_u32(&mut buf, params.len() as u32);
        buf.extend_from_slice(params);
        leb128_encode_u32(&mut buf, results.len() as u32);
        buf.extend_from_slice(results);
    }
    buf
}

/// Encode a function section payload: count + type indices.
fn encode_function_section_payload(indices: &[u32]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, indices.len() as u32);
    for &idx in indices {
        leb128_encode_u32(&mut buf, idx);
    }
    buf
}

/// Encode a single function body (body_size‐prefixed).
fn encode_body(locals: &[(u32, u8)], code: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    leb128_encode_u32(&mut body, locals.len() as u32);
    for &(count, vtype) in locals {
        leb128_encode_u32(&mut body, count);
        body.push(vtype);
    }
    body.extend_from_slice(code);
    let mut result = leb128_u32(body.len() as u32);
    result.extend(body);
    result
}

/// Encode a code section payload from pre-encoded bodies.
fn encode_code_section_payload(bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut data = leb128_u32(bodies.len() as u32);
    for b in bodies {
        data.extend(b);
    }
    data
}

/// Encode an export section payload. Each entry: (name, kind, index).
fn encode_export_section_payload(exports: &[(&str, u8, u32)]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, exports.len() as u32);
    for &(name, kind, index) in exports {
        leb128_encode_u32(&mut buf, name.len() as u32);
        buf.extend_from_slice(name.as_bytes());
        buf.push(kind);
        leb128_encode_u32(&mut buf, index);
    }
    buf
}

/// Encode a memory section payload.
fn encode_memory_section_payload(mems: &[(u32, Option<u32>)]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, mems.len() as u32);
    for &(min, max) in mems {
        match max {
            Some(m) => {
                buf.push(0x01);
                leb128_encode_u32(&mut buf, min);
                leb128_encode_u32(&mut buf, m);
            }
            None => {
                buf.push(0x00);
                leb128_encode_u32(&mut buf, min);
            }
        }
    }
    buf
}

/// Encode a start section payload.
fn encode_start_section_payload(func_idx: u32) -> Vec<u8> {
    leb128_u32(func_idx)
}

/// Encode an import section payload.
fn encode_import_section_payload(imports: &[(&str, &str, u8, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    leb128_encode_u32(&mut buf, imports.len() as u32);
    for &(module, field, kind, extra) in imports {
        leb128_encode_u32(&mut buf, module.len() as u32);
        buf.extend_from_slice(module.as_bytes());
        leb128_encode_u32(&mut buf, field.len() as u32);
        buf.extend_from_slice(field.as_bytes());
        buf.push(kind);
        buf.extend_from_slice(extra);
    }
    buf
}

/// Build a wasm binary from header + section entries: (section_id, payload).
fn build_wasm_module(sections: &[(u8, &[u8])]) -> Vec<u8> {
    let mut out = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
    for (id, payload) in sections {
        out.push(*id);
        leb128_encode_u32(&mut out, payload.len() as u32);
        out.extend_from_slice(payload);
    }
    out
}

const I32: u8 = 0x7F;

// ── tests ────────────────────────────────────────────────────────────

#[test]
fn empty_module() {
    let data = build_wasm_module(&[]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("empty_module", r1, r2, r3);
    let m = r1.unwrap();
    assert!(m.types.is_empty());
    assert!(m.imports.is_empty());
    assert!(m.functions.is_empty());
    assert!(m.tables.is_empty());
    assert!(m.memories.is_empty());
    assert!(m.globals.is_empty());
    assert!(m.exports.is_empty());
    assert!(m.start.is_none());
    assert!(m.elements.is_empty());
    assert!(m.code.is_empty());
    assert!(m.data.is_empty());
}

#[test]
fn module_with_type_section() {
    // One function type: () -> i32
    let type_payload = encode_type_section_payload(&[(&[], &[I32])]);
    let data = build_wasm_module(&[(1, &type_payload)]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_type_section", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.types.len(), 1);
    assert!(m.functions.is_empty());
}

#[test]
fn module_with_type_and_function() {
    let type_payload = encode_type_section_payload(&[(&[], &[I32])]);
    let func_payload = encode_function_section_payload(&[0]);
    let data = build_wasm_module(&[(1, &type_payload), (3, &func_payload)]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_type_and_function", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.types.len(), 1);
    assert_eq!(m.functions.len(), 1);
    assert_eq!(m.functions[0], 0);
}

#[test]
fn module_with_type_function_code() {
    let type_payload = encode_type_section_payload(&[(&[], &[I32])]);
    let func_payload = encode_function_section_payload(&[0]);
    let body = encode_body(&[], &[0x41, 0x2A, 0x0B]); // i32.const 42, end
    let code_payload = encode_code_section_payload(&[body]);
    let data = build_wasm_module(&[
        (1, &type_payload),
        (3, &func_payload),
        (10, &code_payload),
    ]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_type_function_code", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.types.len(), 1);
    assert_eq!(m.functions.len(), 1);
    assert_eq!(m.code.len(), 1);
    assert_eq!(m.code[0].code, vec![0x41, 0x2A, 0x0B]);
}

#[test]
fn module_with_export() {
    let export_payload = encode_export_section_payload(&[("main", 0, 0)]);
    let data = build_wasm_module(&[(7, &export_payload)]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_export", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.exports.len(), 1);
    assert_eq!(m.exports[0].name, "main");
}

#[test]
fn module_with_memory() {
    let mem_payload = encode_memory_section_payload(&[(1, Some(256))]);
    let data = build_wasm_module(&[(5, &mem_payload)]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_memory", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.memories.len(), 1);
}

#[test]
fn module_with_start() {
    let start_payload = encode_start_section_payload(3);
    let data = build_wasm_module(&[(8, &start_payload)]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_start", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.start, Some(3));
}

#[test]
fn module_with_custom_sections() {
    // Custom sections (id=0) should be skipped
    let custom_payload = b"\x04test\x01\x02\x03"; // name "test" + random bytes
    let type_payload = encode_type_section_payload(&[(&[], &[])]);
    let data = build_wasm_module(&[
        (0, custom_payload.as_slice()),
        (1, &type_payload),
        (0, custom_payload.as_slice()),
    ]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_with_custom_sections", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.types.len(), 1);
}

#[test]
fn error_bad_header() {
    // Invalid magic bytes
    let data = vec![0x01, 0x02, 0x03, 0x04, 0x01, 0x00, 0x00, 0x00];
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("error_bad_header", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn module_multiple_sections() {
    // type + import + function + memory + export + code
    let type_payload = encode_type_section_payload(&[(&[I32], &[I32]), (&[], &[])]);
    let import_payload = encode_import_section_payload(&[
        ("env", "log", 0, &leb128_u32(1)), // function import, type index 1
    ]);
    let func_payload = encode_function_section_payload(&[0]);
    let mem_payload = encode_memory_section_payload(&[(1, None)]);
    let export_payload = encode_export_section_payload(&[("add", 0, 1)]);
    let body = encode_body(&[], &[0x20, 0x00, 0x0B]); // local.get 0, end
    let code_payload = encode_code_section_payload(&[body]);
    let data = build_wasm_module(&[
        (1, &type_payload),
        (2, &import_payload),
        (3, &func_payload),
        (5, &mem_payload),
        (7, &export_payload),
        (10, &code_payload),
    ]);
    let r1 = w1::module::decode_module(&data);
    let r2 = w2::module::decode_module(&data);
    let r3 = w3::module::decode_module(&data);
    compare_three!("module_multiple_sections", r1, r2, r3);
    let m = r1.unwrap();
    assert_eq!(m.types.len(), 2);
    assert_eq!(m.imports.len(), 1);
    assert_eq!(m.functions.len(), 1);
    assert_eq!(m.memories.len(), 1);
    assert_eq!(m.exports.len(), 1);
    assert_eq!(m.code.len(), 1);
    assert!(m.start.is_none());
}

#[test]
fn lfsr_fuzz_modules() {
    let mut rng = Lfsr64::new(0xDECA_F00D_0001);
    for i in 0..200 {
        let len = (rng.next_u32() % 128) as usize + 8;
        // Start with valid header, rest is random
        let mut data = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
        for _ in 8..len {
            data.push(rng.next_u8());
        }
        let r1 = w1::module::decode_module(&data);
        let r2 = w2::module::decode_module(&data);
        let r3 = w3::module::decode_module(&data);
        compare_three!(&format!("lfsr_fuzz_module_{}", i), r1, r2, r3);
    }
}
