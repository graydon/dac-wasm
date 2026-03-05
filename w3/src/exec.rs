/// Core interpreter execution engine.

use crate::func_instance::FuncInstance;
use crate::instruction::Instruction;
use crate::module_instance::ModuleInstance;
use crate::store::Store;
use crate::trap::Trap;
use crate::values::Value;

/// A single call frame on the VM call stack.
#[derive(Debug)]
pub struct Frame {
    pub locals: Vec<Value>,
    pub module_idx: u32,
    pub pc: usize,
    pub instructions: Vec<Instruction>,
    pub return_arity: usize,
}

/// The virtual machine state: operand stack, call frames, store, and module instances.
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
        Vm {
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
            .ok_or_else(|| Trap::Other("function address out of bounds".into()))?
            .clone();

        match func {
            FuncInstance::Local {
                type_idx,
                module_idx,
                code,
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

                // Build locals: args first, then zero-initialized locals for the rest.
                // The code body locals are encoded in the instruction stream;
                // for now, we just use the args as locals.
                let mut locals = args;

                // Extend locals with default values for any declared locals
                // (In wasm, the code section body declares local types after params.
                //  For now we rely on the instructions vec and the args.)
                // Additional locals will be handled in a future iteration.

                let frame = Frame {
                    locals,
                    module_idx,
                    pc: 0,
                    instructions: code,
                    return_arity,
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
            FuncInstance::Host { type_idx: _, name } => {
                Err(Trap::Other(format!("host function '{}' not implemented", name)))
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
                    // If this is the last instruction, return from frame.
                    let frame = &self.frames[frame_idx];
                    if frame.pc >= frame.instructions.len() {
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

                _ => {
                    return Err(Trap::Other("unimplemented instruction".into()));
                }
            }
        }
    }
}
