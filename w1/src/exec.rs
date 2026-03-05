/// Core execution engine for the WebAssembly MVP interpreter.

pub use crate::exec_call::{Frame, HostFunc, Vm};

use crate::exec_control;
use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

impl Vm {
    /// Execute the current top frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        // Precompute branch targets for the current frame's instructions.
        let (block_ends, if_elses) = {
            let frame = self
                .frames
                .last()
                .ok_or_else(|| Trap::Other("no frame to execute".into()))?;
            exec_control::precompute_targets(&frame.instructions)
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
                    let stack_len = self.stack.len();
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_block(
                        &mut frame.labels, stack_len, pc, &block_ends, &bt,
                    )?;
                }

                Instruction::Loop(bt) => {
                    let stack_len = self.stack.len();
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_loop(
                        &mut frame.labels, stack_len, pc, &bt,
                    );
                }

                Instruction::If(bt) => {
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_if(
                        stack, &mut frame.labels, &mut frame.pc,
                        pc, &block_ends, &if_elses, &bt,
                    )?;
                }

                Instruction::Else => {
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_else(
                        stack, &mut frame.labels, &mut frame.pc,
                    )?;
                }

                Instruction::BrTable { targets, default } => {
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_br_table(
                        stack, &mut frame.labels, &mut frame.pc,
                        &targets, default,
                    )?;
                }

                Instruction::Call(func_idx) => {
                    self.exec_call_instr(func_idx)?;
                }

                Instruction::CallIndirect(type_idx) => {
                    self.exec_call_indirect_instr(type_idx)?;
                }

                Instruction::Br(label_idx) => {
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_br(
                        stack, &mut frame.labels, &mut frame.pc, label_idx,
                    )?;
                }

                Instruction::BrIf(label_idx) => {
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    exec_control::exec_br_if(
                        stack, &mut frame.labels, &mut frame.pc, label_idx,
                    )?;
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
                    let stack = &mut self.stack;
                    let frame = self.frames.last_mut().unwrap();
                    let is_func_end = exec_control::exec_end(
                        stack, &mut frame.labels,
                    )?;
                    if is_func_end {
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

}
