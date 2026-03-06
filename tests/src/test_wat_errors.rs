use crate::compare_three;

/// Helper: feed malformed WAT to all three parsers, assert all agree on rejection.
macro_rules! check_err {
    ($label:expr, $wat:expr) => {{
        let r1 = w1::wat_parse_module::parse_wat($wat);
        let r2 = w2::wat_parse_module::parse_wat($wat);
        let r3 = w3::wat_parse_module::parse_wat($wat);
        compare_three!(
            $label,
            r1.is_err(),
            r2.is_err(),
            r3.is_err()
        );
        assert!(r1.is_err(), "{}: should be rejected", $label);
    }};
}

/// Empty string is not a valid module.
#[test]
fn test_err_empty_string() {
    check_err!("empty_string", "");
}

/// Bare keyword without parentheses — not an s-expression at all.
#[test]
fn test_err_bare_keyword() {
    check_err!("bare_keyword", "module");
}

/// Top-level form must be `(module ...)`, not bare `(func)`.
#[test]
fn test_err_no_module() {
    check_err!("no_module", "(func)");
}

/// Unknown instruction keyword inside a function body.
#[test]
fn test_err_unknown_keyword() {
    check_err!("unknown_keyword", "(module (func xyzzy))");
}

/// Invalid value type name in a param declaration.
#[test]
fn test_err_bad_value_type() {
    check_err!("bad_value_type", "(module (func (param flurble)))");
}

/// Reference to an undefined function name.
#[test]
fn test_err_unresolved_name() {
    check_err!("unresolved_name", "(module (func (call $nonexistent)))");
}

/// Mismatched parentheses — more opens than closes.
#[test]
fn test_err_mismatched_parens() {
    check_err!("mismatched_parens", "(module (func (block");
}

/// Completely bogus token that isn't even an s-expression.
#[test]
fn test_err_garbage_input() {
    check_err!("garbage_input", "}}}}not wasm at all{{{");
}
