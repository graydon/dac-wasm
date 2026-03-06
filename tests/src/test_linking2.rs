/// Advanced WAT cross-module linking tests.
use crate::compare_three;

macro_rules! run_linked {
    ($cr:ident, $mods:expr, $mod_idx:expr, $export:expr, $args:expr) => {{
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        for (name, wat) in $mods.iter() {
            let m = $cr::wat_parse_module::parse_wat(wat).unwrap();
            vm.add_module(name, &m).unwrap();
        }
        let mi = &vm.modules[$mod_idx];
        let (_, idx) = mi.find_export($export).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr not found");
        vm.invoke(addr, $args)
    }};
}

macro_rules! invoke_mod {
    ($cr:ident, $vm:expr, $midx:expr, $exp:expr, $args:expr) => {{
        let mi = &$vm.modules[$midx as usize];
        let (_, idx) = mi.find_export($exp).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr");
        $vm.invoke(addr, $args)
    }};
}

#[test]
fn test_link_func_chain() {
    let wat_a = "(module
  (func (export \"double\") (param i32) (result i32) local.get 0 i32.const 2 i32.mul))";
    let wat_b = "(module
  (func (import \"A\" \"double\") (param i32) (result i32))
  (func (export \"quadruple\") (param i32) (result i32) local.get 0 call 0 call 0))";
    macro_rules! go { ($cr:ident) => {
        run_linked!($cr, vec![("A", wat_a), ("B", wat_b)], 1, "quadruple",
            vec![$cr::values::Value::I32(5)])
    }; }
    compare_three!("link_func_chain", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_link_shared_memory() {
    let wat_a = "(module
  (memory (export \"mem\") 1)
  (func (export \"write\") (param i32 i32) local.get 0 local.get 1 i32.store))";
    let wat_b = "(module
  (memory (import \"A\" \"mem\") 1)
  (func (export \"read\") (param i32) (result i32) local.get 0 i32.load))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let ai = vm.add_module("A", &ma).unwrap();
        let bi = vm.add_module("B", &mb).unwrap();
        invoke_mod!($cr, vm, ai, "write",
            vec![$cr::values::Value::I32(0), $cr::values::Value::I32(42)]).unwrap();
        invoke_mod!($cr, vm, bi, "read",
            vec![$cr::values::Value::I32(0)])
    }}; }
    compare_three!("link_shared_memory", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_link_global_import() {
    let wat_a = "(module
  (global (export \"g\") (mut i32) (i32.const 10))
  (func (export \"get\") (result i32) global.get 0))";
    let wat_b = "(module
  (global (import \"A\" \"g\") (mut i32))
  (func (export \"inc\") global.get 0 i32.const 1 i32.add global.set 0))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let ai = vm.add_module("A", &ma).unwrap();
        let bi = vm.add_module("B", &mb).unwrap();
        let before = invoke_mod!($cr, vm, ai, "get", vec![]).unwrap();
        invoke_mod!($cr, vm, bi, "inc", vec![]).unwrap();
        let after = invoke_mod!($cr, vm, ai, "get", vec![]).unwrap();
        format!("{:?} {:?}", before, after)
    }}; }
    compare_three!("link_global_import", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_link_table_import() {
    let wat_a = "(module
  (type (func (result i32)))
  (func (result i32) i32.const 99)
  (table 1 funcref)
  (elem 0 (offset i32.const 0) 0)
  (export \"tbl\" (table 0)))";
    let wat_b = "(module
  (table (import \"A\" \"tbl\") 1 funcref)
  (type (func (result i32)))
  (func (export \"call_it\") (result i32) i32.const 0 call_indirect (type 0)))";
    macro_rules! go { ($cr:ident) => {
        run_linked!($cr, vec![("A", wat_a), ("B", wat_b)], 1, "call_it", vec![])
    }; }
    compare_three!("link_table_import", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_link_three_modules() {
    let wat_a = "(module
  (func (export \"add\") (param i32 i32) (result i32) local.get 0 local.get 1 i32.add))";
    let wat_b = "(module
  (func (import \"A\" \"add\") (param i32 i32) (result i32))
  (func (export \"add3\") (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 call 0 local.get 2 call 0))";
    let wat_c = "(module
  (func (import \"B\" \"add3\") (param i32 i32 i32) (result i32))
  (func (export \"compute\") (param i32 i32 i32) (result i32)
    local.get 0 local.get 1 local.get 2 call 0))";
    macro_rules! go { ($cr:ident) => {
        run_linked!($cr, vec![("A", wat_a), ("B", wat_b), ("C", wat_c)], 2, "compute",
            vec![$cr::values::Value::I32(10), $cr::values::Value::I32(20),
                 $cr::values::Value::I32(30)])
    }; }
    compare_three!("link_three_modules", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_link_missing_import_error() {
    let wat_a = "(module
  (func (export \"exists\") (result i32) i32.const 1))";
    let wat_b = "(module
  (func (import \"A\" \"missing\") (param i32) (result i32)))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("A", &ma).unwrap();
        format!("{}", vm.add_module("B", &mb).is_err())
    }}; }
    compare_three!("link_missing_import_error", go!(w1), go!(w2), go!(w3));
}
