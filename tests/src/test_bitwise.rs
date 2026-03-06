/// Tests for i32 bitwise operations via WAT, comparing w1/w2/w3.
use crate::compare_three;

macro_rules! run_wat {
    ($cr:ident, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export($export).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

#[test]
fn test_and_or_xor() {
    let wat = "(module
  (func (export \"do_and\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.and)
  (func (export \"do_or\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.or)
  (func (export \"do_xor\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.xor))";
    let a = 0xFF00FF00u32 as i32; // -16711936
    let b = 0x0F0F0F0Fi32;       // 252645135
    for (label, export, expected) in [
        ("and", "do_and", (a & b)),
        ("or", "do_or", (a | b)),
        ("xor", "do_xor", (a ^ b)),
    ] {
        let args1 = vec![w1::values::Value::I32(a), w1::values::Value::I32(b)];
        let args2 = vec![w2::values::Value::I32(a), w2::values::Value::I32(b)];
        let args3 = vec![w3::values::Value::I32(a), w3::values::Value::I32(b)];
        let r1 = run_wat!(w1, wat, export, args1);
        let r2 = run_wat!(w2, wat, export, args2);
        let r3 = run_wat!(w3, wat, export, args3);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label} value check");
    }
}

#[test]
fn test_shl() {
    let wat = "(module
  (func (export \"do_shl\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.shl))";
    for (label, shift, expected) in [
        ("shl_0", 0i32, 1i32),
        ("shl_1", 1, 2),
        ("shl_31", 31, 0x80000000u32 as i32),
        ("shl_32_wrap", 32, 1), // wasm wraps mod 32
    ] {
        let r1 = run_wat!(w1, wat, "do_shl", vec![w1::values::Value::I32(1), w1::values::Value::I32(shift)]);
        let r2 = run_wat!(w2, wat, "do_shl", vec![w2::values::Value::I32(1), w2::values::Value::I32(shift)]);
        let r3 = run_wat!(w3, wat, "do_shl", vec![w3::values::Value::I32(1), w3::values::Value::I32(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_shr_u() {
    let wat = "(module
  (func (export \"do_shr_u\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.shr_u))";
    for (label, val, shift, expected) in [
        ("shr_u_half", 0x80000000u32 as i32, 1i32, 0x40000000i32),
        ("shr_u_neg1", -1i32, 16, 0x0000FFFFi32),
        ("shr_u_wrap", 1i32, 32, 1i32), // mod 32
    ] {
        let r1 = run_wat!(w1, wat, "do_shr_u", vec![w1::values::Value::I32(val), w1::values::Value::I32(shift)]);
        let r2 = run_wat!(w2, wat, "do_shr_u", vec![w2::values::Value::I32(val), w2::values::Value::I32(shift)]);
        let r3 = run_wat!(w3, wat, "do_shr_u", vec![w3::values::Value::I32(val), w3::values::Value::I32(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_shr_s() {
    let wat = "(module
  (func (export \"do_shr_s\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.shr_s))";
    for (label, val, shift, expected) in [
        ("shr_s_neg1", -1i32, 1i32, -1i32),
        ("shr_s_msb", 0x80000000u32 as i32, 1, 0xC0000000u32 as i32),
        ("shr_s_pos", 16i32, 2, 4i32),
    ] {
        let r1 = run_wat!(w1, wat, "do_shr_s", vec![w1::values::Value::I32(val), w1::values::Value::I32(shift)]);
        let r2 = run_wat!(w2, wat, "do_shr_s", vec![w2::values::Value::I32(val), w2::values::Value::I32(shift)]);
        let r3 = run_wat!(w3, wat, "do_shr_s", vec![w3::values::Value::I32(val), w3::values::Value::I32(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_clz_ctz() {
    let wat = "(module
  (func (export \"do_clz\") (param i32) (result i32) local.get 0 i32.clz)
  (func (export \"do_ctz\") (param i32) (result i32) local.get 0 i32.ctz))";
    for (label, export, val, expected) in [
        ("clz_0", "do_clz", 0i32, 32i32),
        ("clz_1", "do_clz", 1, 31),
        ("clz_neg1", "do_clz", -1, 0),
        ("ctz_0", "do_ctz", 0, 32),
        ("ctz_1", "do_ctz", 1, 0),
        ("ctz_msb", "do_ctz", 0x80000000u32 as i32, 31),
    ] {
        let r1 = run_wat!(w1, wat, export, vec![w1::values::Value::I32(val)]);
        let r2 = run_wat!(w2, wat, export, vec![w2::values::Value::I32(val)]);
        let r3 = run_wat!(w3, wat, export, vec![w3::values::Value::I32(val)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_popcnt() {
    let wat = "(module
  (func (export \"do_popcnt\") (param i32) (result i32) local.get 0 i32.popcnt))";
    for (label, val, expected) in [
        ("pop_0", 0i32, 0i32),
        ("pop_neg1", -1, 32),
        ("pop_alt", 0x55555555i32, 16),
        ("pop_1", 1, 1),
    ] {
        let r1 = run_wat!(w1, wat, "do_popcnt", vec![w1::values::Value::I32(val)]);
        let r2 = run_wat!(w2, wat, "do_popcnt", vec![w2::values::Value::I32(val)]);
        let r3 = run_wat!(w3, wat, "do_popcnt", vec![w3::values::Value::I32(val)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_rotl_rotr() {
    let wat = "(module
  (func (export \"do_rotl\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.rotl)
  (func (export \"do_rotr\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.rotr))";
    for (label, export, val, shift, expected) in [
        ("rotl_1_1", "do_rotl", 1i32, 1i32, 2i32),
        ("rotl_msb_1", "do_rotl", 0x80000000u32 as i32, 1, 1),
        ("rotl_identity", "do_rotl", 42, 32, 42),
        ("rotr_1_1", "do_rotr", 1, 1, 0x80000000u32 as i32),
        ("rotr_2_1", "do_rotr", 2, 1, 1),
    ] {
        let r1 = run_wat!(w1, wat, export, vec![w1::values::Value::I32(val), w1::values::Value::I32(shift)]);
        let r2 = run_wat!(w2, wat, export, vec![w2::values::Value::I32(val), w2::values::Value::I32(shift)]);
        let r3 = run_wat!(w3, wat, export, vec![w3::values::Value::I32(val), w3::values::Value::I32(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}

#[test]
fn test_bitwise_combo() {
    // Computes (a AND b) OR ((a XOR -1) AND c) — effectively (a & b) | (!a & c)
    let wat = "(module
  (func (export \"combo\") (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 i32.and
    local.get 0 i32.const -1 i32.xor local.get 2 i32.and
    i32.or))";
    let a = 0xFF00FF00u32 as i32;
    let b = 0x0F0F0F0Fi32;
    let c = 0x12345678i32;
    // expected: (a & b) | (!a & c)
    // !a = 0x00FF00FF, a & b = 0x0F000F00, !a & c = 0x00340078
    // result = 0x0F340F78 = 255397752
    let expected = (a & b) | ((!a) & c);
    let r1 = run_wat!(w1, wat, "combo", vec![w1::values::Value::I32(a), w1::values::Value::I32(b), w1::values::Value::I32(c)]);
    let r2 = run_wat!(w2, wat, "combo", vec![w2::values::Value::I32(a), w2::values::Value::I32(b), w2::values::Value::I32(c)]);
    let r3 = run_wat!(w3, wat, "combo", vec![w3::values::Value::I32(a), w3::values::Value::I32(b), w3::values::Value::I32(c)]);
    compare_three!("bitwise_combo", r1, r2, r3);
    assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "combo value");
}
