use crate::compare_three;

/// Build a VM with configurable memory, execute code, return Result.
macro_rules! run_vm_grow {
    ($cr:ident, $min:expr, $max:expr, $results:expr, $code:expr) => {{
        use $cr::exec::Vm;
        use $cr::func_instance::FuncInstance;
        use $cr::memory::Memory;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        use $cr::types::FuncType;
        let ft = FuncType { params: vec![], results: $results };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local {
            type_idx: 0, module_idx: 0, code: $code, locals: vec![],
        });
        let idx = store.add_memory(Memory::new($min, $max));
        let mut mi = ModuleInstance::new(vec![ft]);
        mi.add_memory_addr(idx);
        Vm::new(store, vec![mi]).invoke(0, vec![])
    }};
}

macro_rules! I { ($cr:ident, $v:ident $($a:tt)*) => { $cr::instruction::Instruction::$v$($a)* }; }
fn ma(o: u32) -> w1::instruction::MemArg { w1::instruction::MemArg { align: 0, offset: o } }
fn mb(o: u32) -> w2::instruction::MemArg { w2::instruction::MemArg { align: 0, offset: o } }
fn mc(o: u32) -> w3::instruction::MemArg { w3::instruction::MemArg { align: 0, offset: o } }

// ── Test 1: Grow and access boundary ────────────────────────────────

#[test]
fn test_grow_and_access_boundary() {
    // Grow from 1 to 2 pages, store at 65535 (last byte of p1) and 65536 (first byte of p2),
    // load both back, return sum as i32.
    macro_rules! code { ($cr:ident, $m:ident) => { vec![
        // Grow by 1 page
        I!($cr, I32Const(1)), I!($cr, GrowMemory), I!($cr, Drop),
        // Store 0xAA at offset 65535 (last byte of page 1)
        I!($cr, I32Const(65535)), I!($cr, I32Const(0xAA)), I!($cr, I32Store8($m(0))),
        // Store 0xBB at offset 65536 (first byte of page 2)
        I!($cr, I32Const(65536_i32)), I!($cr, I32Const(0xBB)), I!($cr, I32Store8($m(0))),
        // Load both back
        I!($cr, I32Const(65535)), I!($cr, I32Load8U($m(0))),
        I!($cr, I32Const(65536_i32)), I!($cr, I32Load8U($m(0))),
        // Add them: 0xAA + 0xBB = 0x165 = 357
        I!($cr, I32Add),
        I!($cr, End),
    ] }; }

    let v1 = run_vm_grow!(w1, 1, None, vec![w1::types::ValueType::I32], code!(w1, ma));
    let v2 = run_vm_grow!(w2, 1, None, vec![w2::types::ValueType::I32], code!(w2, mb));
    let v3 = run_vm_grow!(w3, 1, None, vec![w3::types::ValueType::I32], code!(w3, mc));
    compare_three!("grow_and_access_boundary", v1, v2, v3);
}

// ── Test 2: Grow returns old size ───────────────────────────────────

#[test]
fn test_grow_returns_old_size() {
    // Start at 1 page. Grow by 1 -> should return 1. Grow by 1 -> should return 2.
    // Return first_result * 100 + second_result = 1*100+2 = 102.
    macro_rules! code { ($cr:ident) => { vec![
        I!($cr, I32Const(1)), I!($cr, GrowMemory),   // stack: [1] (old size)
        I!($cr, I32Const(100)), I!($cr, I32Mul),      // stack: [100]
        I!($cr, I32Const(1)), I!($cr, GrowMemory),    // stack: [100, 2]
        I!($cr, I32Add),                               // stack: [102]
        I!($cr, End),
    ] }; }

    let v1 = run_vm_grow!(w1, 1, None, vec![w1::types::ValueType::I32], code!(w1));
    let v2 = run_vm_grow!(w2, 1, None, vec![w2::types::ValueType::I32], code!(w2));
    let v3 = run_vm_grow!(w3, 1, None, vec![w3::types::ValueType::I32], code!(w3));
    compare_three!("grow_returns_old_size", v1, v2, v3);
}

// ── Test 3: Grow failure returns -1 ─────────────────────────────────

#[test]
fn test_grow_failure_returns_neg1() {
    // Start 1 page, max 2. Grow by 1 (ok, returns 1). Grow by 2 (exceeds max, returns -1).
    // Then current_memory should be 2.
    // Return: grow1_result * 10000 + grow2_result_unsigned * 100 + current_memory
    // = 1*10000 + (0xFFFFFFFF as i32 = -1, but we use raw bits) ...
    // Simpler: just encode the three values on the stack and combine.
    // grow1=1, grow2=-1 (0xFFFFFFFF), current=2
    // Return grow1 shifted: grow1 * 1000000 + (grow2 & 0xFFFF) * 1000 + current
    // But let's keep it simple: return (current_memory) after both grows, separately test grow results.
    macro_rules! code_grow_results { ($cr:ident) => { vec![
        // First grow: delta=1, should succeed, returns 1
        I!($cr, I32Const(1)), I!($cr, GrowMemory),
        // Second grow: delta=2, should fail, returns -1
        I!($cr, I32Const(2)), I!($cr, GrowMemory),
        // Stack has [1, -1]. Multiply first by 1000, add second.
        // But -1 + 1000 = 999. Let's just return both separately.
        // Actually, combine: first * 100 + (second & 0xFF)
        // 1 * 100 + (0xFF) = 355 ... let's just sum both for a simple check.
        // Or better: drop both and return current_memory.
        I!($cr, Drop), I!($cr, Drop),
        I!($cr, CurrentMemory),
        I!($cr, End),
    ] }; }

    // Check that current_memory is 2 after successful grow + failed grow
    let v1 = run_vm_grow!(w1, 1, Some(2), vec![w1::types::ValueType::I32], code_grow_results!(w1));
    let v2 = run_vm_grow!(w2, 1, Some(2), vec![w2::types::ValueType::I32], code_grow_results!(w2));
    let v3 = run_vm_grow!(w3, 1, Some(2), vec![w3::types::ValueType::I32], code_grow_results!(w3));
    compare_three!("grow_failure_current_mem", v1, v2, v3);

    // Also check the return values of the grow operations directly
    macro_rules! code_grow_ret { ($cr:ident) => { vec![
        I!($cr, I32Const(1)), I!($cr, GrowMemory),   // returns 1 (old page count)
        I!($cr, I32Const(2)), I!($cr, GrowMemory),   // returns -1 (failure)
        // stack: [1, -1]. Add them => 0.
        I!($cr, I32Add),
        I!($cr, End),
    ] }; }

    let r1 = run_vm_grow!(w1, 1, Some(2), vec![w1::types::ValueType::I32], code_grow_ret!(w1));
    let r2 = run_vm_grow!(w2, 1, Some(2), vec![w2::types::ValueType::I32], code_grow_ret!(w2));
    let r3 = run_vm_grow!(w3, 1, Some(2), vec![w3::types::ValueType::I32], code_grow_ret!(w3));
    compare_three!("grow_failure_return_values", r1, r2, r3);
}

// ── Test 4: Access out of bounds after failed grow ──────────────────

#[test]
fn test_oob_after_failed_grow() {
    // Start 1 page, max 2. Grow by 1 (ok). Grow by 2 (fails). Try to load at offset 2*65536
    // which is beyond the 2-page limit — should trap.
    macro_rules! code { ($cr:ident, $m:ident) => { vec![
        I!($cr, I32Const(1)), I!($cr, GrowMemory), I!($cr, Drop),   // grow ok
        I!($cr, I32Const(2)), I!($cr, GrowMemory), I!($cr, Drop),   // grow fail
        // Access at offset 131072 (2*65536) — beyond 2 pages, should trap
        I!($cr, I32Const(131072_i32)), I!($cr, I32Load($m(0))),
        I!($cr, End),
    ] }; }

    let v1 = run_vm_grow!(w1, 1, Some(2), vec![w1::types::ValueType::I32], code!(w1, ma));
    let v2 = run_vm_grow!(w2, 1, Some(2), vec![w2::types::ValueType::I32], code!(w2, mb));
    let v3 = run_vm_grow!(w3, 1, Some(2), vec![w3::types::ValueType::I32], code!(w3, mc));

    assert!(v1.is_err(), "w1 should trap on oob access after failed grow");
    assert!(v2.is_err(), "w2 should trap on oob access after failed grow");
    assert!(v3.is_err(), "w3 should trap on oob access after failed grow");
    compare_three!("oob_after_failed_grow_trap", v1, v2, v3);
}

// ── Test 5: Grow by zero ────────────────────────────────────────────

#[test]
fn test_grow_by_zero() {
    // grow_memory(0) should succeed and return current page count (1).
    macro_rules! code { ($cr:ident) => { vec![
        I!($cr, I32Const(0)), I!($cr, GrowMemory),
        I!($cr, End),
    ] }; }

    let v1 = run_vm_grow!(w1, 1, Some(3), vec![w1::types::ValueType::I32], code!(w1));
    let v2 = run_vm_grow!(w2, 1, Some(3), vec![w2::types::ValueType::I32], code!(w2));
    let v3 = run_vm_grow!(w3, 1, Some(3), vec![w3::types::ValueType::I32], code!(w3));
    compare_three!("grow_by_zero", v1, v2, v3);
}

// ── Test 5b: Grow by zero after grow ────────────────────────────────

#[test]
fn test_grow_by_zero_after_grow() {
    // Grow by 2 (1->3), then grow by 0, should return 3.
    macro_rules! code { ($cr:ident) => { vec![
        I!($cr, I32Const(2)), I!($cr, GrowMemory), I!($cr, Drop),
        I!($cr, I32Const(0)), I!($cr, GrowMemory),
        I!($cr, End),
    ] }; }

    let v1 = run_vm_grow!(w1, 1, Some(3), vec![w1::types::ValueType::I32], code!(w1));
    let v2 = run_vm_grow!(w2, 1, Some(3), vec![w2::types::ValueType::I32], code!(w2));
    let v3 = run_vm_grow!(w3, 1, Some(3), vec![w3::types::ValueType::I32], code!(w3));
    compare_three!("grow_by_zero_after_grow", v1, v2, v3);
}
