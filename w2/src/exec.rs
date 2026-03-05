//! Core execution engine for the WebAssembly interpreter.

use crate::exec_i32;
use crate::exec_i64;
use crate::exec_f32;
use crate::exec_f64;
use crate::exec_conv;
use crate::exec_mem;
use crate::func_instance::FuncInstance;
use crate::instruction::Instruction;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

/// A single activation frame on the call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
}

/// The virtual machine that drives WebAssembly execution.
#[derive(Debug)]
pub struct Vm {
    pub stack: Vec<Value>,
    pub frames: Vec<Frame>,
    pub store: Store,
    pub modules: Vec<ModuleInstance>,
}

impl Vm {
    /// Create a new VM with the given store and module instances.
    pub fn new(store: Store, modules: Vec<ModuleInstance>) -> Self {
        Self {
            stack: Vec::new(),
            frames: Vec::new(),
            store,
            modules,
        }
    }

    /// Invoke a function by its store address, passing the given arguments.
    /// Returns the result values or a trap.
    pub fn invoke(&mut self, func_addr: u32, args: Vec<Value>) -> Result<Vec<Value>, Trap> {
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other(format!("undefined function address {}", func_addr)))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
            } => {
                // Look up the function signature to determine return arity and local types.
                let func_type = self.modules[module_idx as usize]
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone();

                let return_arity = func_type.results.len();

                // Build locals: first the parameters, then zero-initialized locals.
                // The code body's local declarations have already been expanded
                // during instantiation, so any extra locals beyond params are
                // derived from the original FunctionBody.locals entries. For now,
                // we start with just the arguments — the instruction decoding step
                // does not carry local declarations, so the caller is responsible
                // for supplying all required args.
                let mut locals = args;

                // Zero-pad to account for declared locals. We need to inspect
                // the original code body's local entries which are not stored in
                // FuncInstance. For this skeleton we rely on the caller providing
                // the right number of args.  Additional locals will be added in
                // a future iteration.

                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                };
                self.frames.push(frame);

                self.execute_frame()?;

                // Collect return values from the stack.
                let mut results = Vec::with_capacity(return_arity);
                for _ in 0..return_arity {
                    results.push(
                        self.stack
                            .pop()
                            .ok_or_else(|| Trap::Other("stack underflow".into()))?,
                    );
                }
                results.reverse();
                Ok(results)
            }
            FuncInstance::Host { name, .. } => {
                Err(Trap::Other(format!("host function '{}' not implemented", name)))
            }
        }
    }

    /// Execute the current top-most frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        loop {
            let frame = self
                .frames
                .last()
                .ok_or_else(|| Trap::Other("no active frame".into()))?;

            if frame.pc >= frame.instructions.len() {
                // Fell off the end of the instruction stream — implicit return.
                self.frames.pop();
                return Ok(());
            }

            // Clone the instruction to avoid borrow issues with &mut self.
            let instr = frame.instructions[frame.pc].clone();

            // Advance the PC (we need mutable access to the frame).
            self.frames.last_mut().unwrap().pc += 1;

            match instr {
                Instruction::Nop => {}

                Instruction::Unreachable => {
                    return Err(Trap::Unreachable);
                }

                Instruction::I32Const(v) => self.stack.push(Value::I32(v)),
                Instruction::I64Const(v) => self.stack.push(Value::I64(v)),
                Instruction::F32Const(v) => self.stack.push(Value::F32(v)),
                Instruction::F64Const(v) => self.stack.push(Value::F64(v)),

                Instruction::Drop => {
                    self.stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on drop".into()))?;
                }

                Instruction::Select => {
                    let c = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
                    let val2 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
                    let val1 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select".into()))?;
                    let cond = match c {
                        Value::I32(v) => v != 0,
                        _ => return Err(Trap::Other("select condition must be i32".into())),
                    };
                    self.stack.push(if cond { val1 } else { val2 });
                }

                Instruction::Return => {
                    self.frames.pop();
                    return Ok(());
                }

                Instruction::End => {
                    let frame = self.frames.last().unwrap();
                    if frame.pc >= frame.instructions.len() {
                        self.frames.pop();
                        return Ok(());
                    }
                    // Otherwise End marks the close of a block — for now, just continue.
                }

                Instruction::GetLocal(idx) => {
                    let frame = self.frames.last().unwrap();
                    let val = frame
                        .locals
                        .get(idx as usize)
                        .ok_or_else(|| Trap::Other("local index out of bounds".into()))?
                        .clone();
                    self.stack.push(val);
                }

                Instruction::SetLocal(idx) => {
                    let val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on set_local".into()))?;
                    let frame = self.frames.last_mut().unwrap();
                    if (idx as usize) >= frame.locals.len() {
                        return Err(Trap::Other("local index out of bounds".into()));
                    }
                    frame.locals[idx as usize] = val;
                }

                Instruction::TeeLocal(idx) => {
                    let val = self
                        .stack
                        .last()
                        .ok_or_else(|| Trap::Other("stack underflow on tee_local".into()))?
                        .clone();
                    let frame = self.frames.last_mut().unwrap();
                    if (idx as usize) >= frame.locals.len() {
                        return Err(Trap::Other("local index out of bounds".into()));
                    }
                    frame.locals[idx as usize] = val;
                }

                // ---- Global access ----
                Instruction::GetGlobal(idx) => {
                    let frame = self.frames.last().unwrap();
                    let module = &self.modules[frame.module_idx as usize];
                    let addr = module.global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    let val = self.store.global(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
                        .get();
                    self.stack.push(val);
                }

                Instruction::SetGlobal(idx) => {
                    let val = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on set_global".into()))?;
                    let frame = self.frames.last().unwrap();
                    let module = &self.modules[frame.module_idx as usize];
                    let addr = module.global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    self.store.global_mut(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
                        .set(val)?;
                }

                // ---- i32 comparison ----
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

                // ---- i32 arithmetic ----
                Instruction::I32Clz => exec_i32::i32_clz(&mut self.stack)?,
                Instruction::I32Ctz => exec_i32::i32_ctz(&mut self.stack)?,
                Instruction::I32Popcnt => exec_i32::i32_popcnt(&mut self.stack)?,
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

                // ---- i64 comparison ----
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

                // ---- i64 arithmetic ----
                Instruction::I64Clz => exec_i64::i64_clz(&mut self.stack)?,
                Instruction::I64Ctz => exec_i64::i64_ctz(&mut self.stack)?,
                Instruction::I64Popcnt => exec_i64::i64_popcnt(&mut self.stack)?,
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

                // ---- f32 comparison ----
                Instruction::F32Eq
                | Instruction::F32Ne
                | Instruction::F32Lt
                | Instruction::F32Gt
                | Instruction::F32Le
                | Instruction::F32Ge
                // ---- f32 arithmetic ----
                | Instruction::F32Abs
                | Instruction::F32Neg
                | Instruction::F32Ceil
                | Instruction::F32Floor
                | Instruction::F32Trunc
                | Instruction::F32Nearest
                | Instruction::F32Sqrt
                | Instruction::F32Add
                | Instruction::F32Sub
                | Instruction::F32Mul
                | Instruction::F32Div
                | Instruction::F32Min
                | Instruction::F32Max
                | Instruction::F32Copysign => exec_f32::exec_f32(&mut self.stack, &instr)?,

                // ---- f64 comparison ----
                Instruction::F64Eq
                | Instruction::F64Ne
                | Instruction::F64Lt
                | Instruction::F64Gt
                | Instruction::F64Le
                | Instruction::F64Ge
                // ---- f64 arithmetic ----
                | Instruction::F64Abs
                | Instruction::F64Neg
                | Instruction::F64Ceil
                | Instruction::F64Floor
                | Instruction::F64Trunc
                | Instruction::F64Nearest
                | Instruction::F64Sqrt
                | Instruction::F64Add
                | Instruction::F64Sub
                | Instruction::F64Mul
                | Instruction::F64Div
                | Instruction::F64Min
                | Instruction::F64Max
                | Instruction::F64Copysign => exec_f64::exec_f64(&mut self.stack, &instr)?,

                // ---- conversions / reinterpretations ----
                Instruction::I32WrapI64
                | Instruction::I32TruncSF32
                | Instruction::I32TruncUF32
                | Instruction::I32TruncSF64
                | Instruction::I32TruncUF64
                | Instruction::I64ExtendSI32
                | Instruction::I64ExtendUI32
                | Instruction::I64TruncSF32
                | Instruction::I64TruncUF32
                | Instruction::I64TruncSF64
                | Instruction::I64TruncUF64
                | Instruction::F32ConvertSI32
                | Instruction::F32ConvertUI32
                | Instruction::F32ConvertSI64
                | Instruction::F32ConvertUI64
                | Instruction::F32DemoteF64
                | Instruction::F64ConvertSI32
                | Instruction::F64ConvertUI32
                | Instruction::F64ConvertSI64
                | Instruction::F64ConvertUI64
                | Instruction::F64PromoteF32
                | Instruction::I32ReinterpretF32
                | Instruction::I64ReinterpretF64
                | Instruction::F32ReinterpretI32
                | Instruction::F64ReinterpretI64 => exec_conv::exec_conv(&mut self.stack, &instr)?,

                // ---- Memory load/store/size/grow ----
                Instruction::I32Load(_) | Instruction::I64Load(_)
                | Instruction::F32Load(_) | Instruction::F64Load(_)
                | Instruction::I32Load8S(_) | Instruction::I32Load8U(_)
                | Instruction::I32Load16S(_) | Instruction::I32Load16U(_)
                | Instruction::I64Load8S(_) | Instruction::I64Load8U(_)
                | Instruction::I64Load16S(_) | Instruction::I64Load16U(_)
                | Instruction::I64Load32S(_) | Instruction::I64Load32U(_)
                | Instruction::I32Store(_) | Instruction::I64Store(_)
                | Instruction::F32Store(_) | Instruction::F64Store(_)
                | Instruction::I32Store8(_) | Instruction::I32Store16(_)
                | Instruction::I64Store8(_) | Instruction::I64Store16(_)
                | Instruction::I64Store32(_)
                | Instruction::CurrentMemory | Instruction::GrowMemory
                => exec_mem::exec_mem(self, &instr)?,

                _ => {
                    return Err(Trap::Other("unimplemented instruction".into()));
                }
            }
        }
    }
}
