#[allow(unused_imports)]
use crate::compare_three;
use crate::helpers::Lfsr64;

/// Encode i32 as signed LEB128.
fn leb128_i32(mut val: i32) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        let done = (val == 0 && byte & 0x40 == 0) || (val == -1 && byte & 0x40 != 0);
        if !done {
            byte |= 0x80;
        }
        buf.push(byte);
        if done {
            break;
        }
    }
    buf
}

/// Encode i64 as signed LEB128.
fn leb128_i64(mut val: i64) -> Vec<u8> {
    let mut buf = Vec::new();
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        let done = (val == 0 && byte & 0x40 == 0) || (val == -1 && byte & 0x40 != 0);
        if !done {
            byte |= 0x80;
        }
        buf.push(byte);
        if done {
            break;
        }
    }
    buf
}

/// Encode u32 as unsigned LEB128.
fn leb128_u32(mut val: u32) -> Vec<u8> {
    let mut buf = Vec::new();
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
    buf
}

macro_rules! tri {
    ($label:expr, $code:expr) => {{
        let data: &[u8] = $code;
        let r1 = w1::instruction::parse_instructions(data);
        let r2 = w2::instruction::parse_instructions(data);
        let r3 = w3::instruction::parse_instructions(data);
        compare_three!($label, r1, r2, r3);
    }};
}

#[test]
fn simple_no_immediate_opcodes() {
    // unreachable, nop, drop, select, end, return, else
    tri!("unreachable", &[0x00]);
    tri!("nop", &[0x01]);
    tri!("else", &[0x05]);
    tri!("end", &[0x0b]);
    tri!("return", &[0x0f]);
    tri!("drop", &[0x1a]);
    tri!("select", &[0x1b]);
    tri!("multi_no_imm", &[0x00, 0x01, 0x1a, 0x1b, 0x0f, 0x0b]);
}

#[test]
fn block_loop_if_block_types() {
    for &(name, opcode) in &[("block", 0x02u8), ("loop", 0x03), ("if", 0x04)] {
        tri!(&format!("{}_empty", name), &[opcode, 0x40]);
        tri!(&format!("{}_i32", name), &[opcode, 0x7f]);
        tri!(&format!("{}_i64", name), &[opcode, 0x7e]);
        tri!(&format!("{}_f32", name), &[opcode, 0x7d]);
        tri!(&format!("{}_f64", name), &[opcode, 0x7c]);
    }
}

#[test]
fn br_and_br_if() {
    for depth in [0u32, 1, 127, 128, 0xFFFF] {
        let mut br = vec![0x0c];
        br.extend_from_slice(&leb128_u32(depth));
        tri!(&format!("br_{}", depth), &br);

        let mut br_if = vec![0x0d];
        br_if.extend_from_slice(&leb128_u32(depth));
        tri!(&format!("br_if_{}", depth), &br_if);
    }
}

#[test]
fn br_table() {
    // br_table with 3 targets + default
    let mut code = vec![0x0e];
    code.extend_from_slice(&leb128_u32(3)); // count
    for &t in &[0u32, 1, 2] {
        code.extend_from_slice(&leb128_u32(t));
    }
    code.extend_from_slice(&leb128_u32(10)); // default
    tri!("br_table_3", &code);

    // br_table with 0 targets
    let mut code0 = vec![0x0e];
    code0.extend_from_slice(&leb128_u32(0));
    code0.extend_from_slice(&leb128_u32(5)); // default only
    tri!("br_table_0", &code0);
}

#[test]
fn call_and_call_indirect() {
    for idx in [0u32, 42, 300] {
        let mut c = vec![0x10];
        c.extend_from_slice(&leb128_u32(idx));
        tri!(&format!("call_{}", idx), &c);

        let mut ci = vec![0x11];
        ci.extend_from_slice(&leb128_u32(idx));
        ci.push(0x00); // reserved
        tri!(&format!("call_indirect_{}", idx), &ci);
    }
}

#[test]
fn variable_ops() {
    let ops: &[(&str, u8)] = &[
        ("get_local", 0x20), ("set_local", 0x21), ("tee_local", 0x22),
        ("get_global", 0x23), ("set_global", 0x24),
    ];
    for &(name, opcode) in ops {
        for idx in [0u32, 5, 1000] {
            let mut code = vec![opcode];
            code.extend_from_slice(&leb128_u32(idx));
            tri!(&format!("{}_{}", name, idx), &code);
        }
    }
}

#[test]
fn memory_load_store_ops() {
    // Test a representative load and store with MemArg
    let load_ops: &[u8] = &[0x28, 0x2c, 0x30, 0x34]; // i32.load, i32.load8_s, i64.load8_s, i64.load32_s
    let store_ops: &[u8] = &[0x36, 0x3a, 0x3c, 0x3e]; // i32.store, i32.store8, i64.store8, i64.store32
    for &opcode in load_ops.iter().chain(store_ops.iter()) {
        let mut code = vec![opcode];
        code.extend_from_slice(&leb128_u32(2));   // align
        code.extend_from_slice(&leb128_u32(100)); // offset
        tri!(&format!("memop_0x{:02x}", opcode), &code);
    }
}

#[test]
fn current_memory_and_grow_memory() {
    tri!("current_memory", &[0x3f, 0x00]);
    tri!("grow_memory", &[0x40, 0x00]);
}

#[test]
fn i32_const_values() {
    for &val in &[0i32, 1, -1, 127, -128, 100000, -100000] {
        let mut code = vec![0x41];
        code.extend_from_slice(&leb128_i32(val));
        tri!(&format!("i32const_{}", val), &code);
    }
}

#[test]
fn i64_const_values() {
    for &val in &[0i64, 1, -1, 0x7FFF_FFFF_FFFF, -0x8000_0000_0000] {
        let mut code = vec![0x42];
        code.extend_from_slice(&leb128_i64(val));
        tri!(&format!("i64const_{}", val), &code);
    }
}

#[test]
fn f32_const_and_f64_const() {
    let mut code32 = vec![0x43];
    code32.extend_from_slice(&1.5f32.to_le_bytes());
    tri!("f32const_1.5", &code32);

    let mut code64 = vec![0x44];
    code64.extend_from_slice(&(-3.14f64).to_le_bytes());
    tri!("f64const_-3.14", &code64);
}

#[test]
fn arithmetic_comparison_conversion_no_imm() {
    // Spot-check a few opcodes from each group
    let opcodes: &[u8] = &[
        0x45, 0x46, 0x50, 0x5b, 0x61, // comparisons
        0x67, 0x6a, 0x79, 0x7c,       // i32/i64 arithmetic
        0x8b, 0x92, 0x99, 0xa0,       // f32/f64 arithmetic
        0xa7, 0xac, 0xb2, 0xb7, 0xbc, 0xbf, // conversions
    ];
    for &op in opcodes {
        tri!(&format!("no_imm_0x{:02x}", op), &[op]);
    }
}

#[test]
fn mixed_instruction_sequence() {
    let mut code = Vec::new();
    code.push(0x01); // nop
    code.extend_from_slice(&[0x02, 0x40]); // block empty
    code.extend_from_slice(&[0x41]); code.extend_from_slice(&leb128_i32(42)); // i32.const 42
    code.push(0x1a); // drop
    code.push(0x0b); // end
    code.extend_from_slice(&[0x20]); code.extend_from_slice(&leb128_u32(0)); // get_local 0
    code.push(0x0f); // return
    tri!("mixed_sequence", &code);
}

#[test]
fn error_invalid_opcode() {
    // 0x06..0x0A are unused in MVP
    tri!("invalid_opcode_0x06", &[0x06]);
    tri!("invalid_opcode_0x08", &[0x08]);
}

#[test]
fn error_truncated_input() {
    // br without depth
    tri!("truncated_br", &[0x0c]);
    // i32.load without memarg
    tri!("truncated_load", &[0x28]);
    // call_indirect missing reserved byte
    let mut ci = vec![0x11];
    ci.extend_from_slice(&leb128_u32(0));
    tri!("truncated_call_indirect", &ci);
    // f32.const with only 2 bytes
    tri!("truncated_f32const", &[0x43, 0x00, 0x00]);
}

#[test]
fn randomized_sequences() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_CAFE_1234);
    for i in 0..200 {
        let len = (rng.next() % 20) as usize + 1;
        let data: Vec<u8> = (0..len).map(|_| rng.next_u8()).collect();
        let r1 = w1::instruction::parse_instructions(&data);
        let r2 = w2::instruction::parse_instructions(&data);
        let r3 = w3::instruction::parse_instructions(&data);
        compare_three!(&format!("lfsr_fuzz[{}]", i), r1, r2, r3);
    }
}
