/// Tests for br_table, memory.grow, memory.size, unreachable, and drop instructions.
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

macro_rules! check {
    ($wat:expr, $export:expr, $arg:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, $arg.iter().map(|&v| w1::values::Value::I32(v)).collect::<Vec<_>>());
        let r2 = run_wat!(w2, $wat, $export, $arg.iter().map(|&v| w2::values::Value::I32(v)).collect::<Vec<_>>());
        let r3 = run_wat!(w3, $wat, $export, $arg.iter().map(|&v| w3::values::Value::I32(v)).collect::<Vec<_>>());
        compare_three!(concat!($export, " ", stringify!($arg)), r1, r2, r3);
    }};
}

// 1. Simple br_table with 3 cases + default
#[test]
fn test_br_table_basic() {
    let wat = "(module
  (func (export \"sw\") (param i32) (result i32)
    (local i32)
    block $d
      block $c2
        block $c1
          block $c0
            local.get 0
            br_table $c0 $c1 $c2 $d
          end
          i32.const 10 local.set 1 br $d
        end
        i32.const 20 local.set 1 br $d
      end
      i32.const 30 local.set 1 br $d
    end
    local.get 1))";
    check!(wat, "sw", [0i32]);
    check!(wat, "sw", [1i32]);
    check!(wat, "sw", [2i32]);
    check!(wat, "sw", [3i32]);
}

// 2. br_table with only a default target
#[test]
fn test_br_table_default() {
    let wat = "(module
  (func (export \"def\") (param i32) (result i32)
    block (result i32)
      i32.const 77
      local.get 0
      br_table 0
    end))";
    check!(wat, "def", [0i32]);
    check!(wat, "def", [5i32]);
    check!(wat, "def", [100i32]);
}

// 3. br_table inside nested blocks jumping to different outer blocks
#[test]
fn test_br_table_nested() {
    let wat = "(module
  (func (export \"nest\") (param i32) (result i32)
    block $outer (result i32)
      block $inner (result i32)
        i32.const 0
        local.get 0
        br_table $inner $outer
      end
      drop i32.const 111
    end))";
    check!(wat, "nest", [0i32]);
    check!(wat, "nest", [1i32]);
    check!(wat, "nest", [99i32]);
}

// 4. Switch-like accumulation with 5 cases via br_table
#[test]
fn test_br_table_switch() {
    let wat = "(module
  (func (export \"acc\") (param i32) (result i32)
    (local i32)
    i32.const 0 local.set 1
    block $e4
      block $e3
        block $e2
          block $e1
            block $e0
              local.get 0
              br_table $e0 $e1 $e2 $e3 $e4
            end
            local.get 1 i32.const 1 i32.add local.set 1
          end
          local.get 1 i32.const 2 i32.add local.set 1
        end
        local.get 1 i32.const 4 i32.add local.set 1
      end
      local.get 1 i32.const 8 i32.add local.set 1
    end
    local.get 1))";
    check!(wat, "acc", [0i32]);
    check!(wat, "acc", [1i32]);
    check!(wat, "acc", [2i32]);
    check!(wat, "acc", [3i32]);
    check!(wat, "acc", [4i32]);
}

// 5. memory.grow returns old size and second page is usable
#[test]
fn test_memory_grow() {
    let wat = "(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 1 memory.grow
    drop
    i32.const 65536 i32.const 42 i32.store
    i32.const 65536 i32.load))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_store_load", r1, r2, r3);
}

// 6. memory.size before and after grow
#[test]
fn test_memory_size() {
    let wat = "(module
  (memory 1)
  (func (export \"sizes\") (result i32)
    memory.size
    i32.const 2 memory.grow drop
    memory.size
    i32.add))";
    let r1 = run_wat!(w1, wat, "sizes", vec![]);
    let r2 = run_wat!(w2, wat, "sizes", vec![]);
    let r3 = run_wat!(w3, wat, "sizes", vec![]);
    compare_three!("memory_size_before_after", r1, r2, r3);
}

// 7. unreachable traps
#[test]
fn test_unreachable_trap() {
    let wat = "(module (func (export \"trap\") unreachable))";
    let r1 = run_wat!(w1, wat, "trap", vec![]);
    let r2 = run_wat!(w2, wat, "trap", vec![]);
    let r3 = run_wat!(w3, wat, "trap", vec![]);
    assert!(r1.is_err(), "w1 should trap on unreachable");
    assert!(r2.is_err(), "w2 should trap on unreachable");
    assert!(r3.is_err(), "w3 should trap on unreachable");
    compare_three!("unreachable_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

// 8. drop discards top-of-stack
#[test]
fn test_drop_instruction() {
    let wat = "(module
  (func (export \"d\") (result i32)
    i32.const 42
    i32.const 99
    drop))";
    check!(wat, "d", []);
}
