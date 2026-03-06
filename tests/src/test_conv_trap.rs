/// Tests for conversion instruction traps and edge cases via WAT programs.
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
fn test_i32_trunc_f32_s_valid() {
    let wat = "(module
  (func (export \"pos\") (result i32) f32.const 3.9 i32.trunc_f32_s)
  (func (export \"neg\") (result i32) f32.const -3.9 i32.trunc_f32_s)
  (func (export \"zero\") (result i32) f32.const 0.0 i32.trunc_f32_s)
)";
    for export in &["pos", "neg", "zero"] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(format!("i32_trunc_f32_s {}", export), r1, r2, r3);
    }
}

#[test]
fn test_i32_trunc_f32_s_trap_nan() {
    let wat = "(module
  (func (export \"go\") (result i32) f32.const nan i32.trunc_f32_s)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on NaN");
    assert!(r2.is_err(), "w2 should trap on NaN");
    assert!(r3.is_err(), "w3 should trap on NaN");
    compare_three!("i32_trunc_f32_s nan trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_i32_trunc_f32_s_trap_overflow() {
    let wat_pos = "(module
  (func (export \"go\") (result i32) f32.const 3e10 i32.trunc_f32_s)
)";
    let wat_neg = "(module
  (func (export \"go\") (result i32) f32.const -3e10 i32.trunc_f32_s)
)";
    let r1p = run_wat!(w1, wat_pos, "go", vec![]);
    let r2p = run_wat!(w2, wat_pos, "go", vec![]);
    let r3p = run_wat!(w3, wat_pos, "go", vec![]);
    assert!(r1p.is_err(), "w1 should trap on overflow");
    compare_three!("i32_trunc_f32_s +overflow", r1p.is_err(), r2p.is_err(), r3p.is_err());

    let r1n = run_wat!(w1, wat_neg, "go", vec![]);
    let r2n = run_wat!(w2, wat_neg, "go", vec![]);
    let r3n = run_wat!(w3, wat_neg, "go", vec![]);
    assert!(r1n.is_err(), "w1 should trap on negative overflow");
    compare_three!("i32_trunc_f32_s -overflow", r1n.is_err(), r2n.is_err(), r3n.is_err());
}

#[test]
fn test_i32_trunc_f32_u_edge() {
    let wat = "(module
  (func (export \"pos\") (result i32) f32.const 3.9 i32.trunc_f32_u)
  (func (export \"zero\") (result i32) f32.const 0.0 i32.trunc_f32_u)
)";
    for export in &["pos", "zero"] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(format!("i32_trunc_f32_u {}", export), r1, r2, r3);
    }
    // Negative input traps for unsigned
    let wat_neg = "(module
  (func (export \"go\") (result i32) f32.const -1.0 i32.trunc_f32_u)
)";
    let r1 = run_wat!(w1, wat_neg, "go", vec![]);
    let r2 = run_wat!(w2, wat_neg, "go", vec![]);
    let r3 = run_wat!(w3, wat_neg, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on negative for unsigned");
    compare_three!("i32_trunc_f32_u neg trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_i32_trunc_f64_s() {
    let wat = "(module
  (func (export \"max\") (result i32) f64.const 2147483647.0 i32.trunc_f64_s)
  (func (export \"min\") (result i32) f64.const -2147483648.0 i32.trunc_f64_s)
)";
    for export in &["max", "min"] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(format!("i32_trunc_f64_s {}", export), r1, r2, r3);
    }
    // Just above i32::MAX in f64 — should trap
    let wat_trap = "(module
  (func (export \"go\") (result i32) f64.const 2147483648.0 i32.trunc_f64_s)
)";
    let r1 = run_wat!(w1, wat_trap, "go", vec![]);
    let r2 = run_wat!(w2, wat_trap, "go", vec![]);
    let r3 = run_wat!(w3, wat_trap, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on i32::MAX+1");
    compare_three!("i32_trunc_f64_s overflow trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_i64_trunc_f64_s_valid() {
    let wat = "(module
  (func (export \"pos\") (result i64) f64.const 1e18 i64.trunc_f64_s)
  (func (export \"neg\") (result i64) f64.const -1e18 i64.trunc_f64_s)
)";
    for export in &["pos", "neg"] {
        let r1 = run_wat!(w1, wat, export, vec![]);
        let r2 = run_wat!(w2, wat, export, vec![]);
        let r3 = run_wat!(w3, wat, export, vec![]);
        compare_three!(format!("i64_trunc_f64_s {}", export), r1, r2, r3);
    }
}

#[test]
fn test_i64_trunc_f64_s_trap() {
    let wat_nan = "(module
  (func (export \"go\") (result i64) f64.const nan i64.trunc_f64_s)
)";
    let r1 = run_wat!(w1, wat_nan, "go", vec![]);
    let r2 = run_wat!(w2, wat_nan, "go", vec![]);
    let r3 = run_wat!(w3, wat_nan, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on NaN");
    compare_three!("i64_trunc_f64_s nan trap", r1.is_err(), r2.is_err(), r3.is_err());

    let wat_inf = "(module
  (func (export \"go\") (result i64) f64.const inf i64.trunc_f64_s)
)";
    let r1 = run_wat!(w1, wat_inf, "go", vec![]);
    let r2 = run_wat!(w2, wat_inf, "go", vec![]);
    let r3 = run_wat!(w3, wat_inf, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on inf");
    compare_three!("i64_trunc_f64_s inf trap", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn test_i64_trunc_f32_u_edge() {
    let wat = "(module
  (func (export \"go\") (result i64) f32.const 65536.0 i64.trunc_f32_u)
)";
    let r1 = run_wat!(w1, wat, "go", vec![]);
    let r2 = run_wat!(w2, wat, "go", vec![]);
    let r3 = run_wat!(w3, wat, "go", vec![]);
    compare_three!("i64_trunc_f32_u valid", r1, r2, r3);

    let wat_neg = "(module
  (func (export \"go\") (result i64) f32.const -1.0 i64.trunc_f32_u)
)";
    let r1 = run_wat!(w1, wat_neg, "go", vec![]);
    let r2 = run_wat!(w2, wat_neg, "go", vec![]);
    let r3 = run_wat!(w3, wat_neg, "go", vec![]);
    assert!(r1.is_err(), "w1 should trap on negative for unsigned");
    compare_three!("i64_trunc_f32_u neg trap", r1.is_err(), r2.is_err(), r3.is_err());
}
