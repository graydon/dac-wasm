/// Module instantiation: turns a decoded Module into a live ModuleInstance + populated Store.

use crate::decode_import::ImportKind;
use crate::decode_init_expr::InitExpr;
use crate::func_instance::FuncInstance;
use crate::global::GlobalInstance;
use crate::instruction::parse_instructions;
use crate::memory::Memory;
use crate::module::Module;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::table::Table;
use crate::trap::Trap;
use crate::values::Value;

/// Evaluate a constant init expression, returning the resulting Value.
/// `globals` contains already-instantiated globals (for GlobalGet).
fn eval_init_expr(expr: &InitExpr, globals: &[GlobalInstance]) -> Value {
    match expr {
        InitExpr::I32Const(v) => Value::I32(*v),
        InitExpr::I64Const(v) => Value::I64(*v),
        InitExpr::F32Const(v) => Value::F32(*v),
        InitExpr::F64Const(v) => Value::F64(*v),
        InitExpr::GlobalGet(idx) => {
            globals
                .get(*idx as usize)
                .map(|g| g.get())
                .unwrap_or(Value::I32(0))
        }
    }
}

/// Extract an i32 from a Value, or return a trap.
fn value_to_i32(v: &Value) -> Result<i32, Trap> {
    match v {
        Value::I32(n) => Ok(*n),
        _ => Err(Trap::Other("expected i32 in init expression".into())),
    }
}

/// Instantiate a decoded Module, populating the given Store and returning a ModuleInstance.
/// `module_idx` identifies this module in the store. `imports` provides pre-resolved
/// function addresses (one per function import in `module.imports`, in order).
pub fn instantiate(
    module: &Module,
    store: &mut Store,
    module_idx: u32,
    imports: &[u32],
) -> Result<ModuleInstance, Trap> {
    let mut instance = ModuleInstance::new(module.types.clone());

    // 0. Resolve function imports — they come before local functions in func_addrs.
    let mut import_iter = imports.iter();
    for imp in &module.imports {
        match &imp.kind {
            ImportKind::Function(_type_idx) => {
                let &addr = import_iter.next().ok_or_else(|| {
                    Trap::Other("not enough import values for function imports".into())
                })?;
                instance.add_func_addr(addr);
            }
            _ => {
                // Table / Memory / Global imports: skip for now.
            }
        }
    }

    // 1. Memories
    for mem_type in &module.memories {
        let mem = Memory::new(mem_type.limits.min, mem_type.limits.max);
        let addr = store.add_memory(mem);
        instance.add_memory_addr(addr);
    }

    // 2. Tables
    for tbl_type in &module.tables {
        let tbl = Table::new(tbl_type.limits.min, tbl_type.limits.max);
        let addr = store.add_table(tbl);
        instance.add_table_addr(addr);
    }

    // 3. Globals
    for entry in &module.globals {
        let val = eval_init_expr(&entry.init, &store.globals);
        let gi = GlobalInstance::new(val, entry.global_type.mutable_);
        let addr = store.add_global(gi);
        instance.add_global_addr(addr);
    }

    // 4. Functions (locally-defined, after imported functions)
    for (i, body) in module.code.iter().enumerate() {
        let type_idx = module.functions.get(i).copied().unwrap_or(0);
        let code = parse_instructions(&body.code)
            .map_err(|e| Trap::Other(format!("failed to parse function body {}: {:?}", i, e)))?;
        let mut locals = Vec::new();
        for entry in &body.locals {
            for _ in 0..entry.count {
                locals.push(entry.value_type);
            }
        }
        let func = FuncInstance::Local {
            type_idx,
            module_idx,
            code,
            locals,
        };
        let addr = store.add_func(func);
        instance.add_func_addr(addr);
    }

    // 5. Exports
    for exp in &module.exports {
        instance.add_export(exp.name.clone(), exp.kind, exp.index);
    }

    // 6. Data segments — write bytes into the correct memory
    for seg in &module.data {
        let offset_val = eval_init_expr(&seg.offset, &store.globals);
        let offset = value_to_i32(&offset_val)? as u32;
        let mem = store
            .memory_mut(seg.memory_index)
            .ok_or(Trap::UndefinedMemory)?;
        mem.write_bytes(offset, &seg.data)?;
    }

    // 7. Element segments — set function addresses in the correct table
    for seg in &module.elements {
        let offset_val = eval_init_expr(&seg.offset, &store.globals);
        let offset = value_to_i32(&offset_val)? as u32;
        for (j, &func_idx) in seg.func_indices.iter().enumerate() {
            let func_addr = instance.func_addr(func_idx)
                .ok_or_else(|| Trap::Other("element segment references undefined function".into()))?;
            let tbl = store
                .table_mut(seg.table_index)
                .ok_or(Trap::UndefinedElement)?;
            tbl.set(offset + j as u32, Some(func_addr))?;
        }
    }

    // 8. Start function
    if let Some(start) = module.start {
        instance.set_start(start);
    }

    Ok(instance)
}
