//! Instruction dispatch for the execution engine.
//!
//! Dispatches a single instruction, delegating to the appropriate
//! specialised module (control-flow, calls, memory, numeric, etc.).

use crate::exec::Vm;
use crate::exec_call;
use crate::exec_control;
use crate::exec_mem;
use crate::exec_numeric;
use crate::instruction::Instruction;
use crate::trap::Trap;
use crate::values::Value;

/// Action returned by [`dispatch`] to tell the execution loop what to do.
pub(crate) enum FrameAction {
    /// Continue to the next instruction in the current frame.
    Continue,
    /// Return from the current frame (pop it).
    Return,
}

/// Dispatch a single decoded instruction.
///
/// The caller is responsible for cloning the instruction out of the frame,
/// advancing the PC, and acting on the returned [`FrameAction`].
pub(crate) fn dispatch(
    vm: &mut Vm,
    instr: &Instruction,
    instr_pc: usize,
) -> Result<FrameAction, Trap> {
    match instr {
        Instruction::Nop => {}

        Instruction::Unreachable => {
            return Err(Trap::Unreachable);
        }

        Instruction::Block(bt) => {
            let stack_len = vm.stack.len();
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_block(
                stack_len, &mut frame.labels, &frame.end_map, instr_pc, bt,
            )?;
        }

        Instruction::Loop(bt) => {
            let stack_len = vm.stack.len();
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_loop(
                stack_len, &mut frame.labels, instr_pc, bt,
            )?;
        }

        Instruction::If(bt) => {
            let stack = &mut vm.stack;
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_if(
                stack, &mut frame.labels, &mut frame.pc,
                &frame.end_map, &frame.else_map, instr_pc, bt,
            )?;
        }

        Instruction::Else => {
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_else(
                &mut frame.pc, &frame.end_map, instr_pc,
            )?;
        }

        Instruction::Br(label_idx) => {
            let stack = &mut vm.stack;
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_br(
                stack, &mut frame.labels, &mut frame.pc, *label_idx,
            )?;
        }

        Instruction::BrIf(label_idx) => {
            let stack = &mut vm.stack;
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_br_if(
                stack, &mut frame.labels, &mut frame.pc, *label_idx,
            )?;
        }

        Instruction::BrTable { targets, default } => {
            let stack = &mut vm.stack;
            let frame = vm.frames.last_mut().unwrap();
            exec_control::exec_br_table(
                stack, &mut frame.labels, &mut frame.pc,
                targets, *default,
            )?;
        }

        Instruction::Call(func_idx) => {
            exec_call::exec_call(vm, *func_idx)?;
        }

        Instruction::CallIndirect(type_idx) => {
            exec_call::exec_call_indirect(vm, *type_idx)?;
        }

        Instruction::I32Const(v) => vm.stack.push(Value::I32(*v)),
        Instruction::I64Const(v) => vm.stack.push(Value::I64(*v)),
        Instruction::F32Const(v) => vm.stack.push(Value::F32(*v)),
        Instruction::F64Const(v) => vm.stack.push(Value::F64(*v)),

        Instruction::Drop => {
            exec_call::exec_drop(&mut vm.stack)?;
        }

        Instruction::Select => {
            exec_call::exec_select(&mut vm.stack)?;
        }

        Instruction::Return => {
            return Ok(FrameAction::Return);
        }

        Instruction::End => {
            let stack = &mut vm.stack;
            let labels = &mut vm.frames.last_mut().unwrap().labels;
            if exec_control::exec_end(stack, labels)? {
                return Ok(FrameAction::Return);
            }
        }

        Instruction::GetLocal(idx) => {
            let frame = vm.frames.last().unwrap();
            exec_call::exec_get_local(&mut vm.stack, &frame.locals, *idx)?;
        }

        Instruction::SetLocal(idx) => {
            let frame = vm.frames.last_mut().unwrap();
            exec_call::exec_set_local(&mut vm.stack, &mut frame.locals, *idx)?;
        }

        Instruction::TeeLocal(idx) => {
            let frame = vm.frames.last_mut().unwrap();
            exec_call::exec_tee_local(&vm.stack, &mut frame.locals, *idx)?;
        }

        // ---- Global access ----
        Instruction::GetGlobal(idx) => {
            exec_call::exec_get_global(vm, *idx)?;
        }

        Instruction::SetGlobal(idx) => {
            exec_call::exec_set_global(vm, *idx)?;
        }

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
        => exec_mem::exec_mem(vm, instr)?,

        // ---- Numeric and conversion instructions ----
        _ => exec_numeric::exec_numeric(&mut vm.stack, instr)?,
    }
    Ok(FrameAction::Continue)
}
