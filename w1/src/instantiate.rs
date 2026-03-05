/// Instantiation: turns a decoded Module into a live ModuleInstance + populated Store.

use crate::decode_import::ImportKind;
use crate::decode_init_expr::InitExpr;
use crate::func_instance::FuncInstance;
use crate::global::GlobalInstance;
pub use crate::import_value::ImportValue;
use crate::instruction::parse_instructions;
use crate::memory::Memory;
use crate::module::Module;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::table::Table;
use crate::trap::Trap;
use crate::values::Value;

/// Evaluate a constant initializer expression to produce a runtime Value.
pub fn eval_init_expr(expr: &InitExpr, globals: &[GlobalInstance]) -> Value {
    match expr {
        InitExpr::I32Const(v) => Value::I32(*v),
        InitExpr::I64Const(v) => Value::I64(*v),
        InitExpr::F32Const(v) => Value::F32(*v),
        InitExpr::F64Const(v) => Value::F64(*v),
        InitExpr::GlobalGet(idx) => globals[*idx as usize].get(),
    }
}

/// Instantiate a decoded module, populating the store and returning a ModuleInstance.
/// `imports` provides pre-resolved store addresses for each import entry, in order.
pub fn instantiate(
    module: &Module,
    store: &mut Store,
    module_idx: u32,
    imports: &[ImportValue],
) -> Result<ModuleInstance, Trap> {
    let mut instance = ModuleInstance::new(module.types.clone());

    // 0. Resolve imports — add imported addrs before locally-defined ones
    for (i, entry) in module.imports.iter().enumerate() {
        let iv = imports.get(i).ok_or_else(|| {
            Trap::Other("not enough import values".into())
        })?;
        match (&entry.kind, iv) {
            (ImportKind::Function(_), ImportValue::Function(addr)) => {
                instance.add_func_addr(*addr);
            }
            (ImportKind::Table(_), ImportValue::Table(addr)) => {
                instance.add_table_addr(*addr);
            }
            (ImportKind::Memory(_), ImportValue::Memory(addr)) => {
                instance.add_memory_addr(*addr);
            }
            (ImportKind::Global(_), ImportValue::Global(addr)) => {
                instance.add_global_addr(*addr);
            }
            _ => {
                return Err(Trap::Other("import kind mismatch".into()));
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

    // 3. Globals — evaluate init exprs using previously added globals
    for global_entry in &module.globals {
        let val = eval_init_expr(&global_entry.init, &store.globals);
        let gi = GlobalInstance::new(val, global_entry.global_type.mutable_);
        let addr = store.add_global(gi);
        instance.add_global_addr(addr);
    }

    // 4. Functions — create FuncInstance::Local for each, add to store
    for (i, body) in module.code.iter().enumerate() {
        let type_idx = module.functions[i];
        let code = if let Some(ref instrs) = body.parsed_instructions {
            instrs.clone()
        } else {
            parse_instructions(&body.code)
                .map_err(|e| Trap::Other(format!("instruction decode error: {:?}", e)))?
        };
        let locals: Vec<(u32, crate::types::ValueType)> = body
            .locals
            .iter()
            .map(|le| (le.count, le.value_type))
            .collect();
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
    for export in &module.exports {
        instance.add_export(export.name.clone(), export.kind, export.index);
    }

    // 6. Data segments — write bytes into the correct memory
    for seg in &module.data {
        let offset = eval_init_expr(&seg.offset, &store.globals);
        let offset_val = match offset {
            Value::I32(v) => v as u32,
            _ => return Err(Trap::Other("data segment offset must be i32".into())),
        };
        let mem_addr = instance
            .memory_addr(seg.memory_index)
            .ok_or(Trap::UndefinedMemory)?;
        let mem = store
            .memory_mut(mem_addr)
            .ok_or(Trap::UndefinedMemory)?;
        mem.write_bytes(offset_val, &seg.data)?;
    }

    // 7. Element segments — set function indices in the correct table
    for seg in &module.elements {
        let offset = eval_init_expr(&seg.offset, &store.globals);
        let offset_val = match offset {
            Value::I32(v) => v as u32,
            _ => return Err(Trap::Other("element segment offset must be i32".into())),
        };
        let tbl_addr = instance
            .table_addr(seg.table_index)
            .ok_or(Trap::UndefinedElement)?;
        let tbl = store
            .table_mut(tbl_addr)
            .ok_or(Trap::UndefinedElement)?;
        for (j, &func_idx) in seg.func_indices.iter().enumerate() {
            let addr = instance.func_addr(func_idx).ok_or(Trap::UndefinedElement)?;
            tbl.set(offset_val + j as u32, Some(addr))?;
        }
    }

    // 8. Start function
    if let Some(start_idx) = module.start {
        instance.set_start(start_idx);
    }

    Ok(instance)
}
