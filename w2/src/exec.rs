//! Core execution engine for the WebAssembly interpreter.

use std::collections::HashMap;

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
use crate::types::BlockType;
use crate::values::Value;

/// The kind of a structured control-flow label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    Block,
    Loop,
    If,
}

/// A label on the control-flow label stack inside a frame.
#[derive(Debug, Clone)]
pub struct Label {
    pub kind: LabelKind,
    pub arity: usize,
    pub stack_height: usize,
    pub continuation: usize,
}

/// Return the result arity of a block type (0 for Empty, 1 for Value).
fn block_type_arity(bt: &BlockType) -> usize {
    match bt {
        BlockType::Empty => 0,
        BlockType::Value(_) => 1,
    }
}

/// Precompute branch-target maps for a sequence of instructions.
///
/// Returns `(end_map, else_map)` where:
/// - `end_map` maps the index of each Block/Loop/If (and Else) to its matching End index.
/// - `else_map` maps the index of each If that has an Else to the Else index.
fn precompute_branch_targets(
    instructions: &[Instruction],
) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
    let mut end_map = HashMap::new();
    let mut else_map = HashMap::new();
    let mut stack: Vec<(usize, Option<usize>)> = Vec::new();

    for (i, instr) in instructions.iter().enumerate() {
        match instr {
            Instruction::Block(_) | Instruction::Loop(_) | Instruction::If(_) => {
                stack.push((i, None));
            }
            Instruction::Else => {
                if let Some((if_idx, _)) = stack.pop() {
                    else_map.insert(if_idx, i);
                    stack.push((i, Some(if_idx)));
                }
            }
            Instruction::End => {
                if let Some((start_idx, maybe_if_idx)) = stack.pop() {
                    end_map.insert(start_idx, i);
                    if let Some(if_idx) = maybe_if_idx {
                        end_map.insert(if_idx, i);
                    }
                }
            }
            _ => {}
        }
    }

    (end_map, else_map)
}

/// A single activation frame on the call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
    pub labels: Vec<Label>,
    pub end_map: HashMap<usize, usize>,
    pub else_map: HashMap<usize, usize>,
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

    /// Return an immutable reference to the store.
    pub fn store(&self) -> &Store {
        &self.store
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
                locals: declared_locals,
            } => {
                // Look up the function signature to determine return arity and local types.
                let func_type = self.modules[module_idx as usize]
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone();

                let return_arity = func_type.results.len();

                // Build locals: first the parameters, then zero-initialized locals.
                let mut locals = args;
                for vt in &declared_locals {
                    locals.push(Value::default_for(*vt));
                }

                let (end_map, else_map) = precompute_branch_targets(&code);
                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                    end_map,
                    else_map,
                };
                if self.frames.len() >= 64 {
                    return Err(Trap::CallStackExhausted);
                }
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
            let instr_pc = frame.pc;
            let instr = frame.instructions[instr_pc].clone();

            // Advance the PC (we need mutable access to the frame).
            self.frames.last_mut().unwrap().pc = instr_pc + 1;

            match instr {
                Instruction::Nop => {}

                Instruction::Unreachable => {
                    return Err(Trap::Unreachable);
                }

                Instruction::Block(bt) => {
                    let arity = block_type_arity(&bt);
                    let frame = self.frames.last().unwrap();
                    let end_idx = *frame.end_map.get(&instr_pc)
                        .ok_or_else(|| Trap::Other("missing branch target for block".into()))?;
                    let label = Label {
                        kind: LabelKind::Block,
                        arity,
                        stack_height: self.stack.len(),
                        continuation: end_idx + 1,
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                }

                Instruction::Loop(bt) => {
                    let arity = block_type_arity(&bt);
                    let label = Label {
                        kind: LabelKind::Loop,
                        arity,
                        stack_height: self.stack.len(),
                        continuation: instr_pc,
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                }

                Instruction::If(bt) => {
                    let cond = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on if".into()))?;
                    let c = match cond {
                        Value::I32(v) => v,
                        _ => return Err(Trap::Other("if condition must be i32".into())),
                    };
                    let arity = block_type_arity(&bt);
                    let frame = self.frames.last().unwrap();
                    let end_idx = *frame.end_map.get(&instr_pc)
                        .ok_or_else(|| Trap::Other("missing branch target for if".into()))?;
                    let else_idx = frame.else_map.get(&instr_pc).copied();
                    let label = Label {
                        kind: LabelKind::If,
                        arity,
                        stack_height: self.stack.len(),
                        continuation: end_idx + 1,
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                    if c == 0 {
                        let target = if let Some(ei) = else_idx {
                            ei + 1
                        } else {
                            end_idx
                        };
                        self.frames.last_mut().unwrap().pc = target;
                    }
                }

                Instruction::Else => {
                    // Reached by falling through the if-body; skip else-body.
                    let frame = self.frames.last().unwrap();
                    let end_idx = *frame.end_map.get(&instr_pc)
                        .ok_or_else(|| Trap::Other("missing branch target for else".into()))?;
                    // Jump to the End instruction which will pop the label.
                    self.frames.last_mut().unwrap().pc = end_idx;
                }

                Instruction::Br(label_idx) => {
                    self.do_branch(label_idx)?;
                }

                Instruction::BrIf(label_idx) => {
                    let cond = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on br_if".into()))?;
                    let c = match cond {
                        Value::I32(v) => v,
                        _ => return Err(Trap::Other("br_if condition must be i32".into())),
                    };
                    if c != 0 {
                        self.do_branch(label_idx)?;
                    }
                }

                Instruction::BrTable { targets, default } => {
                    let idx = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on br_table".into()))?;
                    let i = match idx {
                        Value::I32(v) => v as u32,
                        _ => return Err(Trap::Other("br_table index must be i32".into())),
                    };
                    let depth = if (i as usize) < targets.len() {
                        targets[i as usize]
                    } else {
                        default
                    };
                    self.do_branch(depth)?;
                }

                Instruction::Call(func_idx) => {
                    let frame = self.frames.last().unwrap();
                    let module_idx = frame.module_idx;
                    let func_addr = self.modules[module_idx as usize]
                        .func_addr(func_idx)
                        .ok_or_else(|| Trap::Other("call: undefined function index".into()))?;
                    self.call_function(func_addr)?;
                }

                Instruction::CallIndirect(type_idx) => {
                    let idx_val = self.stack.pop()
                        .ok_or_else(|| Trap::Other("stack underflow on call_indirect".into()))?;
                    let table_idx = match idx_val {
                        Value::I32(v) => v as u32,
                        _ => return Err(Trap::Other("call_indirect index must be i32".into())),
                    };
                    let frame = self.frames.last().unwrap();
                    let module_idx = frame.module_idx;
                    let module = &self.modules[module_idx as usize];
                    // MVP: always table 0
                    let table_addr = module.table_addr(0)
                        .ok_or_else(|| Trap::Other("call_indirect: no table".into()))?;
                    let func_ref = self.store.table(table_addr)
                        .ok_or_else(|| Trap::Other("call_indirect: table not found".into()))?
                        .get(table_idx)?;
                    let func_addr = func_ref
                        .ok_or(Trap::UninitializedElement)?;
                    // Type check: compare expected signature with actual
                    let expected_type = module.types.get(type_idx as usize)
                        .ok_or_else(|| Trap::Other("call_indirect: invalid type index".into()))?
                        .clone();
                    let func = self.store.func(func_addr)
                        .ok_or_else(|| Trap::Other("call_indirect: undefined function".into()))?
                        .clone();
                    let actual_type = {
                        let (ft_idx, fm_idx) = match &func {
                            FuncInstance::Local { type_idx, module_idx, .. } => (*type_idx, *module_idx),
                            FuncInstance::Host { type_idx, .. } => {
                                // Host functions use the calling module's type space
                                (*type_idx, module_idx as u32)
                            }
                        };
                        self.modules[fm_idx as usize]
                            .types
                            .get(ft_idx as usize)
                            .ok_or_else(|| Trap::Other("call_indirect: bad func type".into()))?
                            .clone()
                    };
                    if actual_type != expected_type {
                        return Err(Trap::IndirectCallTypeMismatch);
                    }
                    self.call_function(func_addr)?;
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
                    if frame.labels.is_empty() {
                        // Function-level End — return from the current frame.
                        self.frames.pop();
                        return Ok(());
                    }
                    let label = self.frames.last_mut().unwrap().labels.pop().unwrap();
                    let result_arity = label.arity;
                    let mut results = Vec::new();
                    for _ in 0..result_arity {
                        results.push(
                            self.stack
                                .pop()
                                .ok_or_else(|| Trap::Other("stack underflow on end".into()))?,
                        );
                    }
                    results.reverse();
                    self.stack.truncate(label.stack_height);
                    for v in results {
                        self.stack.push(v);
                    }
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

    /// Perform a branch to the label at the given depth.
    fn do_branch(&mut self, label_idx: u32) -> Result<(), Trap> {
        let frame = self.frames.last().unwrap();
        let depth = label_idx as usize;
        let label_pos = frame
            .labels
            .len()
            .checked_sub(1 + depth)
            .ok_or_else(|| Trap::Other("branch target out of bounds".into()))?;
        let label = frame.labels[label_pos].clone();

        let branch_arity = if label.kind == LabelKind::Loop {
            0
        } else {
            label.arity
        };

        // Save the values that the branch carries.
        let mut values = Vec::new();
        for _ in 0..branch_arity {
            values.push(
                self.stack
                    .pop()
                    .ok_or_else(|| Trap::Other("stack underflow on branch".into()))?,
            );
        }
        values.reverse();

        // Restore the value stack to the label's height.
        self.stack.truncate(label.stack_height);

        // Push branch values back.
        for v in values {
            self.stack.push(v);
        }

        // Remove the target label and everything above it.
        let frame = self.frames.last_mut().unwrap();
        frame.labels.truncate(label_pos);

        // Jump to the label's continuation.
        frame.pc = label.continuation;

        Ok(())
    }

    /// Push a new frame for the function at `func_addr` and execute it.
    /// Parameters are popped from the value stack; declared locals are
    /// zero-initialized.
    fn call_function(&mut self, func_addr: u32) -> Result<(), Trap> {
        if self.frames.len() >= 64 {
            return Err(Trap::CallStackExhausted);
        }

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
                locals: declared_locals,
            } => {
                let func_type = self.modules[module_idx as usize]
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone();

                let param_count = func_type.params.len();
                let return_arity = func_type.results.len();

                // Pop parameters from the value stack.
                if self.stack.len() < param_count {
                    return Err(Trap::Other("stack underflow on call".into()));
                }
                let mut locals: Vec<Value> =
                    self.stack.split_off(self.stack.len() - param_count);

                // Append zero-initialized declared locals.
                for vt in &declared_locals {
                    locals.push(Value::default_for(*vt));
                }

                let (end_map, else_map) = precompute_branch_targets(&code);
                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                    end_map,
                    else_map,
                };
                if self.frames.len() >= 64 {
                    return Err(Trap::CallStackExhausted);
                }
                self.frames.push(frame);
                self.execute_frame()
            }
            FuncInstance::Host { name, .. } => {
                Err(Trap::Other(format!("host function '{}' not implemented", name)))
            }
        }
    }

    /// Execute the module's start function, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        let start_func = self.modules
            .get(module_idx)
            .ok_or_else(|| Trap::Other(format!("invalid module index {}", module_idx)))?
            .start_func;
        if let Some(func_idx) = start_func {
            let func_addr = self.modules[module_idx]
                .func_addr(func_idx)
                .ok_or_else(|| Trap::Other(format!("invalid start function index {}", func_idx)))?;
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }
}
