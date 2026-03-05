/// Core interpreter execution engine.

use crate::exec_i32;
use crate::exec_i64;
use crate::exec_f32;
use crate::exec_f64;
use crate::exec_conv;
use crate::exec_mem;
use crate::exec_control;
use crate::func_instance::FuncInstance;
use crate::instruction::Instruction;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

// Re-export control-flow types so the public API stays the same.
pub use crate::exec_control::{BranchTargets, Label, LabelKind, compute_branch_targets};

/// Type alias for a host function callback.
pub type HostFunc = dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>;

/// A single call frame on the VM call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
    pub labels: Vec<Label>,
    pub branch_targets: BranchTargets,
}

/// The virtual machine state: operand stack, call frames, store, and module instances.
pub struct Vm {
    pub stack: Vec<Value>,
    pub frames: Vec<Frame>,
    pub store: Store,
    pub modules: Vec<ModuleInstance>,
    host_funcs: Vec<Box<HostFunc>>,
}

impl std::fmt::Debug for Vm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vm")
            .field("stack", &self.stack)
            .field("frames", &self.frames)
            .field("store", &self.store)
            .field("modules", &self.modules)
            .field("host_funcs", &format_args!("[{} host fns]", self.host_funcs.len()))
            .finish()
    }
}

impl Vm {
    /// Create a new VM with the given store and module instances.
    pub fn new(store: Store, modules: Vec<ModuleInstance>) -> Self {
        Vm {
            stack: Vec::new(),
            frames: Vec::new(),
            store,
            modules,
            host_funcs: Vec::new(),
        }
    }

    /// Return an immutable reference to the store.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Register a host function callback. Returns the index that should be
    /// stored in `FuncInstance::Host::host_index`.
    pub fn register_host_func(
        &mut self,
        func: Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>,
    ) -> u32 {
        let idx = self.host_funcs.len() as u32;
        self.host_funcs.push(func);
        idx
    }

    /// Invoke a function by its store address, passing the given arguments.
    /// Returns the result values or a trap.
    pub fn invoke(&mut self, func_addr: u32, args: Vec<Value>) -> Result<Vec<Value>, Trap> {
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
                locals: declared_locals,
            } => {
                // Look up the function type to determine return arity and local types.
                let mod_inst = self
                    .modules
                    .get(module_idx as usize)
                    .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                let func_type = mod_inst
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("type index out of bounds".into()))?;

                let return_arity = func_type.results.len();

                // Build locals: args first, then zero-initialized declared locals.
                let mut locals = args;
                for vt in &declared_locals {
                    locals.push(Value::default_for(*vt));
                }

                if self.frames.len() >= 64 {
                    return Err(Trap::CallStackExhausted);
                }

                let branch_targets = compute_branch_targets(&code);
                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                    branch_targets,
                };
                self.frames.push(frame);

                self.execute_frame()?;

                // Collect return values from the operand stack.
                let mut results = Vec::with_capacity(return_arity);
                for _ in 0..return_arity {
                    let val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on return".into()))?;
                    results.push(val);
                }
                results.reverse();
                Ok(results)
            }
            FuncInstance::Host { type_idx, name, host_index } => {
                // Look up the host callback by index.
                let callback = self
                    .host_funcs
                    .get(host_index as usize)
                    .ok_or_else(|| Trap::Other(format!(
                        "host function '{}' (index {}) not registered", name, host_index
                    )))?;

                // Determine parameter count from the function type.
                // Use module 0 as fallback for host type resolution.
                let mod_idx = self.frames.last().map(|f| f.module_idx as usize).unwrap_or(0);
                let func_type = self
                    .modules
                    .get(mod_idx)
                    .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
                    .clone();

                let param_count = func_type.params.len();
                let return_arity = func_type.results.len();

                // Pop arguments from the stack.
                let mut host_args = Vec::with_capacity(param_count);
                for _ in 0..param_count {
                    host_args.push(
                        self.stack
                            .pop()
                            .ok_or_else(|| Trap::Other("stack underflow on host call".into()))?,
                    );
                }
                host_args.reverse();

                // Invoke the host callback (no &mut self borrow conflict).
                let results = callback(&host_args)?;

                if results.len() != return_arity {
                    return Err(Trap::Other(format!(
                        "host function '{}' returned {} values, expected {}",
                        name, results.len(), return_arity
                    )));
                }

                Ok(results)
            }
        }
    }

    /// Execute the current top frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        loop {
            let frame_idx = self.frames.len() - 1;
            let frame = &self.frames[frame_idx];
            let pc = frame.pc;

            // If we've run past the end of instructions, return from frame.
            if pc >= frame.instructions.len() {
                self.frames.pop();
                return Ok(());
            }

            let instr = frame.instructions[pc].clone();

            // Advance PC before executing (so branches can override it).
            self.frames[frame_idx].pc = pc + 1;

            match instr {
                Instruction::Nop => {}

                Instruction::Unreachable => {
                    return Err(Trap::Unreachable);
                }

                // ── Control flow ────────────────────────────────────

                Instruction::Block(bt) => {
                    exec_control::exec_block(&self.stack, &mut self.frames[frame_idx], bt, pc)?;
                }

                Instruction::Loop(bt) => {
                    exec_control::exec_loop(&self.stack, &mut self.frames[frame_idx], bt, pc)?;
                }

                Instruction::If(bt) => {
                    exec_control::exec_if(&mut self.stack, &mut self.frames[frame_idx], bt, pc)?;
                }

                Instruction::Else => {
                    exec_control::exec_else(&mut self.stack, &mut self.frames[frame_idx])?;
                }

                Instruction::Br(label_idx) => {
                    exec_control::exec_br(&mut self.stack, &mut self.frames[frame_idx], label_idx)?;
                }

                Instruction::BrIf(label_idx) => {
                    exec_control::exec_br_if(&mut self.stack, &mut self.frames[frame_idx], label_idx)?;
                }

                Instruction::BrTable { ref targets, default } => {
                    exec_control::exec_br_table(&mut self.stack, &mut self.frames[frame_idx], targets, default)?;
                }

                Instruction::Call(func_idx) => {
                    let mod_idx = self.frames[frame_idx].module_idx;
                    let mod_inst = self
                        .modules
                        .get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                    let func_addr = mod_inst
                        .func_addr(func_idx)
                        .ok_or_else(|| Trap::Other("function index out of bounds".into()))?;
                    let func = self
                        .store
                        .func(func_addr)
                        .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
                        .clone();
                    let type_idx = func.type_index();
                    let func_type = self
                        .modules
                        .get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
                        .types
                        .get(type_idx as usize)
                        .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
                        .clone();
                    let param_count = func_type.params.len();
                    let mut args = Vec::with_capacity(param_count);
                    for _ in 0..param_count {
                        args.push(
                            self.stack
                                .pop()
                                .ok_or_else(|| Trap::Other("stack underflow on call".into()))?,
                        );
                    }
                    args.reverse();
                    let results = self.invoke(func_addr, args)?;
                    self.stack.extend(results);
                }

                Instruction::CallIndirect(type_idx) => {
                    let idx_val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on call_indirect".into()))?;
                    let elem_idx = match idx_val {
                        Value::I32(n) => n as u32,
                        _ => return Err(Trap::Other("call_indirect index must be i32".into())),
                    };
                    let mod_idx = self.frames[frame_idx].module_idx;
                    let mod_inst = self
                        .modules
                        .get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                    let table_addr = mod_inst
                        .table_addr(0)
                        .ok_or_else(|| Trap::Other("table 0 not found".into()))?;
                    let func_addr = self
                        .store
                        .table(table_addr)
                        .ok_or(Trap::UndefinedElement)?
                        .get(elem_idx)?
                        .ok_or(Trap::UninitializedElement)?;
                    let func = self
                        .store
                        .func(func_addr)
                        .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
                        .clone();
                    // Validate type: compare expected vs actual function type structurally.
                    let expected_type = self
                        .modules
                        .get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
                        .types
                        .get(type_idx as usize)
                        .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
                        .clone();
                    // Get actual type from the function's owning module.
                    let actual_mod_idx = match &func {
                        FuncInstance::Local { module_idx, .. } => *module_idx,
                        FuncInstance::Host { .. } => mod_idx,
                    };
                    let actual_type_idx = func.type_index();
                    let actual_type = self
                        .modules
                        .get(actual_mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
                        .types
                        .get(actual_type_idx as usize)
                        .ok_or_else(|| Trap::Other("type index out of bounds".into()))?
                        .clone();
                    if expected_type != actual_type {
                        return Err(Trap::IndirectCallTypeMismatch);
                    }
                    let param_count = expected_type.params.len();
                    let mut args = Vec::with_capacity(param_count);
                    for _ in 0..param_count {
                        args.push(
                            self.stack.pop().ok_or_else(|| {
                                Trap::Other("stack underflow on call_indirect".into())
                            })?,
                        );
                    }
                    args.reverse();
                    let results = self.invoke(func_addr, args)?;
                    self.stack.extend(results);
                }

                Instruction::I32Const(v) => {
                    self.stack.push(Value::I32(v));
                }
                Instruction::I64Const(v) => {
                    self.stack.push(Value::I64(v));
                }
                Instruction::F32Const(v) => {
                    self.stack.push(Value::F32(v));
                }
                Instruction::F64Const(v) => {
                    self.stack.push(Value::F64(v));
                }

                Instruction::Drop => {
                    self.stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on drop".into()))?;
                }

                Instruction::Select => {
                    let c = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select (c)".into()))?;
                    let val2 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select (val2)".into()))?;
                    let val1 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select (val1)".into()))?;
                    let cond = match c {
                        Value::I32(n) => n != 0,
                        _ => return Err(Trap::Other("select condition must be i32".into())),
                    };
                    self.stack.push(if cond { val1 } else { val2 });
                }

                Instruction::Return => {
                    self.frames.pop();
                    return Ok(());
                }

                Instruction::End => {
                    if exec_control::exec_end(&mut self.stack, &mut self.frames[frame_idx])? {
                        self.frames.pop();
                        return Ok(());
                    }
                }

                Instruction::GetLocal(idx) => {
                    let val = self.frames[frame_idx]
                        .locals
                        .get(idx as usize)
                        .cloned()
                        .ok_or_else(|| Trap::Other("local index out of bounds".into()))?;
                    self.stack.push(val);
                }

                Instruction::SetLocal(idx) => {
                    let val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on set_local".into()))?;
                    let frame = &mut self.frames[frame_idx];
                    if (idx as usize) >= frame.locals.len() {
                        return Err(Trap::Other("local index out of bounds".into()));
                    }
                    frame.locals[idx as usize] = val;
                }

                Instruction::TeeLocal(idx) => {
                    let val = self
                        .stack
                        .last()
                        .cloned()
                        .ok_or_else(|| Trap::Other("stack underflow on tee_local".into()))?;
                    let frame = &mut self.frames[frame_idx];
                    if (idx as usize) >= frame.locals.len() {
                        return Err(Trap::Other("local index out of bounds".into()));
                    }
                    frame.locals[idx as usize] = val;
                }

                Instruction::GetGlobal(idx) => {
                    let mod_idx = self.frames[frame_idx].module_idx;
                    let mod_inst = self.modules.get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                    let addr = mod_inst.global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    let g = self.store.global(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?;
                    self.stack.push(g.get());
                }

                Instruction::SetGlobal(idx) => {
                    let val = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on set_global".into()))?;
                    let mod_idx = self.frames[frame_idx].module_idx;
                    let mod_inst = self.modules.get(mod_idx as usize)
                        .ok_or_else(|| Trap::Other("module index out of bounds".into()))?;
                    let addr = mod_inst.global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    let g = self.store.global_mut(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?;
                    g.set(val)?;
                }

                // i32 comparison
                Instruction::I32Eqz => exec_i32::i32_eqz(&mut self.stack)?,
                Instruction::I32Eq => exec_i32::i32_eq(&mut self.stack)?,
                Instruction::I32Ne => exec_i32::i32_ne(&mut self.stack)?,
                Instruction::I32LtS => exec_i32::i32_lt_s(&mut self.stack)?,
                Instruction::I32LtU => exec_i32::i32_lt_u(&mut self.stack)?,
                Instruction::I32GtS => exec_i32::i32_gt_s(&mut self.stack)?,
                Instruction::I32GtU => exec_i32::i32_gt_u(&mut self.stack)?,
                Instruction::I32LeS => exec_i32::i32_le_s(&mut self.stack)?,
                Instruction::I32LeU => exec_i32::i32_le_u(&mut self.stack)?,
                Instruction::I32GeS => exec_i32::i32_ge_s(&mut self.stack)?,
                Instruction::I32GeU => exec_i32::i32_ge_u(&mut self.stack)?,

                // i32 unary arithmetic
                Instruction::I32Clz => exec_i32::i32_clz(&mut self.stack)?,
                Instruction::I32Ctz => exec_i32::i32_ctz(&mut self.stack)?,
                Instruction::I32Popcnt => exec_i32::i32_popcnt(&mut self.stack)?,

                // i32 binary arithmetic
                Instruction::I32Add => exec_i32::i32_add(&mut self.stack)?,
                Instruction::I32Sub => exec_i32::i32_sub(&mut self.stack)?,
                Instruction::I32Mul => exec_i32::i32_mul(&mut self.stack)?,
                Instruction::I32DivS => exec_i32::i32_div_s(&mut self.stack)?,
                Instruction::I32DivU => exec_i32::i32_div_u(&mut self.stack)?,
                Instruction::I32RemS => exec_i32::i32_rem_s(&mut self.stack)?,
                Instruction::I32RemU => exec_i32::i32_rem_u(&mut self.stack)?,
                Instruction::I32And => exec_i32::i32_and(&mut self.stack)?,
                Instruction::I32Or => exec_i32::i32_or(&mut self.stack)?,
                Instruction::I32Xor => exec_i32::i32_xor(&mut self.stack)?,
                Instruction::I32Shl => exec_i32::i32_shl(&mut self.stack)?,
                Instruction::I32ShrS => exec_i32::i32_shr_s(&mut self.stack)?,
                Instruction::I32ShrU => exec_i32::i32_shr_u(&mut self.stack)?,
                Instruction::I32Rotl => exec_i32::i32_rotl(&mut self.stack)?,
                Instruction::I32Rotr => exec_i32::i32_rotr(&mut self.stack)?,

                // i64 comparison
                Instruction::I64Eqz => exec_i64::i64_eqz(&mut self.stack)?,
                Instruction::I64Eq => exec_i64::i64_eq(&mut self.stack)?,
                Instruction::I64Ne => exec_i64::i64_ne(&mut self.stack)?,
                Instruction::I64LtS => exec_i64::i64_lt_s(&mut self.stack)?,
                Instruction::I64LtU => exec_i64::i64_lt_u(&mut self.stack)?,
                Instruction::I64GtS => exec_i64::i64_gt_s(&mut self.stack)?,
                Instruction::I64GtU => exec_i64::i64_gt_u(&mut self.stack)?,
                Instruction::I64LeS => exec_i64::i64_le_s(&mut self.stack)?,
                Instruction::I64LeU => exec_i64::i64_le_u(&mut self.stack)?,
                Instruction::I64GeS => exec_i64::i64_ge_s(&mut self.stack)?,
                Instruction::I64GeU => exec_i64::i64_ge_u(&mut self.stack)?,

                // i64 unary arithmetic
                Instruction::I64Clz => exec_i64::i64_clz(&mut self.stack)?,
                Instruction::I64Ctz => exec_i64::i64_ctz(&mut self.stack)?,
                Instruction::I64Popcnt => exec_i64::i64_popcnt(&mut self.stack)?,

                // i64 binary arithmetic
                Instruction::I64Add => exec_i64::i64_add(&mut self.stack)?,
                Instruction::I64Sub => exec_i64::i64_sub(&mut self.stack)?,
                Instruction::I64Mul => exec_i64::i64_mul(&mut self.stack)?,
                Instruction::I64DivS => exec_i64::i64_div_s(&mut self.stack)?,
                Instruction::I64DivU => exec_i64::i64_div_u(&mut self.stack)?,
                Instruction::I64RemS => exec_i64::i64_rem_s(&mut self.stack)?,
                Instruction::I64RemU => exec_i64::i64_rem_u(&mut self.stack)?,
                Instruction::I64And => exec_i64::i64_and(&mut self.stack)?,
                Instruction::I64Or => exec_i64::i64_or(&mut self.stack)?,
                Instruction::I64Xor => exec_i64::i64_xor(&mut self.stack)?,
                Instruction::I64Shl => exec_i64::i64_shl(&mut self.stack)?,
                Instruction::I64ShrS => exec_i64::i64_shr_s(&mut self.stack)?,
                Instruction::I64ShrU => exec_i64::i64_shr_u(&mut self.stack)?,
                Instruction::I64Rotl => exec_i64::i64_rotl(&mut self.stack)?,
                Instruction::I64Rotr => exec_i64::i64_rotr(&mut self.stack)?,

                // f32 comparison
                Instruction::F32Eq | Instruction::F32Ne |
                Instruction::F32Lt | Instruction::F32Gt |
                Instruction::F32Le | Instruction::F32Ge |
                // f32 unary arithmetic
                Instruction::F32Abs | Instruction::F32Neg |
                Instruction::F32Ceil | Instruction::F32Floor |
                Instruction::F32Trunc | Instruction::F32Nearest |
                Instruction::F32Sqrt |
                // f32 binary arithmetic
                Instruction::F32Add | Instruction::F32Sub |
                Instruction::F32Mul | Instruction::F32Div |
                Instruction::F32Min | Instruction::F32Max |
                Instruction::F32Copysign => {
                    exec_f32::exec_f32(&mut self.stack, &instr)?;
                }

                // f64 comparison
                Instruction::F64Eq | Instruction::F64Ne |
                Instruction::F64Lt | Instruction::F64Gt |
                Instruction::F64Le | Instruction::F64Ge |
                // f64 unary arithmetic
                Instruction::F64Abs | Instruction::F64Neg |
                Instruction::F64Ceil | Instruction::F64Floor |
                Instruction::F64Trunc | Instruction::F64Nearest |
                Instruction::F64Sqrt |
                // f64 binary arithmetic
                Instruction::F64Add | Instruction::F64Sub |
                Instruction::F64Mul | Instruction::F64Div |
                Instruction::F64Min | Instruction::F64Max |
                Instruction::F64Copysign => {
                    exec_f64::exec_f64(&mut self.stack, &instr)?;
                }

                // Memory load/store/size/grow
                Instruction::I32Load(_) | Instruction::I64Load(_) |
                Instruction::F32Load(_) | Instruction::F64Load(_) |
                Instruction::I32Load8S(_) | Instruction::I32Load8U(_) |
                Instruction::I32Load16S(_) | Instruction::I32Load16U(_) |
                Instruction::I64Load8S(_) | Instruction::I64Load8U(_) |
                Instruction::I64Load16S(_) | Instruction::I64Load16U(_) |
                Instruction::I64Load32S(_) | Instruction::I64Load32U(_) |
                Instruction::I32Store(_) | Instruction::I64Store(_) |
                Instruction::F32Store(_) | Instruction::F64Store(_) |
                Instruction::I32Store8(_) | Instruction::I32Store16(_) |
                Instruction::I64Store8(_) | Instruction::I64Store16(_) |
                Instruction::I64Store32(_) |
                Instruction::CurrentMemory | Instruction::GrowMemory => {
                    exec_mem::exec_mem(self, &instr)?;
                }

                // Conversions / reinterpretations
                Instruction::I32WrapI64 | Instruction::I32TruncSF32 |
                Instruction::I32TruncUF32 | Instruction::I32TruncSF64 |
                Instruction::I32TruncUF64 | Instruction::I64ExtendSI32 |
                Instruction::I64ExtendUI32 | Instruction::I64TruncSF32 |
                Instruction::I64TruncUF32 | Instruction::I64TruncSF64 |
                Instruction::I64TruncUF64 | Instruction::F32ConvertSI32 |
                Instruction::F32ConvertUI32 | Instruction::F32ConvertSI64 |
                Instruction::F32ConvertUI64 | Instruction::F32DemoteF64 |
                Instruction::F64ConvertSI32 | Instruction::F64ConvertUI32 |
                Instruction::F64ConvertSI64 | Instruction::F64ConvertUI64 |
                Instruction::F64PromoteF32 | Instruction::I32ReinterpretF32 |
                Instruction::I64ReinterpretF64 | Instruction::F32ReinterpretI32 |
                Instruction::F64ReinterpretI64 => {
                    exec_conv::exec_conv(&mut self.stack, &instr)?;
                }

                _ => {
                    return Err(Trap::Other("unimplemented instruction".into()));
                }
            }
        }
    }

    /// Execute the start function of the given module, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        let start_func = self
            .modules
            .get(module_idx)
            .ok_or_else(|| Trap::Other("module index out of bounds".into()))?
            .start_func;
        if let Some(func_addr) = start_func {
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }
}
