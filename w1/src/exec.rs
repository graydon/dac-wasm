/// Core execution engine for the WebAssembly MVP interpreter.

use std::collections::HashMap;

use crate::func_instance::FuncInstance;
use crate::instruction::Instruction;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

/// The kind of a structured control flow label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LabelKind {
    Block,
    Loop,
    If,
}

/// A label tracking a structured control flow block on the label stack.
#[derive(Debug, Clone)]
pub struct Label {
    pub kind: LabelKind,
    /// Branch arity: values carried by `br` to this label (0 for Loop, bt.arity() for Block/If).
    pub arity: usize,
    /// Result arity when the block falls through its End instruction.
    pub block_arity: usize,
    /// Value stack height when the label was pushed.
    pub stack_height: usize,
    /// Instruction index to jump to on branch (End+1 for Block/If, loop-start for Loop).
    pub continuation: usize,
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
}

/// Precompute branch targets by scanning for matching End/Else for each Block/Loop/If.
/// Returns (block_end_map, if_else_map).
fn precompute_targets(
    instrs: &[Instruction],
) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
    let mut block_ends: HashMap<usize, usize> = HashMap::new();
    let mut if_elses: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();

    for (i, instr) in instrs.iter().enumerate() {
        match instr {
            Instruction::Block(_) | Instruction::Loop(_) | Instruction::If(_) => {
                stack.push(i);
            }
            Instruction::Else => {
                if let Some(&start) = stack.last() {
                    if_elses.insert(start, i);
                }
            }
            Instruction::End => {
                if let Some(start) = stack.pop() {
                    block_ends.insert(start, i);
                }
            }
            _ => {}
        }
    }

    (block_ends, if_elses)
}

/// The virtual machine state.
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

    /// Invoke a function by its store-level address with the given arguments.
    pub fn invoke(&mut self, func_addr: u32, args: Vec<Value>) -> Result<Vec<Value>, Trap> {
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other(format!("unknown function address {}", func_addr)))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
                locals: local_decls,
            } => {
                let module = self
                    .modules
                    .get(module_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid module index".into()))?;
                let func_type = module
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?;

                let return_arity = func_type.results.len();

                // Build locals: args first, then zero-initialized locals from the body.
                let mut locals = args;
                for &(count, vt) in &local_decls {
                    for _ in 0..count {
                        locals.push(Value::default_for(vt));
                    }
                }

                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                };
                self.frames.push(frame);

                self.execute_frame()?;

                // Collect return values from the stack.
                let mut results = Vec::with_capacity(return_arity);
                for _ in 0..return_arity {
                    results.push(
                        self.stack
                            .pop()
                            .ok_or_else(|| Trap::Other("stack underflow on return".into()))?,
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

    /// Execute the current top frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        // Precompute branch targets for the current frame's instructions.
        let (block_ends, if_elses) = {
            let frame = self
                .frames
                .last()
                .ok_or_else(|| Trap::Other("no frame to execute".into()))?;
            precompute_targets(&frame.instructions)
        };

        loop {
            let frame = self
                .frames
                .last()
                .ok_or_else(|| Trap::Other("no frame to execute".into()))?;

            if frame.pc >= frame.instructions.len() {
                // Past the end of instructions — implicit return.
                self.frames.pop();
                return Ok(());
            }

            // Capture the current pc before advancing.
            let pc = frame.pc;
            let instr = frame.instructions[pc].clone();

            // Advance PC.
            self.frames.last_mut().unwrap().pc = pc + 1;

            match instr {
                Instruction::Nop => {}

                Instruction::Unreachable => {
                    return Err(Trap::Unreachable);
                }

                Instruction::Block(bt) => {
                    let end_idx = *block_ends.get(&pc).ok_or_else(|| {
                        Trap::Other("block without matching end".into())
                    })?;
                    let arity = bt.arity();
                    let label = Label {
                        kind: LabelKind::Block,
                        arity,
                        block_arity: arity,
                        stack_height: self.stack.len(),
                        continuation: end_idx + 1,
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                }

                Instruction::Loop(bt) => {
                    let label = Label {
                        kind: LabelKind::Loop,
                        arity: 0,
                        block_arity: bt.arity(),
                        stack_height: self.stack.len(),
                        continuation: pc + 1, // loop start: instruction after the Loop opcode
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                }

                Instruction::If(bt) => {
                    let cond = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on if".into()))?;
                    let c = match cond {
                        Value::I32(v) => v,
                        _ => return Err(Trap::Other("if condition must be i32".into())),
                    };
                    let end_idx = *block_ends.get(&pc).ok_or_else(|| {
                        Trap::Other("if without matching end".into())
                    })?;
                    let arity = bt.arity();
                    let label = Label {
                        kind: LabelKind::If,
                        arity,
                        block_arity: arity,
                        stack_height: self.stack.len(),
                        continuation: end_idx + 1,
                    };
                    self.frames.last_mut().unwrap().labels.push(label);
                    if c == 0 {
                        // Condition is false: jump to Else body or to End.
                        let frame_mut = self.frames.last_mut().unwrap();
                        if let Some(&else_idx) = if_elses.get(&pc) {
                            frame_mut.pc = else_idx + 1;
                        } else {
                            frame_mut.pc = end_idx;
                        }
                    }
                }

                Instruction::Else => {
                    // If-true body fell through to Else: skip the else body.
                    let label = self
                        .frames
                        .last_mut()
                        .unwrap()
                        .labels
                        .pop()
                        .ok_or_else(|| Trap::Other("else without label".into()))?;
                    let arity = label.block_arity;
                    let sh = label.stack_height;
                    let cont = label.continuation;
                    if arity > 0 {
                        let start = self.stack.len().checked_sub(arity).ok_or_else(|| {
                            Trap::Other("stack underflow at else".into())
                        })?;
                        let results: Vec<Value> = self.stack.drain(start..).collect();
                        self.stack.truncate(sh);
                        self.stack.extend(results);
                    } else {
                        self.stack.truncate(sh);
                    }
                    self.frames.last_mut().unwrap().pc = cont;
                }

                Instruction::BrTable { targets, default } => {
                    let idx_val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on br_table".into()))?;
                    let idx = match idx_val {
                        Value::I32(v) => v as u32,
                        _ => return Err(Trap::Other("br_table index must be i32".into())),
                    };
                    let depth = if (idx as usize) < targets.len() {
                        targets[idx as usize]
                    } else {
                        default
                    };
                    self.exec_br(depth)?;
                }

                Instruction::Call(func_idx) => {
                    let module_idx = self
                        .frames
                        .last()
                        .ok_or_else(|| Trap::Other("no frame".into()))?
                        .module_idx;
                    let func_addr = self.modules[module_idx as usize]
                        .func_addr(func_idx)
                        .ok_or_else(|| Trap::Other("unknown function index".into()))?;
                    self.call_function(func_addr)?;
                }

                Instruction::CallIndirect(type_idx) => {
                    let table_entry = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on call_indirect".into()))?;
                    let table_idx = match table_entry {
                        Value::I32(v) => v as u32,
                        _ => return Err(Trap::Other("call_indirect index must be i32".into())),
                    };
                    let (func_addr, expected_type) = {
                        let module_idx = self
                            .frames
                            .last()
                            .ok_or_else(|| Trap::Other("no frame".into()))?
                            .module_idx;
                        let module = &self.modules[module_idx as usize];
                        let table_addr = module.table_addr(0).ok_or(Trap::UndefinedElement)?;
                        let et = module
                            .types
                            .get(type_idx as usize)
                            .ok_or_else(|| Trap::Other("invalid type index".into()))?
                            .clone();
                        let fa = self
                            .store
                            .table(table_addr)
                            .ok_or(Trap::UndefinedElement)?
                            .get(table_idx)?
                            .ok_or(Trap::UninitializedElement)?;
                        (fa, et)
                    };
                    // Type check
                    let actual_type = {
                        let func = self
                            .store
                            .func(func_addr)
                            .ok_or_else(|| Trap::Other("unknown function address".into()))?;
                        match func {
                            FuncInstance::Local {
                                type_idx: ft,
                                module_idx: mi,
                                ..
                            } => self
                                .modules
                                .get(*mi as usize)
                                .and_then(|m| m.types.get(*ft as usize))
                                .ok_or_else(|| Trap::Other("invalid type index".into()))?
                                .clone(),
                            FuncInstance::Host { .. } => {
                                return Err(Trap::Other(
                                    "host call_indirect not supported".into(),
                                ));
                            }
                        }
                    };
                    if expected_type != actual_type {
                        return Err(Trap::IndirectCallTypeMismatch);
                    }
                    self.call_function(func_addr)?;
                }

                Instruction::Br(label_idx) => {
                    self.exec_br(label_idx)?;
                }

                Instruction::BrIf(label_idx) => {
                    let cond = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on br_if".into()))?;
                    let c = match cond {
                        Value::I32(v) => v,
                        _ => return Err(Trap::Other("br_if condition must be i32".into())),
                    };
                    if c != 0 {
                        self.exec_br(label_idx)?;
                    }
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
                        .ok_or_else(|| Trap::Other("stack underflow on select (c)".into()))?;
                    let val2 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select (val2)".into()))?;
                    let val1 = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on select (val1)".into()))?;
                    let c_nonzero = match c {
                        Value::I32(v) => v != 0,
                        _ => return Err(Trap::Other("select condition must be i32".into())),
                    };
                    self.stack.push(if c_nonzero { val1 } else { val2 });
                }

                Instruction::Return => {
                    self.frames.pop();
                    return Ok(());
                }

                Instruction::End => {
                    let label_opt = self.frames.last_mut().unwrap().labels.pop();
                    if let Some(label) = label_opt {
                        // Structured block ended by falling through.
                        let arity = label.block_arity;
                        let sh = label.stack_height;
                        if arity > 0 {
                            let start =
                                self.stack.len().checked_sub(arity).ok_or_else(|| {
                                    Trap::Other("stack underflow at end".into())
                                })?;
                            let results: Vec<Value> = self.stack.drain(start..).collect();
                            self.stack.truncate(sh);
                            self.stack.extend(results);
                        } else {
                            self.stack.truncate(sh);
                        }
                        // pc is already at end_idx + 1; continue.
                    } else {
                        // Function-level End — return from function.
                        self.frames.pop();
                        return Ok(());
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

                Instruction::GetGlobal(idx) => {
                    let frame = self.frames.last().unwrap();
                    let module = &self.modules[frame.module_idx as usize];
                    let addr = module
                        .global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    let val = self
                        .store
                        .global(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
                        .get();
                    self.stack.push(val);
                }

                Instruction::SetGlobal(idx) => {
                    let val = self
                        .stack
                        .pop()
                        .ok_or_else(|| Trap::Other("stack underflow on set_global".into()))?;
                    let frame = self.frames.last().unwrap();
                    let module = &self.modules[frame.module_idx as usize];
                    let addr = module
                        .global_addr(idx)
                        .ok_or_else(|| Trap::Other("global index out of bounds".into()))?;
                    self.store
                        .global_mut(addr)
                        .ok_or_else(|| Trap::Other("global addr out of bounds".into()))?
                        .set(val)?;
                }

                Instruction::I32Eqz | Instruction::I32Eq | Instruction::I32Ne
                | Instruction::I32LtS | Instruction::I32LtU
                | Instruction::I32GtS | Instruction::I32GtU
                | Instruction::I32LeS | Instruction::I32LeU
                | Instruction::I32GeS | Instruction::I32GeU
                | Instruction::I32Clz | Instruction::I32Ctz | Instruction::I32Popcnt
                | Instruction::I32Add | Instruction::I32Sub | Instruction::I32Mul
                | Instruction::I32DivS | Instruction::I32DivU
                | Instruction::I32RemS | Instruction::I32RemU
                | Instruction::I32And | Instruction::I32Or | Instruction::I32Xor
                | Instruction::I32Shl | Instruction::I32ShrS | Instruction::I32ShrU
                | Instruction::I32Rotl | Instruction::I32Rotr => {
                    crate::exec_i32::exec_i32(&mut self.stack, &instr)?;
                }

                Instruction::I64Eqz | Instruction::I64Eq | Instruction::I64Ne
                | Instruction::I64LtS | Instruction::I64LtU
                | Instruction::I64GtS | Instruction::I64GtU
                | Instruction::I64LeS | Instruction::I64LeU
                | Instruction::I64GeS | Instruction::I64GeU
                | Instruction::I64Clz | Instruction::I64Ctz | Instruction::I64Popcnt
                | Instruction::I64Add | Instruction::I64Sub | Instruction::I64Mul
                | Instruction::I64DivS | Instruction::I64DivU
                | Instruction::I64RemS | Instruction::I64RemU
                | Instruction::I64And | Instruction::I64Or | Instruction::I64Xor
                | Instruction::I64Shl | Instruction::I64ShrS | Instruction::I64ShrU
                | Instruction::I64Rotl | Instruction::I64Rotr => {
                    crate::exec_i64::exec_i64(&mut self.stack, &instr)?;
                }

                Instruction::F32Abs | Instruction::F32Neg
                | Instruction::F32Ceil | Instruction::F32Floor
                | Instruction::F32Trunc | Instruction::F32Nearest | Instruction::F32Sqrt
                | Instruction::F32Add | Instruction::F32Sub | Instruction::F32Mul
                | Instruction::F32Div | Instruction::F32Min | Instruction::F32Max
                | Instruction::F32Copysign
                | Instruction::F32Eq | Instruction::F32Ne
                | Instruction::F32Lt | Instruction::F32Gt
                | Instruction::F32Le | Instruction::F32Ge => {
                    crate::exec_f32::exec_f32(&mut self.stack, &instr)?;
                }

                Instruction::F64Abs | Instruction::F64Neg
                | Instruction::F64Ceil | Instruction::F64Floor
                | Instruction::F64Trunc | Instruction::F64Nearest | Instruction::F64Sqrt
                | Instruction::F64Add | Instruction::F64Sub | Instruction::F64Mul
                | Instruction::F64Div | Instruction::F64Min | Instruction::F64Max
                | Instruction::F64Copysign
                | Instruction::F64Eq | Instruction::F64Ne
                | Instruction::F64Lt | Instruction::F64Gt
                | Instruction::F64Le | Instruction::F64Ge => {
                    crate::exec_f64::exec_f64(&mut self.stack, &instr)?;
                }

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
                | Instruction::CurrentMemory | Instruction::GrowMemory => {
                    crate::exec_mem::exec_mem(self, &instr)?;
                }

                Instruction::I32WrapI64
                | Instruction::I64ExtendSI32 | Instruction::I64ExtendUI32
                | Instruction::I32TruncSF32 | Instruction::I32TruncUF32
                | Instruction::I32TruncSF64 | Instruction::I32TruncUF64
                | Instruction::I64TruncSF32 | Instruction::I64TruncUF32
                | Instruction::I64TruncSF64 | Instruction::I64TruncUF64
                | Instruction::F32ConvertSI32 | Instruction::F32ConvertUI32
                | Instruction::F32ConvertSI64 | Instruction::F32ConvertUI64
                | Instruction::F64ConvertSI32 | Instruction::F64ConvertUI32
                | Instruction::F64ConvertSI64 | Instruction::F64ConvertUI64
                | Instruction::F32DemoteF64 | Instruction::F64PromoteF32
                | Instruction::I32ReinterpretF32 | Instruction::I64ReinterpretF64
                | Instruction::F32ReinterpretI32 | Instruction::F64ReinterpretI64 => {
                    crate::exec_conv::exec_conv(&mut self.stack, &instr)?;
                }

                _ => {
                    return Err(Trap::Other("unimplemented instruction".into()));
                }
            }
        }
    }

    /// Execute a branch to the label at the given depth.
    fn exec_br(&mut self, label_idx: u32) -> Result<(), Trap> {
        let frame = self
            .frames
            .last()
            .ok_or_else(|| Trap::Other("no frame for branch".into()))?;
        let depth = label_idx as usize;
        let target_idx = frame
            .labels
            .len()
            .checked_sub(1 + depth)
            .ok_or_else(|| Trap::Other("branch depth exceeds label stack".into()))?;
        let label = frame.labels[target_idx].clone();

        let arity = label.arity;
        let sh = label.stack_height;

        // Save top `arity` values, then restore stack to the label's height.
        if arity > 0 {
            let start = self.stack.len().checked_sub(arity).ok_or_else(|| {
                Trap::Other("stack underflow on branch".into())
            })?;
            let results: Vec<Value> = self.stack.drain(start..).collect();
            self.stack.truncate(sh);
            self.stack.extend(results);
        } else {
            self.stack.truncate(sh);
        }

        let frame_mut = self.frames.last_mut().unwrap();
        frame_mut.pc = label.continuation;

        if label.kind == LabelKind::Loop {
            // Keep the loop label; pop only labels above it.
            frame_mut.labels.truncate(target_idx + 1);
        } else {
            // Pop the target label and everything above it.
            frame_mut.labels.truncate(target_idx);
        }

        Ok(())
    }

    /// Call a function by its store-level address.
    fn call_function(&mut self, func_addr: u32) -> Result<(), Trap> {
        if self.frames.len() >= 64 {
            return Err(Trap::CallStackExhausted);
        }
        let func = self
            .store
            .func(func_addr)
            .ok_or_else(|| Trap::Other(format!("unknown function address {}", func_addr)))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
                locals: local_decls,
            } => {
                let module = self
                    .modules
                    .get(module_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid module index".into()))?;
                let func_type = module
                    .types
                    .get(type_idx as usize)
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?;

                let param_count = func_type.params.len();
                let return_arity = func_type.results.len();

                if self.stack.len() < param_count {
                    return Err(Trap::Other("stack underflow on call".into()));
                }
                let params = self.stack.split_off(self.stack.len() - param_count);

                let mut locals = params;
                for &(count, vt) in &local_decls {
                    for _ in 0..count {
                        locals.push(Value::default_for(vt));
                    }
                }

                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
                    labels: Vec::new(),
                };
                self.frames.push(frame);
                self.execute_frame()?;
                Ok(())
            }
            FuncInstance::Host { name, .. } => {
                Err(Trap::Other(format!("host function '{}' not implemented", name)))
            }
        }
    }

    /// Execute the start function of a module, if one is defined.
    pub fn run_start(&mut self, module_idx: usize) -> Result<(), Trap> {
        let start_func = self
            .modules
            .get(module_idx)
            .ok_or_else(|| Trap::Other("invalid module index".into()))?
            .start_func;
        if let Some(func_addr) = start_func {
            self.invoke(func_addr, vec![])?;
        }
        Ok(())
    }
}
