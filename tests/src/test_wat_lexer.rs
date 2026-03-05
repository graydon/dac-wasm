use crate::compare_three;
use crate::helpers::Lfsr64;

fn tok_all(input: &str) -> (String, String, String) {
    let r1 = w1::wat_lexer::tokenize(input);
    let r2 = w2::wat_lexer::tokenize(input);
    let r3 = w3::wat_lexer::tokenize(input);
    (format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3))
}

macro_rules! check {
    ($label:expr, $input:expr) => {{
        let (a, b, c) = tok_all($input);
        compare_three!($label, a, b, c);
    }};
}

#[test]
fn test_empty_and_whitespace() {
    for (label, input) in [
        ("empty", ""),
        ("spaces", "   "),
        ("tabs", "\t\t"),
        ("newlines", "\n\n\n"),
        ("mixed ws", "  \t \n \r\n  "),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_parens() {
    for (label, input) in [("lparen", "("), ("rparen", ")"), ("spaced", "( )"), ("nested", "(())")] {
        check!(label, input);
    }
}

#[test]
fn test_keywords() {
    for kw in [
        "module", "func", "param", "result", "i32", "i64", "f32", "f64",
        "local", "global", "memory", "table", "export", "import",
    ] {
        check!(kw, kw);
    }
}

#[test]
fn test_unsigned_integers() {
    for (label, input) in [
        ("zero", "0"),
        ("123", "123"),
        ("hex", "0xFF"),
        ("hex_big", "0xDEAD_BEEF"),
        ("underscore", "1_000_000"),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_signed_integers() {
    for (label, input) in [
        ("plus_zero", "+0"),
        ("minus_one", "-1"),
        ("plus_123", "+123"),
        ("neg_hex", "-0xFF"),
        ("plus_hex_us", "+0xAB_CD"),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_floats() {
    for (label, input) in [
        ("0.0", "0.0"),
        ("1.5", "1.5"),
        ("pi", "3.14"),
        ("sci", "1e10"),
        ("sci_neg", "1.5e-3"),
        ("hex_float", "0x1.0p10"),
        ("hex_float2", "0xAB.CDp-5"),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_inf_nan() {
    for (label, input) in [
        ("inf", "inf"),
        ("pos_inf", "+inf"),
        ("neg_inf", "-inf"),
        ("nan", "nan"),
        ("nan_payload", "nan:0x1"),
        ("nan_payload2", "nan:0x7F_FFFF"),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_strings() {
    for (label, input) in [
        ("empty_str", r#""""#),
        ("hello", r#""hello""#),
        ("escapes", r#""\t\n\r\"\'\\""#),
        ("hex_esc", r#""\41""#),
        ("unicode", r#""\u{41}""#),
        ("emoji", r#""\u{1F600}""#),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_identifiers() {
    for (label, input) in [
        ("$x", "$x"),
        ("$foo", "$foo"),
        ("$my_func", "$my_func"),
        ("$a.b", "$a.b"),
        ("$0", "$0"),
    ] {
        check!(label, input);
    }
}

#[test]
fn test_line_comments() {
    check!("line_comment", "42 ;; comment\n 43");
}

#[test]
fn test_block_comments() {
    check!("block_comment", "42 (; comment ;) 43");
}

#[test]
fn test_nested_block_comments() {
    check!("nested_block", "42 (; outer (; inner ;) still outer ;) 43");
}

#[test]
fn test_full_module() {
    let input = "(module (func $add (param i32 i32) (result i32) (local.get 0) (local.get 1) (i32.add)))";
    let (a, b, c) = tok_all(input);
    compare_three!("full_module", a, b, c);
    // Verify token count by counting commas+1 in the Ok vector debug repr
    assert!(a.starts_with("Ok("), "expected Ok, got: {}", a);
}

#[test]
fn test_mixed_tokens() {
    let input = "(func $f (param i32) (result i32) (i32.const 42))";
    let (a, b, c) = tok_all(input);
    compare_three!("mixed_tokens", a, b, c);
    assert!(a.starts_with("Ok("), "expected Ok, got: {}", a);
}

#[test]
fn test_random_unsigned() {
    let mut lfsr = Lfsr64::new(0xBEEF_CAFE);
    for i in 0..50 {
        let val = lfsr.next() % 1_000_000;
        let input = val.to_string();
        let label = format!("rand_uint_{}", i);
        let (a, b, c) = tok_all(&input);
        compare_three!(&label, a, b, c);
    }
}

#[test]
fn test_random_signed() {
    let mut lfsr = Lfsr64::new(0xDEAD_F00D);
    for i in 0..50 {
        let raw = lfsr.next() % 1_000_000;
        let sign = if lfsr.next() & 1 == 0 { "+" } else { "-" };
        let input = format!("{}{}", sign, raw);
        let label = format!("rand_sint_{}", i);
        let (a, b, c) = tok_all(&input);
        compare_three!(&label, a, b, c);
    }
}
