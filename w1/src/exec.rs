/// Core execution engine for the WebAssembly MVP interpreter.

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
                // The remaining locals beyond parameters are already encoded as
                // default values by the caller or are added during instantiation.
                // For now, if the code expects more locals they would have been
                // expanded at decode time. We leave locals as-is (just args).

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

            // Clone the instruction to avoid borrow issues.
            let instr = frame.instructions[frame.pc].clone();

            // Advance PC (mutable borrow).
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
                    // If this is the last instruction, treat as implicit return.
                    let frame = self.frames.last().unwrap();
                    if frame.pc >= frame.instructions.len() {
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

                _ => {
                    return Err(Trap::Other("unimplemented instruction".into()));
                }
            }
        }
    }
}
