//! Module instantiation — turns a decoded Module into a live ModuleInstance + Store.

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

/// Evaluate a constant init expression into a runtime Value.
pub fn eval_init_expr(expr: &InitExpr, globals: &[GlobalInstance]) -> Value {
    match expr {
        InitExpr::I32Const(v) => Value::I32(*v),
        InitExpr::I64Const(v) => Value::I64(*v),
        InitExpr::F32Const(v) => Value::F32(*v),
        InitExpr::F64Const(v) => Value::F64(*v),
        InitExpr::GlobalGet(idx) => globals[*idx as usize].get(),
    }
}

/// Instantiate a decoded Module, populating the Store with runtime instances
/// and returning the resulting ModuleInstance.
///
/// `imports` is a slice of Store function addresses, one per function import
/// in `module.imports` (in order, skipping non-function imports).
pub fn instantiate(
    module: &Module,
    store: &mut Store,
    module_idx: u32,
    imports: &[u32],
) -> Result<ModuleInstance, Trap> {
    let mut instance = ModuleInstance::new(module.types.clone());

    // 0. Resolve function imports — these come before locally-defined funcs.
    let mut import_cursor: usize = 0;
    for entry in &module.imports {
        match &entry.kind {
            ImportKind::Function(_type_idx) => {
                if import_cursor >= imports.len() {
                    return Err(Trap::Other("not enough import values for function imports".into()));
                }
                let func_addr = imports[import_cursor];
                import_cursor += 1;
                instance.add_func_addr(func_addr);
            }
            _ => {
                // Table / Memory / Global imports not yet supported.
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

    // 3. Globals — evaluate each init expr against already-added globals
    for entry in &module.globals {
        let value = eval_init_expr(&entry.init, &store.globals);
        let gi = GlobalInstance::new(value, entry.global_type.mutable_);
        let addr = store.add_global(gi);
        instance.add_global_addr(addr);
    }

    // 4. Functions — pair each code body with the matching type index
    //    Local functions come after imported functions in func_addrs.
    for (i, body) in module.code.iter().enumerate() {
        let type_idx = module.functions[i];
        let code = parse_instructions(&body.code)
            .map_err(|e| Trap::Other(format!("instruction decode error: {}", e)))?;
        // Expand local declarations into a flat list of ValueTypes.
        let mut local_types = Vec::new();
        for entry in &body.locals {
            for _ in 0..entry.count {
                local_types.push(entry.value_type);
            }
        }
        let func = FuncInstance::Local {
            type_idx,
            module_idx,
            code,
            locals: local_types,
        };
        let addr = store.add_func(func);
        instance.add_func_addr(addr);
    }

    // 5. Exports
    for export in &module.exports {
        instance.add_export(export.name.clone(), export.kind, export.index);
    }

    // 6. Data segments — write bytes into the correct memory
    for seg in &module.data {
        let offset = match eval_init_expr(&seg.offset, &store.globals) {
            Value::I32(v) => v as u32,
            _ => return Err(Trap::Other("data segment offset must be i32".into())),
        };
        let mem_addr = instance
            .memory_addr(seg.memory_index)
            .ok_or(Trap::UndefinedMemory)?;
        let mem = store.memory_mut(mem_addr).ok_or(Trap::UndefinedMemory)?;
        mem.write_bytes(offset, &seg.data)?;
    }

    // 7. Element segments — set function indices in the correct table
    for seg in &module.elements {
        let offset = match eval_init_expr(&seg.offset, &store.globals) {
            Value::I32(v) => v as u32,
            _ => return Err(Trap::Other("element segment offset must be i32".into())),
        };
        let tbl_addr = instance
            .table_addr(seg.table_index)
            .ok_or(Trap::UndefinedElement)?;
        let tbl = store.table_mut(tbl_addr).ok_or(Trap::UndefinedElement)?;
        for (j, &func_idx) in seg.func_indices.iter().enumerate() {
            tbl.set(offset + j as u32, Some(func_idx))?;
        }
    }

    // 8. Start function
    if let Some(start_idx) = module.start {
        instance.set_start(start_idx);
    }

    Ok(instance)
}
