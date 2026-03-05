/// WAT cross-module linking tests.
use crate::compare_three;

macro_rules! run_linked {
    ($cr:ident, $wa:expr, $na:expr, $wb:expr, $nb:expr, $exp:expr, $args:expr) => {{
        let ma = $cr::wat_parse_module::parse_wat($wa).unwrap();
        let mb = $cr::wat_parse_module::parse_wat($wb).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module($na, &ma).unwrap();
        let bi = vm.add_module($nb, &mb).unwrap();
        let mi = &vm.modules[bi as usize];
        let (_, idx) = mi.find_export($exp).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr");
        vm.invoke(addr, $args)
    }};
}

macro_rules! invoke {
    ($cr:ident, $vm:expr, $midx:expr, $exp:expr, $args:expr) => {{
        let mi = &$vm.modules[$midx as usize];
        let (_, idx) = mi.find_export($exp).expect("export not found");
        let addr = mi.func_addr(idx).expect("func addr");
        $vm.invoke(addr, $args)
    }};
}

#[test]
fn test_linked_func_call() {
    let wat_a = "(module
  (func (export \"add_one\") (param i32) (result i32) local.get 0 i32.const 1 i32.add))";
    let wat_b = "(module
  (func (import \"A\" \"add_one\") (param i32) (result i32))
  (func (export \"call_add\") (result i32) i32.const 10 call 0))";
    macro_rules! go { ($cr:ident) => {
        run_linked!($cr, wat_a, "A", wat_b, "B", "call_add", vec![])
    }; }
    compare_three!("linked_func_call", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_linked_shared_memory() {
    let wat_a = "(module
  (memory (export \"m\") 1)
  (func (export \"store_val\") i32.const 0 i32.const 42 i32.store))";
    let wat_b = "(module
  (memory (import \"A\" \"m\") 1)
  (func (export \"load_val\") (result i32) i32.const 0 i32.load))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let ai = vm.add_module("A", &ma).unwrap();
        let bi = vm.add_module("B", &mb).unwrap();
        let r1 = invoke!($cr, vm, bi, "load_val", vec![]).unwrap();
        invoke!($cr, vm, ai, "store_val", vec![]).unwrap();
        let r2 = invoke!($cr, vm, bi, "load_val", vec![]).unwrap();
        format!("{:?} {:?}", r1, r2)
    }}; }
    compare_three!("linked_shared_memory", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_linked_global_import() {
    let wat_a = "(module
  (global (export \"g\") (mut i32) (i32.const 100))
  (func (export \"inc\") global.get 0 i32.const 1 i32.add global.set 0))";
    let wat_b = "(module
  (global (import \"A\" \"g\") (mut i32))
  (func (export \"read_g\") (result i32) global.get 0))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        let ai = vm.add_module("A", &ma).unwrap();
        let bi = vm.add_module("B", &mb).unwrap();
        invoke!($cr, vm, ai, "inc", vec![]).unwrap();
        let r = invoke!($cr, vm, bi, "read_g", vec![]).unwrap();
        format!("{:?}", r)
    }}; }
    compare_three!("linked_global_import", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_linked_chain_three_modules() {
    let wat_a = "(module
  (func (export \"base\") (result i32) i32.const 10))";
    let wat_b = "(module
  (func (import \"A\" \"base\") (result i32))
  (func (export \"doubled\") (result i32) call 0 call 0 i32.add))";
    let wat_c = "(module
  (func (import \"B\" \"doubled\") (result i32))
  (func (export \"tripled\") (result i32) call 0 call 0 i32.add call 0 i32.sub))";
    macro_rules! go { ($cr:ident) => {{
        let ma = $cr::wat_parse_module::parse_wat(wat_a).unwrap();
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let mc = $cr::wat_parse_module::parse_wat(wat_c).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        vm.add_module("A", &ma).unwrap();
        vm.add_module("B", &mb).unwrap();
        let ci = vm.add_module("C", &mc).unwrap();
        invoke!($cr, vm, ci, "tripled", vec![])
    }}; }
    compare_three!("linked_chain_three", go!(w1), go!(w2), go!(w3));
}

#[test]
fn test_linked_missing_import_error() {
    let wat_b = "(module
  (func (import \"A\" \"f\") (param i32) (result i32)))";
    macro_rules! go { ($cr:ident) => {{
        let mb = $cr::wat_parse_module::parse_wat(wat_b).unwrap();
        let store = $cr::store::Store::new();
        let mut vm = $cr::exec::Vm::new(store, vec![]);
        format!("{}", vm.add_module("B", &mb).is_err())
    }}; }
    compare_three!("linked_missing_import", go!(w1), go!(w2), go!(w3));
}
