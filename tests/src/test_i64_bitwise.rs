/// Tests for i64 bitwise operations via WAT, comparing w1/w2/w3.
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
fn test_i64_and_or_xor() {
    let wat = "(module
  (func (export \"do_and\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.and)
  (func (export \"do_or\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.or)
  (func (export \"do_xor\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.xor))";
    let a = 0xFF00FF00FF00FF00u64 as i64; // -71777214294589696
    let b = 0x0F0F0F0F0F0F0F0Fi64;       // 1085102592571150095
    for (label, export, expected) in [
        ("and", "do_and", a & b),
        ("or", "do_or", a | b),
        ("xor", "do_xor", a ^ b),
    ] {
        let r1 = run_wat!(w1, wat, export, vec![w1::values::Value::I64(a), w1::values::Value::I64(b)]);
        let r2 = run_wat!(w2, wat, export, vec![w2::values::Value::I64(a), w2::values::Value::I64(b)]);
        let r3 = run_wat!(w3, wat, export, vec![w3::values::Value::I64(a), w3::values::Value::I64(b)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_shl() {
    let wat = "(module
  (func (export \"do_shl\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.shl))";
    for (label, shift, expected) in [
        ("shl_0", 0i64, 1i64),
        ("shl_1", 1, 2),
        ("shl_63", 63, i64::MIN),
        ("shl_64_wrap", 64, 1), // mod 64 wrapping
    ] {
        let r1 = run_wat!(w1, wat, "do_shl", vec![w1::values::Value::I64(1), w1::values::Value::I64(shift)]);
        let r2 = run_wat!(w2, wat, "do_shl", vec![w2::values::Value::I64(1), w2::values::Value::I64(shift)]);
        let r3 = run_wat!(w3, wat, "do_shl", vec![w3::values::Value::I64(1), w3::values::Value::I64(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_shr_u() {
    let wat = "(module
  (func (export \"do_shr_u\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.shr_u))";
    for (label, val, shift, expected) in [
        ("shr_u_half", i64::MIN, 1i64, 4611686018427387904i64),
        ("shr_u_neg1", -1i64, 32, 4294967295i64),
        ("shr_u_wrap", 1i64, 64, 1i64), // mod 64
    ] {
        let r1 = run_wat!(w1, wat, "do_shr_u", vec![w1::values::Value::I64(val), w1::values::Value::I64(shift)]);
        let r2 = run_wat!(w2, wat, "do_shr_u", vec![w2::values::Value::I64(val), w2::values::Value::I64(shift)]);
        let r3 = run_wat!(w3, wat, "do_shr_u", vec![w3::values::Value::I64(val), w3::values::Value::I64(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_shr_s() {
    let wat = "(module
  (func (export \"do_shr_s\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.shr_s))";
    for (label, val, shift, expected) in [
        ("shr_s_neg1", -1i64, 1i64, -1i64),
        ("shr_s_min", i64::MIN, 1, -4611686018427387904i64),
        ("shr_s_pos", 16i64, 2, 4i64),
    ] {
        let r1 = run_wat!(w1, wat, "do_shr_s", vec![w1::values::Value::I64(val), w1::values::Value::I64(shift)]);
        let r2 = run_wat!(w2, wat, "do_shr_s", vec![w2::values::Value::I64(val), w2::values::Value::I64(shift)]);
        let r3 = run_wat!(w3, wat, "do_shr_s", vec![w3::values::Value::I64(val), w3::values::Value::I64(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_clz_ctz() {
    let wat = "(module
  (func (export \"do_clz\") (param i64) (result i64) local.get 0 i64.clz)
  (func (export \"do_ctz\") (param i64) (result i64) local.get 0 i64.ctz))";
    for (label, export, val, expected) in [
        ("clz_0", "do_clz", 0i64, 64i64),
        ("clz_1", "do_clz", 1, 63),
        ("clz_neg1", "do_clz", -1i64, 0),
        ("ctz_0", "do_ctz", 0i64, 64),
        ("ctz_1", "do_ctz", 1, 0),
        ("ctz_min", "do_ctz", i64::MIN, 63),
    ] {
        let r1 = run_wat!(w1, wat, export, vec![w1::values::Value::I64(val)]);
        let r2 = run_wat!(w2, wat, export, vec![w2::values::Value::I64(val)]);
        let r3 = run_wat!(w3, wat, export, vec![w3::values::Value::I64(val)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_popcnt() {
    let wat = "(module
  (func (export \"do_popcnt\") (param i64) (result i64) local.get 0 i64.popcnt))";
    for (label, val, expected) in [
        ("pop_0", 0i64, 0i64),
        ("pop_neg1", -1i64, 64),
        ("pop_alt", 0x5555555555555555i64, 32),
        ("pop_1", 1i64, 1),
    ] {
        let r1 = run_wat!(w1, wat, "do_popcnt", vec![w1::values::Value::I64(val)]);
        let r2 = run_wat!(w2, wat, "do_popcnt", vec![w2::values::Value::I64(val)]);
        let r3 = run_wat!(w3, wat, "do_popcnt", vec![w3::values::Value::I64(val)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_rotl_rotr() {
    let wat = "(module
  (func (export \"do_rotl\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.rotl)
  (func (export \"do_rotr\") (param i64 i64) (result i64) local.get 0 local.get 1 i64.rotr))";
    for (label, export, val, shift, expected) in [
        ("rotl_1_1", "do_rotl", 1i64, 1i64, 2i64),
        ("rotl_min_1", "do_rotl", i64::MIN, 1, 1i64),
        ("rotl_identity", "do_rotl", 42i64, 64, 42i64),
        ("rotr_1_1", "do_rotr", 1i64, 1, i64::MIN),
        ("rotr_2_1", "do_rotr", 2i64, 1, 1i64),
    ] {
        let r1 = run_wat!(w1, wat, export, vec![w1::values::Value::I64(val), w1::values::Value::I64(shift)]);
        let r2 = run_wat!(w2, wat, export, vec![w2::values::Value::I64(val), w2::values::Value::I64(shift)]);
        let r3 = run_wat!(w3, wat, export, vec![w3::values::Value::I64(val), w3::values::Value::I64(shift)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I64(expected)]), "{label}");
    }
}

#[test]
fn test_i64_eqz() {
    let wat = "(module
  (func (export \"do_eqz\") (param i64) (result i32) local.get 0 i64.eqz))";
    for (label, val, expected) in [
        ("eqz_0", 0i64, 1i32),
        ("eqz_1", 1i64, 0),
        ("eqz_neg1", -1i64, 0),
        ("eqz_min", i64::MIN, 0),
    ] {
        let r1 = run_wat!(w1, wat, "do_eqz", vec![w1::values::Value::I64(val)]);
        let r2 = run_wat!(w2, wat, "do_eqz", vec![w2::values::Value::I64(val)]);
        let r3 = run_wat!(w3, wat, "do_eqz", vec![w3::values::Value::I64(val)]);
        compare_three!(label, r1, r2, r3);
        assert_eq!(r1, Ok(vec![w1::values::Value::I32(expected)]), "{label}");
    }
}
