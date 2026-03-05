use crate::helpers::Lfsr64;
use crate::compare_three;

/// Build a VM with 1-page memory, execute code, return Result.
macro_rules! run_vm_mem {
    ($cr:ident, $results:expr, $code:expr) => {{
        use $cr::exec::Vm;
        use $cr::func_instance::FuncInstance;
        use $cr::memory::Memory;
        use $cr::module_instance::ModuleInstance;
        use $cr::store::Store;
        use $cr::types::FuncType;
        let ft = FuncType { params: vec![], results: $results };
        let mut store = Store::new();
        store.funcs.push(FuncInstance::Local { type_idx: 0, module_idx: 0, code: $code, locals: vec![] });
        let idx = store.add_memory(Memory::new(1, None));
        let mut mi = ModuleInstance::new(vec![ft]);
        mi.add_memory_addr(idx);
        Vm::new(store, vec![mi]).invoke(0, vec![])
    }};
}

/// Run identical instruction sequences on all 3 crates and compare.
macro_rules! tri_mem {
    ($label:expr, i32, [$($i1:expr),+], [$($i2:expr),+], [$($i3:expr),+]) => {{
        let v1 = run_vm_mem!(w1, vec![w1::types::ValueType::I32], vec![$($i1,)+ w1::instruction::Instruction::End]);
        let v2 = run_vm_mem!(w2, vec![w2::types::ValueType::I32], vec![$($i2,)+ w2::instruction::Instruction::End]);
        let v3 = run_vm_mem!(w3, vec![w3::types::ValueType::I32], vec![$($i3,)+ w3::instruction::Instruction::End]);
        compare_three!($label, v1, v2, v3);
    }};
    ($label:expr, i64, [$($i1:expr),+], [$($i2:expr),+], [$($i3:expr),+]) => {{
        let v1 = run_vm_mem!(w1, vec![w1::types::ValueType::I64], vec![$($i1,)+ w1::instruction::Instruction::End]);
        let v2 = run_vm_mem!(w2, vec![w2::types::ValueType::I64], vec![$($i2,)+ w2::instruction::Instruction::End]);
        let v3 = run_vm_mem!(w3, vec![w3::types::ValueType::I64], vec![$($i3,)+ w3::instruction::Instruction::End]);
        compare_three!($label, v1, v2, v3);
    }};
    ($label:expr, f32, [$($i1:expr),+], [$($i2:expr),+], [$($i3:expr),+]) => {{
        let v1 = run_vm_mem!(w1, vec![w1::types::ValueType::F32], vec![$($i1,)+ w1::instruction::Instruction::End]);
        let v2 = run_vm_mem!(w2, vec![w2::types::ValueType::F32], vec![$($i2,)+ w2::instruction::Instruction::End]);
        let v3 = run_vm_mem!(w3, vec![w3::types::ValueType::F32], vec![$($i3,)+ w3::instruction::Instruction::End]);
        compare_three!($label, v1, v2, v3);
    }};
    ($label:expr, f64, [$($i1:expr),+], [$($i2:expr),+], [$($i3:expr),+]) => {{
        let v1 = run_vm_mem!(w1, vec![w1::types::ValueType::F64], vec![$($i1,)+ w1::instruction::Instruction::End]);
        let v2 = run_vm_mem!(w2, vec![w2::types::ValueType::F64], vec![$($i2,)+ w2::instruction::Instruction::End]);
        let v3 = run_vm_mem!(w3, vec![w3::types::ValueType::F64], vec![$($i3,)+ w3::instruction::Instruction::End]);
        compare_three!($label, v1, v2, v3);
    }};
}

macro_rules! I { ($cr:ident, $v:ident $($a:tt)*) => { $cr::instruction::Instruction::$v$($a)* }; }
fn ma(o: u32) -> w1::instruction::MemArg { w1::instruction::MemArg { align: 0, offset: o } }
fn mb(o: u32) -> w2::instruction::MemArg { w2::instruction::MemArg { align: 0, offset: o } }
fn mc(o: u32) -> w3::instruction::MemArg { w3::instruction::MemArg { align: 0, offset: o } }

#[test]
fn test_i32_store_load() {
    tri_mem!("i32_store_load", i32,
        [I!(w1, I32Const(0)), I!(w1, I32Const(42)), I!(w1, I32Store(ma(0))), I!(w1, I32Const(0)), I!(w1, I32Load(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, I32Const(42)), I!(w2, I32Store(mb(0))), I!(w2, I32Const(0)), I!(w2, I32Load(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, I32Const(42)), I!(w3, I32Store(mc(0))), I!(w3, I32Const(0)), I!(w3, I32Load(mc(0)))]);
}

#[test]
fn test_i64_store_load() {
    tri_mem!("i64_store_load", i64,
        [I!(w1, I32Const(8)), I!(w1, I64Const(0x0102030405060708)), I!(w1, I64Store(ma(0))), I!(w1, I32Const(8)), I!(w1, I64Load(ma(0)))],
        [I!(w2, I32Const(8)), I!(w2, I64Const(0x0102030405060708)), I!(w2, I64Store(mb(0))), I!(w2, I32Const(8)), I!(w2, I64Load(mb(0)))],
        [I!(w3, I32Const(8)), I!(w3, I64Const(0x0102030405060708)), I!(w3, I64Store(mc(0))), I!(w3, I32Const(8)), I!(w3, I64Load(mc(0)))]);
}

#[test]
fn test_f32_store_load() {
    tri_mem!("f32_store_load", f32,
        [I!(w1, I32Const(0)), I!(w1, F32Const(3.14)), I!(w1, F32Store(ma(0))), I!(w1, I32Const(0)), I!(w1, F32Load(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, F32Const(3.14)), I!(w2, F32Store(mb(0))), I!(w2, I32Const(0)), I!(w2, F32Load(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, F32Const(3.14)), I!(w3, F32Store(mc(0))), I!(w3, I32Const(0)), I!(w3, F32Load(mc(0)))]);
}

#[test]
fn test_f64_store_load() {
    tri_mem!("f64_store_load", f64,
        [I!(w1, I32Const(0)), I!(w1, F64Const(2.718281828)), I!(w1, F64Store(ma(0))), I!(w1, I32Const(0)), I!(w1, F64Load(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, F64Const(2.718281828)), I!(w2, F64Store(mb(0))), I!(w2, I32Const(0)), I!(w2, F64Load(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, F64Const(2.718281828)), I!(w3, F64Store(mc(0))), I!(w3, I32Const(0)), I!(w3, F64Load(mc(0)))]);
}

#[test]
fn test_partial_loads_i32() {
    let val = 0xFEDCBA98_u32 as i32;
    macro_rules! check {
        ($lbl:expr, $load:ident) => { tri_mem!($lbl, i32,
            [I!(w1, I32Const(16)), I!(w1, I32Const(val)), I!(w1, I32Store(ma(0))), I!(w1, I32Const(16)), I!(w1, $load(ma(0)))],
            [I!(w2, I32Const(16)), I!(w2, I32Const(val)), I!(w2, I32Store(mb(0))), I!(w2, I32Const(16)), I!(w2, $load(mb(0)))],
            [I!(w3, I32Const(16)), I!(w3, I32Const(val)), I!(w3, I32Store(mc(0))), I!(w3, I32Const(16)), I!(w3, $load(mc(0)))]); };
    }
    check!("i32load8s", I32Load8S);
    check!("i32load8u", I32Load8U);
    check!("i32load16s", I32Load16S);
    check!("i32load16u", I32Load16U);
}

#[test]
fn test_partial_stores_i32() {
    tri_mem!("i32_store8", i32,
        [I!(w1, I32Const(32)), I!(w1, I32Const(0xAB)), I!(w1, I32Store8(ma(0))), I!(w1, I32Const(32)), I!(w1, I32Load8U(ma(0)))],
        [I!(w2, I32Const(32)), I!(w2, I32Const(0xAB)), I!(w2, I32Store8(mb(0))), I!(w2, I32Const(32)), I!(w2, I32Load8U(mb(0)))],
        [I!(w3, I32Const(32)), I!(w3, I32Const(0xAB)), I!(w3, I32Store8(mc(0))), I!(w3, I32Const(32)), I!(w3, I32Load8U(mc(0)))]);
    tri_mem!("i32_store16", i32,
        [I!(w1, I32Const(32)), I!(w1, I32Const(0xBEEF)), I!(w1, I32Store16(ma(0))), I!(w1, I32Const(32)), I!(w1, I32Load16U(ma(0)))],
        [I!(w2, I32Const(32)), I!(w2, I32Const(0xBEEF)), I!(w2, I32Store16(mb(0))), I!(w2, I32Const(32)), I!(w2, I32Load16U(mb(0)))],
        [I!(w3, I32Const(32)), I!(w3, I32Const(0xBEEF)), I!(w3, I32Store16(mc(0))), I!(w3, I32Const(32)), I!(w3, I32Load16U(mc(0)))]);
}

#[test]
fn test_partial_i64() {
    tri_mem!("i64_store32", i64,
        [I!(w1, I32Const(0)), I!(w1, I64Const(0xAABBCCDD)), I!(w1, I64Store32(ma(0))), I!(w1, I32Const(0)), I!(w1, I64Load32U(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, I64Const(0xAABBCCDD)), I!(w2, I64Store32(mb(0))), I!(w2, I32Const(0)), I!(w2, I64Load32U(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, I64Const(0xAABBCCDD)), I!(w3, I64Store32(mc(0))), I!(w3, I32Const(0)), I!(w3, I64Load32U(mc(0)))]);
    tri_mem!("i64_store8", i64,
        [I!(w1, I32Const(0)), I!(w1, I64Const(0xFF)), I!(w1, I64Store8(ma(0))), I!(w1, I32Const(0)), I!(w1, I64Load8U(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, I64Const(0xFF)), I!(w2, I64Store8(mb(0))), I!(w2, I32Const(0)), I!(w2, I64Load8U(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, I64Const(0xFF)), I!(w3, I64Store8(mc(0))), I!(w3, I32Const(0)), I!(w3, I64Load8U(mc(0)))]);
    tri_mem!("i64_store16", i64,
        [I!(w1, I32Const(0)), I!(w1, I64Const(0x1234)), I!(w1, I64Store16(ma(0))), I!(w1, I32Const(0)), I!(w1, I64Load16U(ma(0)))],
        [I!(w2, I32Const(0)), I!(w2, I64Const(0x1234)), I!(w2, I64Store16(mb(0))), I!(w2, I32Const(0)), I!(w2, I64Load16U(mb(0)))],
        [I!(w3, I32Const(0)), I!(w3, I64Const(0x1234)), I!(w3, I64Store16(mc(0))), I!(w3, I32Const(0)), I!(w3, I64Load16U(mc(0)))]);
}

#[test]
fn test_current_memory_and_grow() {
    tri_mem!("mem_grow", i32,
        [I!(w1, CurrentMemory), I!(w1, Drop), I!(w1, I32Const(2)), I!(w1, GrowMemory), I!(w1, Drop), I!(w1, CurrentMemory)],
        [I!(w2, CurrentMemory), I!(w2, Drop), I!(w2, I32Const(2)), I!(w2, GrowMemory), I!(w2, Drop), I!(w2, CurrentMemory)],
        [I!(w3, CurrentMemory), I!(w3, Drop), I!(w3, I32Const(2)), I!(w3, GrowMemory), I!(w3, Drop), I!(w3, CurrentMemory)]);
}

#[test]
fn test_oob_load() {
    let v1 = run_vm_mem!(w1, vec![w1::types::ValueType::I32], vec![I!(w1, I32Const(65536)), I!(w1, I32Load(ma(0))), I!(w1, End)]);
    let v2 = run_vm_mem!(w2, vec![w2::types::ValueType::I32], vec![I!(w2, I32Const(65536)), I!(w2, I32Load(mb(0))), I!(w2, End)]);
    let v3 = run_vm_mem!(w3, vec![w3::types::ValueType::I32], vec![I!(w3, I32Const(65536)), I!(w3, I32Load(mc(0))), I!(w3, End)]);
    assert!(v1.is_err() && v2.is_err() && v3.is_err(), "oob load should trap");
}

#[test]
fn test_oob_store() {
    let v1 = run_vm_mem!(w1, vec![], vec![I!(w1, I32Const(65535)), I!(w1, I32Const(1)), I!(w1, I32Store(ma(0))), I!(w1, End)]);
    let v2 = run_vm_mem!(w2, vec![], vec![I!(w2, I32Const(65535)), I!(w2, I32Const(1)), I!(w2, I32Store(mb(0))), I!(w2, End)]);
    let v3 = run_vm_mem!(w3, vec![], vec![I!(w3, I32Const(65535)), I!(w3, I32Const(1)), I!(w3, I32Store(mc(0))), I!(w3, End)]);
    assert!(v1.is_err() && v2.is_err() && v3.is_err(), "oob store should trap");
}

#[test]
fn test_randomized_i32_store_load() {
    let mut rng = Lfsr64::new(0xCAFE_BABE);
    for i in 0..20 {
        let val = rng.next_i32();
        let off = (rng.next_u32() % 65532) as i32;
        tri_mem!(&format!("rand_i32_{i}"), i32,
            [I!(w1, I32Const(off)), I!(w1, I32Const(val)), I!(w1, I32Store(ma(0))), I!(w1, I32Const(off)), I!(w1, I32Load(ma(0)))],
            [I!(w2, I32Const(off)), I!(w2, I32Const(val)), I!(w2, I32Store(mb(0))), I!(w2, I32Const(off)), I!(w2, I32Load(mb(0)))],
            [I!(w3, I32Const(off)), I!(w3, I32Const(val)), I!(w3, I32Store(mc(0))), I!(w3, I32Const(off)), I!(w3, I32Load(mc(0)))]);
    }
}

#[test]
fn test_randomized_i64_store_load() {
    let mut rng = Lfsr64::new(0xDEAD_FACE);
    for i in 0..10 {
        let val = rng.next_i64();
        let off = (rng.next_u32() % 65528) as i32;
        tri_mem!(&format!("rand_i64_{i}"), i64,
            [I!(w1, I32Const(off)), I!(w1, I64Const(val)), I!(w1, I64Store(ma(0))), I!(w1, I32Const(off)), I!(w1, I64Load(ma(0)))],
            [I!(w2, I32Const(off)), I!(w2, I64Const(val)), I!(w2, I64Store(mb(0))), I!(w2, I32Const(off)), I!(w2, I64Load(mb(0)))],
            [I!(w3, I32Const(off)), I!(w3, I64Const(val)), I!(w3, I64Store(mc(0))), I!(w3, I32Const(off)), I!(w3, I64Load(mc(0)))]);
    }
}
