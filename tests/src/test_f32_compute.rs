/// Tests for f32-heavy computations via WAT — numeric algorithms.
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

macro_rules! check_f32 {
    ($label:expr, $wat:expr, $export:expr, $args:expr, $expected:expr) => {{
        let a: Vec<f32> = $args;
        let r1 = run_wat!(w1, $wat, $export, a.iter().map(|v| w1::values::Value::F32(*v)).collect());
        let r2 = run_wat!(w2, $wat, $export, a.iter().map(|v| w2::values::Value::F32(*v)).collect());
        let r3 = run_wat!(w3, $wat, $export, a.iter().map(|v| w3::values::Value::F32(*v)).collect());
        compare_three!($label, r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F32($expected)], "{}", $label);
    }};
}

macro_rules! check_f32_noargs {
    ($label:expr, $wat:expr, $export:expr, $expected:expr) => {{
        let r1 = run_wat!(w1, $wat, $export, vec![]);
        let r2 = run_wat!(w2, $wat, $export, vec![]);
        let r3 = run_wat!(w3, $wat, $export, vec![]);
        compare_three!($label, r1, r2, r3);
        assert_eq!(r1.unwrap(), vec![w1::values::Value::F32($expected)], "{}", $label);
    }};
}

const DISTANCE_WAT: &str = "(module
  (func (export \"dist\") (param f32 f32 f32 f32) (result f32)
    local.get 2 local.get 0 f32.sub local.get 2 local.get 0 f32.sub f32.mul
    local.get 3 local.get 1 f32.sub local.get 3 local.get 1 f32.sub f32.mul
    f32.add f32.sqrt))";

#[test]
fn test_f32_distance() {
    check_f32!("dist(0,0,3,4)", DISTANCE_WAT, "dist", vec![0.0, 0.0, 3.0, 4.0], 5.0);
}

const LERP_WAT: &str = "(module
  (func (export \"lerp\") (param f32 f32 f32) (result f32)
    local.get 0 local.get 2 local.get 1 local.get 0 f32.sub f32.mul f32.add))";

#[test]
fn test_f32_lerp() {
    check_f32!("lerp(0,10,0.5)", LERP_WAT, "lerp", vec![0.0, 10.0, 0.5], 5.0);
    check_f32!("lerp(0,10,0)",   LERP_WAT, "lerp", vec![0.0, 10.0, 0.0], 0.0);
    check_f32!("lerp(0,10,1)",   LERP_WAT, "lerp", vec![0.0, 10.0, 1.0], 10.0);
}

const CLAMP_WAT: &str = "(module
  (func (export \"clamp\") (param f32 f32 f32) (result f32)
    local.get 1 local.get 0 local.get 2 f32.min f32.max))";

#[test]
fn test_f32_clamp() {
    check_f32!("clamp(5,0,10)",  CLAMP_WAT, "clamp", vec![5.0, 0.0, 10.0], 5.0);
    check_f32!("clamp(-5,0,10)", CLAMP_WAT, "clamp", vec![-5.0, 0.0, 10.0], 0.0);
    check_f32!("clamp(15,0,10)", CLAMP_WAT, "clamp", vec![15.0, 0.0, 10.0], 10.0);
}

const AVERAGE_WAT: &str = "(module
  (memory 1)
  (data 0 (offset (i32.const 0)) \"\\00\\00\\80\\3f\\00\\00\\00\\40\\00\\00\\40\\40\\00\\00\\80\\40\")
  (func (export \"avg\") (result f32) (local f32 i32)
    f32.const 0 local.set 0
    i32.const 0 local.set 1
    block $done
      loop $next
        local.get 1 i32.const 4 i32.ge_u br_if $done
        local.get 0
        local.get 1 i32.const 4 i32.mul f32.load
        f32.add local.set 0
        local.get 1 i32.const 1 i32.add local.set 1
        br $next
      end
    end
    local.get 0 f32.const 4.0 f32.div))";

#[test]
fn test_f32_average() {
    check_f32_noargs!("avg([1,2,3,4])", AVERAGE_WAT, "avg", 2.5);
}

const RSQRT_WAT: &str = "(module
  (func (export \"rsqrt\") (param f32) (result f32)
    f32.const 1.0 local.get 0 f32.sqrt f32.div))";

#[test]
fn test_f32_reciprocal_sqrt() {
    check_f32!("rsqrt(4)", RSQRT_WAT, "rsqrt", vec![4.0_f32], 0.5);
    check_f32!("rsqrt(1)", RSQRT_WAT, "rsqrt", vec![1.0_f32], 1.0);
}

const POLY_WAT: &str = "(module
  (func (export \"poly\") (param f32 f32 f32 f32) (result f32)
    local.get 0 local.get 3 f32.mul local.get 3 f32.mul
    local.get 1 local.get 3 f32.mul f32.add
    local.get 2 f32.add))";

#[test]
fn test_f32_polynomial() {
    check_f32!("poly(1,-3,2,0)", POLY_WAT, "poly", vec![1.0, -3.0, 2.0, 0.0], 2.0);
    check_f32!("poly(1,-3,2,1)", POLY_WAT, "poly", vec![1.0, -3.0, 2.0, 1.0], 0.0);
    check_f32!("poly(1,-3,2,2)", POLY_WAT, "poly", vec![1.0, -3.0, 2.0, 2.0], 0.0);
    check_f32!("poly(1,-3,2,4)", POLY_WAT, "poly", vec![1.0, -3.0, 2.0, 4.0], 6.0);
}

const SIGN_WAT: &str = "(module
  (func (export \"sign\") (param f32) (result f32)
    local.get 0 f32.const 0 f32.gt
    if (result f32) f32.const 1
    else
      local.get 0 f32.const 0 f32.lt
      if (result f32) f32.const -1
      else f32.const 0
      end
    end))";

#[test]
fn test_f32_sign_function() {
    check_f32!("sign(5)",  SIGN_WAT, "sign", vec![5.0_f32],  1.0);
    check_f32!("sign(-3)", SIGN_WAT, "sign", vec![-3.0_f32], -1.0);
    check_f32!("sign(0)",  SIGN_WAT, "sign", vec![0.0_f32],  0.0);
}

const MAX3_WAT: &str = "(module
  (func (export \"max3\") (param f32 f32 f32) (result f32)
    local.get 0 local.get 1 f32.max local.get 2 f32.max))";

#[test]
fn test_f32_max_of_three() {
    check_f32!("max3(1,3,2)", MAX3_WAT, "max3", vec![1.0, 3.0, 2.0], 3.0);
    check_f32!("max3(5,1,3)", MAX3_WAT, "max3", vec![5.0, 1.0, 3.0], 5.0);
}
