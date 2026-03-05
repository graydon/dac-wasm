/// Differential tests for Trap enum across w1, w2, w3.

use crate::compare_three;

#[test]
fn debug_variants_match() {
    // Unit variants
    compare_three!("Trap::Unreachable debug",
        w1::trap::Trap::Unreachable,
        w2::trap::Trap::Unreachable,
        w3::trap::Trap::Unreachable);
    compare_three!("Trap::IntegerOverflow debug",
        w1::trap::Trap::IntegerOverflow,
        w2::trap::Trap::IntegerOverflow,
        w3::trap::Trap::IntegerOverflow);
    compare_three!("Trap::IntegerDivideByZero debug",
        w1::trap::Trap::IntegerDivideByZero,
        w2::trap::Trap::IntegerDivideByZero,
        w3::trap::Trap::IntegerDivideByZero);
    compare_three!("Trap::InvalidConversionToInteger debug",
        w1::trap::Trap::InvalidConversionToInteger,
        w2::trap::Trap::InvalidConversionToInteger,
        w3::trap::Trap::InvalidConversionToInteger);
    compare_three!("Trap::UndefinedElement debug",
        w1::trap::Trap::UndefinedElement,
        w2::trap::Trap::UndefinedElement,
        w3::trap::Trap::UndefinedElement);
    compare_three!("Trap::UninitializedElement debug",
        w1::trap::Trap::UninitializedElement,
        w2::trap::Trap::UninitializedElement,
        w3::trap::Trap::UninitializedElement);
    compare_three!("Trap::IndirectCallTypeMismatch debug",
        w1::trap::Trap::IndirectCallTypeMismatch,
        w2::trap::Trap::IndirectCallTypeMismatch,
        w3::trap::Trap::IndirectCallTypeMismatch);
    compare_three!("Trap::MemoryAccessOutOfBounds debug",
        w1::trap::Trap::MemoryAccessOutOfBounds,
        w2::trap::Trap::MemoryAccessOutOfBounds,
        w3::trap::Trap::MemoryAccessOutOfBounds);
    compare_three!("Trap::UndefinedMemory debug",
        w1::trap::Trap::UndefinedMemory,
        w2::trap::Trap::UndefinedMemory,
        w3::trap::Trap::UndefinedMemory);
    compare_three!("Trap::CallStackExhausted debug",
        w1::trap::Trap::CallStackExhausted,
        w2::trap::Trap::CallStackExhausted,
        w3::trap::Trap::CallStackExhausted);
}

#[test]
fn debug_other_variant() {
    let msgs = ["custom error", "", "hello world 123!@#"];
    for msg in &msgs {
        compare_three!(
            format!("Trap::Other({:?}) debug", msg),
            w1::trap::Trap::Other(msg.to_string()),
            w2::trap::Trap::Other(msg.to_string()),
            w3::trap::Trap::Other(msg.to_string())
        );
    }
}

#[test]
fn display_variants_match() {
    let traps_w1 = [
        w1::trap::Trap::Unreachable,
        w1::trap::Trap::IntegerOverflow,
        w1::trap::Trap::IntegerDivideByZero,
        w1::trap::Trap::InvalidConversionToInteger,
        w1::trap::Trap::UndefinedElement,
        w1::trap::Trap::UninitializedElement,
        w1::trap::Trap::IndirectCallTypeMismatch,
        w1::trap::Trap::MemoryAccessOutOfBounds,
        w1::trap::Trap::UndefinedMemory,
        w1::trap::Trap::CallStackExhausted,
        w1::trap::Trap::Other("test message".into()),
    ];
    let traps_w2 = [
        w2::trap::Trap::Unreachable,
        w2::trap::Trap::IntegerOverflow,
        w2::trap::Trap::IntegerDivideByZero,
        w2::trap::Trap::InvalidConversionToInteger,
        w2::trap::Trap::UndefinedElement,
        w2::trap::Trap::UninitializedElement,
        w2::trap::Trap::IndirectCallTypeMismatch,
        w2::trap::Trap::MemoryAccessOutOfBounds,
        w2::trap::Trap::UndefinedMemory,
        w2::trap::Trap::CallStackExhausted,
        w2::trap::Trap::Other("test message".into()),
    ];
    let traps_w3 = [
        w3::trap::Trap::Unreachable,
        w3::trap::Trap::IntegerOverflow,
        w3::trap::Trap::IntegerDivideByZero,
        w3::trap::Trap::InvalidConversionToInteger,
        w3::trap::Trap::UndefinedElement,
        w3::trap::Trap::UninitializedElement,
        w3::trap::Trap::IndirectCallTypeMismatch,
        w3::trap::Trap::MemoryAccessOutOfBounds,
        w3::trap::Trap::UndefinedMemory,
        w3::trap::Trap::CallStackExhausted,
        w3::trap::Trap::Other("test message".into()),
    ];
    for (i, ((t1, t2), t3)) in traps_w1.iter().zip(&traps_w2).zip(&traps_w3).enumerate() {
        let d1 = format!("{}", t1);
        let d2 = format!("{}", t2);
        let d3 = format!("{}", t3);
        assert!(
            d1 == d2 && d2 == d3,
            "Display mismatch at index {}: w1={}, w2={}, w3={}", i, d1, d2, d3
        );
    }
}

#[test]
fn partial_eq_same_variant() {
    // Each variant should equal itself
    assert_eq!(w1::trap::Trap::Unreachable, w1::trap::Trap::Unreachable);
    assert_eq!(w2::trap::Trap::IntegerOverflow, w2::trap::Trap::IntegerOverflow);
    assert_eq!(w3::trap::Trap::MemoryAccessOutOfBounds, w3::trap::Trap::MemoryAccessOutOfBounds);
    assert_eq!(
        w1::trap::Trap::Other("x".into()),
        w1::trap::Trap::Other("x".into())
    );
}

#[test]
fn partial_eq_different_variant() {
    assert_ne!(w1::trap::Trap::Unreachable, w1::trap::Trap::IntegerOverflow);
    assert_ne!(w2::trap::Trap::UndefinedElement, w2::trap::Trap::UndefinedMemory);
    assert_ne!(w3::trap::Trap::CallStackExhausted, w3::trap::Trap::Unreachable);
    assert_ne!(
        w1::trap::Trap::Other("a".into()),
        w1::trap::Trap::Other("b".into())
    );
    assert_ne!(
        w2::trap::Trap::Other("x".into()),
        w2::trap::Trap::Unreachable
    );
}

#[test]
fn clone_preserves_equality() {
    let traps = [
        w1::trap::Trap::Unreachable,
        w1::trap::Trap::MemoryAccessOutOfBounds,
        w1::trap::Trap::Other("cloned".into()),
    ];
    for t in &traps {
        let cloned = t.clone();
        assert_eq!(t, &cloned);
        compare_three!(
            "clone matches across impls",
            format!("{:?}", t),
            format!("{:?}", cloned),
            format!("{:?}", t.clone())
        );
    }
}
