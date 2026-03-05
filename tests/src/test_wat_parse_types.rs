use crate::compare_three;

macro_rules! compare_parse {
    ($label:expr, $input:expr, $parse_fn:ident) => {{
        let t1 = w1::wat_lexer::tokenize($input).unwrap();
        let t2 = w2::wat_lexer::tokenize($input).unwrap();
        let t3 = w3::wat_lexer::tokenize($input).unwrap();
        let r1 = w1::wat_parse_types::$parse_fn(&t1);
        let r2 = w2::wat_parse_types::$parse_fn(&t2);
        let r3 = w3::wat_parse_types::$parse_fn(&t3);
        compare_three!($label, r1, r2, r3);
    }};
}

#[test]
fn test_parse_valtype() {
    for (label, input) in [
        ("i32", "i32"),
        ("i64", "i64"),
        ("f32", "f32"),
        ("f64", "f64"),
    ] {
        compare_parse!(label, input, parse_valtype);
    }
    // Invalid valtype — all three should error (messages may differ)
    {
        let t1 = w1::wat_lexer::tokenize("foo").unwrap();
        let t2 = w2::wat_lexer::tokenize("foo").unwrap();
        let t3 = w3::wat_lexer::tokenize("foo").unwrap();
        let r1 = w1::wat_parse_types::parse_valtype(&t1);
        let r2 = w2::wat_parse_types::parse_valtype(&t2);
        let r3 = w3::wat_parse_types::parse_valtype(&t3);
        assert!(r1.is_err() && r2.is_err() && r3.is_err(), "foo should error in all three");
    }
}

#[test]
fn test_parse_functype_empty() {
    let input = "(func)";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_types::parse_functype(&t1[2..]);
    let r2 = w2::wat_parse_types::parse_functype(&t2[2..]);
    let r3 = w3::wat_parse_types::parse_functype(&t3[2..]);
    compare_three!("functype_empty", r1, r2, r3);
}

#[test]
fn test_parse_functype_params() {
    let input = "(func (param i32) (param i64))";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_types::parse_functype(&t1[2..]);
    let r2 = w2::wat_parse_types::parse_functype(&t2[2..]);
    let r3 = w3::wat_parse_types::parse_functype(&t3[2..]);
    compare_three!("functype_params", r1, r2, r3);
}

#[test]
fn test_parse_functype_results() {
    let input = "(func (result f32))";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_types::parse_functype(&t1[2..]);
    let r2 = w2::wat_parse_types::parse_functype(&t2[2..]);
    let r3 = w3::wat_parse_types::parse_functype(&t3[2..]);
    compare_three!("functype_results", r1, r2, r3);
}

#[test]
fn test_parse_functype_both() {
    let input = "(func (param i32 i64) (result f64))";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_types::parse_functype(&t1[2..]);
    let r2 = w2::wat_parse_types::parse_functype(&t2[2..]);
    let r3 = w3::wat_parse_types::parse_functype(&t3[2..]);
    compare_three!("functype_both", r1, r2, r3);
}

#[test]
fn test_parse_functype_named_params() {
    let input = "(func (param $x i32) (param $y i64) (result i32))";
    let t1 = w1::wat_lexer::tokenize(input).unwrap();
    let t2 = w2::wat_lexer::tokenize(input).unwrap();
    let t3 = w3::wat_lexer::tokenize(input).unwrap();
    let r1 = w1::wat_parse_types::parse_functype(&t1[2..]);
    let r2 = w2::wat_parse_types::parse_functype(&t2[2..]);
    let r3 = w3::wat_parse_types::parse_functype(&t3[2..]);
    compare_three!("functype_named_params", r1, r2, r3);
}

#[test]
fn test_parse_limits_min_only() {
    compare_parse!("limits_min_only", "1", parse_limits);
}

#[test]
fn test_parse_limits_min_max() {
    compare_parse!("limits_min_max", "1 10", parse_limits);
}

#[test]
fn test_parse_memtype() {
    compare_parse!("memtype", "0 65536", parse_memtype);
}

#[test]
fn test_parse_tabletype() {
    compare_parse!("tabletype", "0 100 funcref", parse_tabletype);
}

#[test]
fn test_parse_globaltype_immut() {
    compare_parse!("globaltype_immut", "i32", parse_globaltype);
}

#[test]
fn test_parse_globaltype_mut() {
    compare_parse!("globaltype_mut", "(mut i64)", parse_globaltype);
}
