/// Edge-case tests for memory.grow and memory.size instructions.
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
fn test_memory_size_initial() {
    let wat = "(module (memory 1) (func (export \"sz\") (result i32) memory.size))";
    let r1 = run_wat!(w1, wat, "sz", vec![]);
    let r2 = run_wat!(w2, wat, "sz", vec![]);
    let r3 = run_wat!(w3, wat, "sz", vec![]);
    compare_three!("memory_size_initial", r1, r2, r3);
}

#[test]
fn test_memory_grow_success() {
    let wat = "(module (memory 1) (func (export \"grow1\") (result i32) i32.const 1 memory.grow))";
    let r1 = run_wat!(w1, wat, "grow1", vec![]);
    let r2 = run_wat!(w2, wat, "grow1", vec![]);
    let r3 = run_wat!(w3, wat, "grow1", vec![]);
    compare_three!("memory_grow_success", r1, r2, r3);
}

#[test]
fn test_memory_grow_beyond_max() {
    let wat = "\
(module
  (memory 1 2)
  (func (export \"go\") (result i32)
    i32.const 1 memory.grow drop
    i32.const 1 memory.grow)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_beyond_max", r1, r2, r3);
}

#[test]
fn test_memory_grow_zero() {
    let wat = "(module (memory 3) (func (export \"go\") (result i32) i32.const 0 memory.grow))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_zero", r1, r2, r3);
}

#[test]
fn test_memory_grow_access_new_pages() {
    let wat = "\
(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 1 memory.grow drop
    i32.const 65536 i32.const 42 i32.store
    i32.const 65536 i32.load)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_access_new_pages", r1, r2, r3);
}

#[test]
fn test_memory_size_after_grow() {
    let wat = "\
(module
  (memory 2)
  (func (export \"go\") (result i32)
    i32.const 3 memory.grow drop
    memory.size)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_size_after_grow", r1, r2, r3);
}

#[test]
fn test_memory_grow_huge_fails() {
    let wat = "(module (memory 1 2) (func (export \"go\") (result i32) i32.const 100 memory.grow))";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_huge_fails", r1, r2, r3);
}

#[test]
fn test_memory_grow_no_max() {
    let wat = "\
(module
  (memory 1)
  (func (export \"go\") (result i32)
    i32.const 5 memory.grow drop
    memory.size)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("memory_grow_no_max", r1, r2, r3);
}
