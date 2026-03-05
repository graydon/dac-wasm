/// Differential tests for WAT label names (br $label, br_if $label, br_table $labels).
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

/// 1. Simple block label: br $done exits block immediately, returns 1.
#[test]
fn test_simple_block_label() {
    let wat = "\
(module
  (func (result i32)
    (block $done (br $done) (return (i32.const 99)))
    (i32.const 1))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("simple_block_label", r1, r2, r3);
}

/// 2. Nested block labels: br $outer skips inner block remainder.
#[test]
fn test_nested_block_labels() {
    let wat = "\
(module
  (func (result i32)
    (block $outer (result i32)
      (block $inner (result i32)
        (br $outer (i32.const 42))
        (i32.const 99))))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("nested_block_labels", r1, r2, r3);
}

/// 3. Loop label: br_if $again loops back while param != 0, returns 7.
#[test]
fn test_loop_label() {
    let wat = "\
(module
  (func (param i32) (result i32)
    (local $acc i32)
    (local.set $acc (i32.const 0))
    (block $exit
      (loop $again
        (br_if $exit (i32.eqz (local.get 0)))
        (local.set $acc (i32.add (local.get $acc) (i32.const 1)))
        (local.set 0 (i32.sub (local.get 0) (i32.const 1)))
        (br $again)))
    (local.get $acc))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(7)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(7)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(7)]);
    compare_three!("loop_label", r1, r2, r3);
}

/// 4. Loop with counter: named loop summing 1..n via br_if $loop.
#[test]
fn test_loop_counter() {
    let wat = "\
(module
  (func (param $n i32) (result i32)
    (local $sum i32)
    (block $break
      (loop $loop
        (br_if $break (i32.eqz (local.get $n)))
        (local.set $sum (i32.add (local.get $sum) (local.get $n)))
        (local.set $n (i32.sub (local.get $n) (i32.const 1)))
        (br $loop)))
    (local.get $sum))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("loop_counter", r1, r2, r3);
}

/// 5. Label shadowing: inner block redefines $name, br $name targets inner.
#[test]
fn test_label_shadowing() {
    let wat = "\
(module
  (func (result i32)
    (block $name (result i32)
      (block $name (result i32)
        (br $name (i32.const 10)))
      (i32.add (i32.const 20))))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("label_shadowing", r1, r2, r3);
}

/// 6. Folded block with label returning a value via br $b.
#[test]
fn test_folded_block_label() {
    let wat = "\
(module
  (func (result i32)
    (block $b (result i32)
      (br $b (i32.const 42))
      (i32.const 0)))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![]);
    let r2 = run_wat!(w2, wat, "f", vec![]);
    let r3 = run_wat!(w3, wat, "f", vec![]);
    compare_three!("folded_block_label", r1, r2, r3);
}

/// 7. br_table with named labels.
#[test]
fn test_br_table_named() {
    let wat = "\
(module
  (func (param i32) (result i32)
    (block $default
      (block $b
        (block $a
          (local.get 0)
          (br_table $a $b $default))
        (i32.const 10) (return))
      (i32.const 20) (return))
    (i32.const 30))
  (export \"f\" (func 0)))";
    // index 0 -> $a -> 10, index 1 -> $b -> 20, index 2+ -> $default -> 30
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0)]);
    compare_three!("br_table_named_0", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1)]);
    compare_three!("br_table_named_1", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(5)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(5)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(5)]);
    compare_three!("br_table_named_default", r1, r2, r3);
}

/// 8. If with label: br $check in then/else branches.
#[test]
fn test_if_with_label() {
    let wat = "\
(module
  (func (param i32) (result i32)
    (if $check (result i32) (local.get 0)
      (then (br $check (i32.const 100)))
      (else (br $check (i32.const 200)))))
  (export \"f\" (func 0)))";
    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(1)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(1)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(1)]);
    compare_three!("if_label_true", r1, r2, r3);

    let r1 = run_wat!(w1, wat, "f", vec![w1::values::Value::I32(0)]);
    let r2 = run_wat!(w2, wat, "f", vec![w2::values::Value::I32(0)]);
    let r3 = run_wat!(w3, wat, "f", vec![w3::values::Value::I32(0)]);
    compare_three!("if_label_false", r1, r2, r3);
}
