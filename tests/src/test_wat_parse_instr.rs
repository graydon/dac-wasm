use crate::compare_three;

macro_rules! cmp_instr {
    ($label:expr, $input:expr) => {{
        let t1 = w1::wat_lexer::tokenize($input).unwrap();
        let t2 = w2::wat_lexer::tokenize($input).unwrap();
        let t3 = w3::wat_lexer::tokenize($input).unwrap();
        let mut nc1 = w1::wat_names::NameContext::new();
        let mut nc2 = w2::wat_names::NameContext::new();
        let mut nc3 = w3::wat_names::NameContext::new();
        let r1 = w1::wat_parse_instr::parse_instructions(&t1, &mut nc1);
        let r2 = w2::wat_parse_instr::parse_instructions(&t2, &mut nc2);
        let r3 = w3::wat_parse_instr::parse_instructions(&t3, &mut nc3);
        compare_three!($label, r1, r2, r3);
    }};
}

#[test]
fn test_simple_ops() {
    for (label, input) in [
        ("nop", "nop"),
        ("unreachable", "unreachable"),
        ("return", "return"),
        ("drop", "drop"),
        ("select", "select"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_i32_arithmetic() {
    for (label, input) in [
        ("i32.add", "i32.add"),
        ("i32.sub", "i32.sub"),
        ("i32.mul", "i32.mul"),
        ("i32.div_s", "i32.div_s"),
        ("i32.clz", "i32.clz"),
        ("i32.rotl", "i32.rotl"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_i64_arithmetic() {
    for (label, input) in [
        ("i64.add", "i64.add"),
        ("i64.sub", "i64.sub"),
        ("i64.shr_u", "i64.shr_u"),
        ("i64.popcnt", "i64.popcnt"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_f32_ops() {
    for (label, input) in [
        ("f32.add", "f32.add"),
        ("f32.abs", "f32.abs"),
        ("f32.sqrt", "f32.sqrt"),
        ("f32.min", "f32.min"),
        ("f32.copysign", "f32.copysign"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_f64_ops() {
    for (label, input) in [
        ("f64.mul", "f64.mul"),
        ("f64.neg", "f64.neg"),
        ("f64.ceil", "f64.ceil"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_comparisons() {
    for (label, input) in [
        ("i32.eq", "i32.eq"),
        ("i32.lt_s", "i32.lt_s"),
        ("i64.eqz", "i64.eqz"),
        ("f32.le", "f32.le"),
        ("f64.gt", "f64.gt"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_conversions() {
    for (label, input) in [
        ("i32.wrap_i64", "i32.wrap_i64"),
        ("i64.extend_i32_s", "i64.extend_i32_s"),
        ("f32.convert_i32_s", "f32.convert_i32_s"),
        ("f64.promote_f32", "f64.promote_f32"),
        ("i32.reinterpret_f32", "i32.reinterpret_f32"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_constants() {
    for (label, input) in [
        ("i32.const 42", "i32.const 42"),
        ("i64.const 100", "i64.const 100"),
        ("f32.const 3.14", "f32.const 3.14"),
        ("f64.const 1.5e10", "f64.const 1.5e10"),
        ("i32.const -1", "i32.const -1"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_float_special_consts() {
    for (label, input) in [
        ("f32.const inf", "f32.const inf"),
        ("f32.const -inf", "f32.const -inf"),
        ("f32.const nan", "f32.const nan"),
        ("f64.const inf", "f64.const inf"),
        ("f64.const nan", "f64.const nan"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_local_get_set() {
    for (label, input) in [
        ("local.get 0", "local.get 0"),
        ("local.set 1", "local.set 1"),
        ("local.tee 2", "local.tee 2"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_global_get_set() {
    for (label, input) in [
        ("global.get 0", "global.get 0"),
        ("global.set 1", "global.set 1"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_br_call() {
    for (label, input) in [
        ("br 0", "br 0"),
        ("br_if 1", "br_if 1"),
        ("call 2", "call 2"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_br_table() {
    cmp_instr!("br_table", "br_table 0 1 2 3");
}

#[test]
fn test_memory_ops() {
    for (label, input) in [
        ("memory.size", "memory.size"),
        ("memory.grow", "memory.grow"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_block_instructions() {
    for (label, input) in [
        ("block end", "block end"),
        ("loop end", "loop end"),
        ("block (result i32) end", "block (result i32) end"),
        ("block (result i64) end", "block (result i64) end"),
        ("block (result f32) end", "block (result f32) end"),
        ("block (result f64) end", "block (result f64) end"),
        ("loop (result i32) end", "loop (result i32) end"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_if_else() {
    cmp_instr!("if else end", "if else end");
}

#[test]
fn test_memory_load_store() {
    for (label, input) in [
        ("i32.load bare", "i32.load"),
        ("i64.load bare", "i64.load"),
        ("i32.load offset=4", "i32.load offset=4"),
        ("i32.load offset=4 align=2", "i32.load offset=4 align=2"),
        ("i32.store bare", "i32.store"),
        ("i64.store bare", "i64.store"),
        ("i32.load8_u bare", "i32.load8_u"),
        ("i64.load32_s bare", "i64.load32_s"),
    ] {
        cmp_instr!(label, input);
    }
}

#[test]
fn test_instruction_sequence() {
    let input = "i32.const 1 i32.const 2 i32.add";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_instr::parse_instructions(&t1, &mut w1::wat_names::NameContext::new());
    let r2 = w2::wat_parse_instr::parse_instructions(&t2, &mut w2::wat_names::NameContext::new());
    let r3 = w3::wat_parse_instr::parse_instructions(&t3, &mut w3::wat_names::NameContext::new());
    compare_three!("instr_sequence", r1, r2, r3);
    // Verify we got 3 instructions
    let (instrs, _) = r1.unwrap();
    assert_eq!(instrs.len(), 3, "expected 3 instructions");
}

#[test]
fn test_call_indirect_type_syntax() {
    // Both bare index and (type N) syntax should produce the same result
    cmp_instr!("call_indirect_bare", "call_indirect 0");
    cmp_instr!("call_indirect_type", "call_indirect (type 0)");
    // Verify they produce the same instruction
    let t1 = w1::wat_lexer::tokenize("call_indirect 0").unwrap();
    let t2 = w1::wat_lexer::tokenize("call_indirect (type 0)").unwrap();
    let mut nc = w1::wat_names::NameContext::new();
    let (r1, _) = w1::wat_parse_instr::parse_instruction(&t1, &mut nc).unwrap();
    let (r2, _) = w1::wat_parse_instr::parse_instruction(&t2, &mut nc).unwrap();
    assert_eq!(format!("{:?}", r1), format!("{:?}", r2));
}
