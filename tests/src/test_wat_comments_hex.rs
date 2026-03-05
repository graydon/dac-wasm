/// WAT round-trip tests for comments and hex integer literals.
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

macro_rules! t {
    ($label:expr, $wat:expr, $export:expr) => {
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
    };
}

#[test]
fn test_line_comment() {
    let wat = "\
(module
  ;; this function returns 7
  (func (result i32)
    ;; push constant
    i32.const 7
    ;; done
  )
  (export \"f\" (func 0))
)";
    t!("line_comment", wat, "f");
}

#[test]
fn test_block_comment() {
    let wat = "\
(module
  (; this is a block comment ;)
  (func (result i32)
    i32.const 99
  )
  (export \"f\" (func 0))
)";
    t!("block_comment", wat, "f");
}

#[test]
fn test_nested_block_comment() {
    let wat = "\
(module
  (; outer (; inner ;) still outer ;)
  (func (result i32)
    i32.const 33
  )
  (export \"f\" (func 0))
)";
    t!("nested_block_comment", wat, "f");
}

#[test]
fn test_hex_i32_const() {
    let wat = "\
(module
  (func (result i32)
    i32.const 0xFF
  )
  (export \"f\" (func 0))
)";
    t!("hex_i32_const", wat, "f");
}

#[test]
fn test_hex_i64_const() {
    let wat = "\
(module
  (func (result i64)
    i64.const 0x100
  )
  (export \"f\" (func 0))
)";
    t!("hex_i64_const", wat, "f");
}

#[test]
fn test_hex_negative() {
    let wat = "\
(module
  (func (result i32)
    i32.const -0x80000000
  )
  (export \"f\" (func 0))
)";
    t!("hex_negative", wat, "f");
}

#[test]
fn test_hex_arithmetic() {
    let wat = "\
(module
  (func (result i32)
    i32.const 0x10
    i32.const 0x20
    i32.add
  )
  (export \"f\" (func 0))
)";
    t!("hex_arithmetic", wat, "f");
}

#[test]
fn test_comments_between_instructions() {
    let wat = "\
(module
  (func (result i32)
    i32.const 1
    ;; line comment between instructions
    i32.const 2
    (; block comment between instructions ;)
    i32.add
    ;; another comment
    i32.const 3
    (; yet (; nested ;) another ;)
    i32.add
  )
  (export \"f\" (func 0))
)";
    t!("comments_between_instructions", wat, "f");
}
