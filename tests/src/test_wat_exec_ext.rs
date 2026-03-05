/// Extended WAT end-to-end tests — more instruction categories.
use crate::compare_three;

macro_rules! run_wat {
    ($cr:ident, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[0];
        let (_, idx) = mi.find_export($export)
            .expect(&format!("export '{}' not found", $export));
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

#[test]
fn test_select() {
    let wat = "\
(module
  (func (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 local.get 2 select)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(10), w1::values::Value::I32(20), w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(10), w2::values::Value::I32(20), w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(10), w3::values::Value::I32(20), w3::values::Value::I32(1)]);
    compare_three!("select_true", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(10), w1::values::Value::I32(20), w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(10), w2::values::Value::I32(20), w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(10), w3::values::Value::I32(20), w3::values::Value::I32(0)]);
    compare_three!("select_false", r1, r2, r3);
}

#[test]
fn test_drop() {
    let wat = "\
(module
  (func (result i32)
    i32.const 99 i32.const 42 drop)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("drop", r1, r2, r3);
}

#[test]
fn test_br_table() {
    let wat = "\
(module
  (func (param i32) (result i32)
    block block block
      local.get 0
      br_table 0 1 2
    end
    i32.const 10 return
    end
    i32.const 20 return
    end
    i32.const 30)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0)]);
    compare_three!("br_table_0", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1)]);
    compare_three!("br_table_1", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("br_table_default", r1, r2, r3);
}

#[test]
fn test_memory_grow() {
    let wat = "\
(module
  (memory 1)
  (func (result i32)
    i32.const 1 memory.grow)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("memory_grow", r1, r2, r3);
}

#[test]
fn test_memory_size() {
    let wat = "\
(module
  (memory 2)
  (func (result i32) memory.size)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("memory_size", r1, r2, r3);
}

#[test]
fn test_f32_ops() {
    let wat = "\
(module
  (func (param f32 f32) (result f32)
    local.get 0 local.get 1 f32.add)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::F32(1.5), w1::values::Value::F32(2.25)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::F32(1.5), w2::values::Value::F32(2.25)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::F32(1.5), w3::values::Value::F32(2.25)]);
    compare_three!("f32_add", r1, r2, r3);
}

#[test]
fn test_i32_conversions() {
    // i32.wrap_i64
    let wat = "\
(module
  (func (param i64) (result i32)
    local.get 0 i32.wrap_i64)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I64(0x1_0000_002A)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I64(0x1_0000_002A)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I64(0x1_0000_002A)]);
    compare_three!("i32_wrap_i64", r1, r2, r3);
}

#[test]
fn test_i64_extend() {
    let wat = "\
(module
  (func (param i32) (result i64)
    local.get 0 i64.extend_i32_s)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(-1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(-1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(-1)]);
    compare_three!("i64_extend_s", r1, r2, r3);
}

#[test]
fn test_unreachable_trap() {
    let wat = "\
(module
  (func unreachable)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    // All should fail with trap
    assert!(r1.is_err());
    assert!(r2.is_err());
    assert!(r3.is_err());
}

#[test]
fn test_data_segment_init() {
    let wat = "\
(module
  (memory 1)
  (data 0 (offset i32.const 0) \"ABCD\")
  (func (result i32)
    i32.const 0 i32.load)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("data_init", r1, r2, r3);
}

#[test]
fn test_nop() {
    let wat = "\
(module
  (func (result i32) nop nop i32.const 7)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("nop", r1, r2, r3);
}

#[test]
fn test_i32_bitwise() {
    let wat = "\
(module
  (func (param i32 i32) (result i32)
    local.get 0 local.get 1 i32.and)
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0xFF00), w1::values::Value::I32(0x0FF0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0xFF00), w2::values::Value::I32(0x0FF0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0xFF00), w3::values::Value::I32(0x0FF0)]);
    compare_three!("i32_and", r1, r2, r3);
}
