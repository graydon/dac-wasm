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

                Instruction::GetLocal(idx) => self.exec_get_local(idx)?,
                Instruction::SetLocal(idx) => self.exec_set_local(idx)?,
                Instruction::TeeLocal(idx) => self.exec_tee_local(idx)?,
                Instruction::GetGlobal(idx) => self.exec_get_global(idx)?,
                Instruction::SetGlobal(idx) => self.exec_set_global(idx)?,

                _ => {
                    if !crate::exec_dispatch::try_dispatch(self, &instr)? {
                        return Err(Trap::Other("unimplemented instruction".into()));
                    }
                }
            }
        }
    }
}
