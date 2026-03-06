use crate::compare_three;

macro_rules! make_host_func_entry {
    (w1, $name:expr, $ft:expr, $f:expr) => {
        ($name.to_string(), $ft, Box::new($f) as w1::exec_call::HostFunc)
    };
    (w2, $name:expr, $ft:expr, $f:expr) => {
        ($name.to_string(), $ft, Box::new($f) as Box<w2::exec::HostFunc>)
    };
    (w3, $name:expr, $ft:expr, $f:expr) => {
        ($name.to_string(), $ft, Box::new($f) as Box<w3::exec_call::HostFunc>)
    };
}

macro_rules! run_with_host {
    ($cr:ident, $host_name:expr, $host_builder:expr, $wat:expr, $export:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let mut vm = $cr::exec::Vm::new($cr::store::Store::new(), vec![]);
        vm.add_host_module($host_name, $host_builder).unwrap();
        let mi_idx = vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[mi_idx as usize];
        let (_, idx) = mi.find_export($export).expect("export not found");
        vm.invoke(mi.func_addr(idx).expect("func addr"), $args)
    }};
}

macro_rules! run_with_two_hosts {
    ($cr:ident, $h1:expr, $h1b:expr, $h2:expr, $h2b:expr, $wat:expr, $exp:expr, $args:expr) => {{
        let module = $cr::wat_parse_module::parse_wat($wat).unwrap();
        let mut vm = $cr::exec::Vm::new($cr::store::Store::new(), vec![]);
        vm.add_host_module($h1, $h1b).unwrap();
        vm.add_host_module($h2, $h2b).unwrap();
        let mi_idx = vm.add_module("test", &module).unwrap();
        let mi = &vm.modules[mi_idx as usize];
        let (_, idx) = mi.find_export($exp).expect("export not found");
        vm.invoke(mi.func_addr(idx).expect("func addr"), $args)
    }};
}

#[test]
fn test_host_const42() {
    let wat = "(module
  (func (import \"env\" \"const42\") (result i32))
  (func (export \"call_it\") (result i32) call 0))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };
        run_with_host!($cr, "env",
            vec![make_host_func_entry!($cr, "const42", ft, |_args: &[Value]| {
                Ok(vec![Value::I32(42)])
            })],
            wat, "call_it", vec![])
    }}; }

    compare_three!("host_const42", go!(w1), go!(w2), go!(w3));
    assert_eq!(format!("{:?}", go!(w1).unwrap()), format!("{:?}", vec![w1::values::Value::I32(42)]));
}

#[test]
fn test_host_add() {
    let wat = "(module
  (func (import \"env\" \"add\") (param i32 i32) (result i32))
  (func (export \"double\") (param i32) (result i32)
    local.get 0
    local.get 0
    call 0))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let ft = FuncType { params: vec![ValueType::I32, ValueType::I32], results: vec![ValueType::I32] };
        run_with_host!($cr, "env",
            vec![make_host_func_entry!($cr, "add", ft, |args: &[Value]| {
                if let (Value::I32(a), Value::I32(b)) = (&args[0], &args[1]) {
                    Ok(vec![Value::I32(a + b)])
                } else {
                    Err($cr::trap::Trap::Other("bad args".into()))
                }
            })],
            wat, "double", vec![Value::I32(21)])
    }}; }

    compare_three!("host_add", go!(w1), go!(w2), go!(w3));
    assert_eq!(format!("{:?}", go!(w1).unwrap()), format!("{:?}", vec![w1::values::Value::I32(42)]));
}

#[test]
fn test_host_trap() {
    let wat = "(module
  (func (import \"env\" \"boom\"))
  (func (export \"go\") call 0))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::FuncType;  use $cr::values::Value;
        let ft = FuncType { params: vec![], results: vec![] };
        run_with_host!($cr, "env",
            vec![make_host_func_entry!($cr, "boom", ft, |_args: &[Value]| {
                Err($cr::trap::Trap::Unreachable)
            })],
            wat, "go", vec![])
    }}; }

    let r1 = go!(w1);  let r2 = go!(w2);  let r3 = go!(w3);
    assert!(r1.is_err(), "w1 should trap");
    assert!(r2.is_err(), "w2 should trap");
    assert!(r3.is_err(), "w3 should trap");
    compare_three!("host_trap",
        format!("{}", r1.unwrap_err()),
        format!("{}", r2.unwrap_err()),
        format!("{}", r3.unwrap_err()));
}

#[test]
fn test_host_multi_funcs() {
    let wat = "(module
  (func (import \"env_a\" \"get_a\") (result i32))
  (func (import \"env_b\" \"get_b\") (result i32))
  (func (export \"sum\") (result i32)
    call 0
    call 1
    i32.add))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };
        run_with_two_hosts!($cr,
            "env_a",
            vec![make_host_func_entry!($cr, "get_a", ft.clone(), |_args: &[Value]| {
                Ok(vec![Value::I32(10)])
            })],
            "env_b",
            vec![make_host_func_entry!($cr, "get_b", ft, |_args: &[Value]| {
                Ok(vec![Value::I32(20)])
            })],
            wat, "sum", vec![])
    }}; }

    compare_three!("host_multi_funcs", go!(w1), go!(w2), go!(w3));
    assert_eq!(format!("{:?}", go!(w1).unwrap()), format!("{:?}", vec![w1::values::Value::I32(30)]));
}

#[test]
fn test_host_with_memory() {
    let wat = "(module
  (func (import \"env\" \"read_addr\") (result i32))
  (memory 1)
  (func (export \"run\") (result i32)
    i32.const 0
    i32.const 99
    i32.store
    call 0
    i32.load))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let ft = FuncType { params: vec![], results: vec![ValueType::I32] };
        run_with_host!($cr, "env",
            vec![make_host_func_entry!($cr, "read_addr", ft, |_args: &[Value]| {
                Ok(vec![Value::I32(0)])
            })],
            wat, "run", vec![])
    }}; }

    compare_three!("host_with_memory", go!(w1), go!(w2), go!(w3));
    assert_eq!(format!("{:?}", go!(w1).unwrap()), format!("{:?}", vec![w1::values::Value::I32(99)]));
}

#[test]
fn test_host_chain() {
    let wat = "(module
  (func (import \"env\" \"inc\") (param i32) (result i32))
  (func (export \"add_three\") (param i32) (result i32)
    local.get 0
    call 0
    call 0
    call 0))";

    macro_rules! go { ($cr:ident) => {{
        use $cr::types::{FuncType, ValueType};
        use $cr::values::Value;
        let ft = FuncType { params: vec![ValueType::I32], results: vec![ValueType::I32] };
        run_with_host!($cr, "env",
            vec![make_host_func_entry!($cr, "inc", ft, |args: &[Value]| {
                if let Value::I32(v) = &args[0] {
                    Ok(vec![Value::I32(v + 1)])
                } else {
                    Err($cr::trap::Trap::Other("bad arg".into()))
                }
            })],
            wat, "add_three", vec![Value::I32(10)])
    }}; }

    compare_three!("host_chain", go!(w1), go!(w2), go!(w3));
    assert_eq!(format!("{:?}", go!(w1).unwrap()), format!("{:?}", vec![w1::values::Value::I32(13)]));
}
