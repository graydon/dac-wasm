/// Tests for i64 arithmetic instructions via WAT, comparing w1/w2/w3.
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
fn test_i64_add_sub() {
    let wat = "(module
  (func (export \"add\") (result i64) i64.const 9223372036854775807 i64.const 1 i64.add)
  (func (export \"sub\") (result i64) i64.const -9223372036854775807 i64.const 2 i64.sub))";
    for (name, export) in [("add", "add"), ("sub", "sub")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}

#[test]
fn test_i64_mul() {
    let wat = "(module
  (func (export \"go\") (result i64) i64.const 4294967296 i64.const 4294967296 i64.mul))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i64_mul_wrap", r1, r2, r3);
}

#[test]
fn test_i64_div_s() {
    let wat = "(module
  (func (export \"normal\") (result i64) i64.const -100 i64.const 7 i64.div_s)
  (func (export \"by_neg\") (result i64) i64.const 100 i64.const -3 i64.div_s))";
    for (name, export) in [("normal", "normal"), ("by_neg", "by_neg")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}

#[test]
fn test_i64_div_u() {
    let wat = "(module
  (func (export \"go\") (result i64) i64.const -1 i64.const 2 i64.div_u))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i64_div_u", r1, r2, r3);
}

#[test]
fn test_i64_rem() {
    let wat = "(module
  (func (export \"rem_s\") (result i64) i64.const -7 i64.const 3 i64.rem_s)
  (func (export \"rem_u\") (result i64) i64.const -1 i64.const 3 i64.rem_u))";
    for (name, export) in [("rem_s", "rem_s"), ("rem_u", "rem_u")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}

#[test]
fn test_i64_bitwise() {
    let wat = "(module
  (func (export \"and\") (result i64) i64.const 0xFF00FF00FF00FF00 i64.const 0x0F0F0F0F0F0F0F0F i64.and)
  (func (export \"or\") (result i64) i64.const 0xFF00000000000000 i64.const 0x00000000000000FF i64.or)
  (func (export \"xor\") (result i64) i64.const -1 i64.const -1 i64.xor))";
    for (name, export) in [("and", "and"), ("or", "or"), ("xor", "xor")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}

#[test]
fn test_i64_shifts() {
    let wat = "(module
  (func (export \"shl\") (result i64) i64.const 1 i64.const 63 i64.shl)
  (func (export \"shr_s\") (result i64) i64.const -1 i64.const 1 i64.shr_s)
  (func (export \"shr_u\") (result i64) i64.const -1 i64.const 1 i64.shr_u))";
    for (name, export) in [("shl", "shl"), ("shr_s", "shr_s"), ("shr_u", "shr_u")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}

#[test]
fn test_i64_rotl_rotr() {
    let wat = "(module
  (func (export \"rotl\") (result i64) i64.const 1 i64.const 1 i64.rotl)
  (func (export \"rotr\") (result i64) i64.const 1 i64.const 1 i64.rotr))";
    for (name, export) in [("rotl", "rotl"), ("rotr", "rotr")] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(name, r1, r2, r3);
    }
}
