/// Core interpreter execution engine.
use crate::{exec_branch, exec_control, exec_conv, exec_f32, exec_f64};
use crate::{exec_global, exec_local, exec_mem, exec_misc, exec_numeric};
use crate::{instruction::Instruction, module_instance::ModuleInstance, store::Store, trap::Trap};
use crate::values::Value;

pub use crate::exec_call::{Frame, HostFunc};
pub use crate::exec_control::{BranchTargets, Label, LabelKind, compute_branch_targets};

/// The virtual machine state.
pub struct Vm {
    pub stack: Vec<Value>,
    pub frames: Vec<Frame>,
    pub store: Store,
    pub modules: Vec<ModuleInstance>,
    pub module_names: Vec<String>,
    pub(crate) host_funcs: Vec<Box<HostFunc>>,
}

impl std::fmt::Debug for Vm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vm").field("stack", &self.stack).field("frames", &self.frames)
            .field("store", &self.store).field("modules", &self.modules)
            .field("module_names", &self.module_names)
            .field("host_funcs", &format_args!("[{} host fns]", self.host_funcs.len())).finish()
    }
}

impl Vm {
    pub fn new(store: Store, modules: Vec<ModuleInstance>) -> Self {
        Vm { stack: Vec::new(), frames: Vec::new(), store, modules,
             module_names: Vec::new(), host_funcs: Vec::new() }
    }

    pub fn store(&self) -> &Store { &self.store }

    /// Register a host function callback.
    pub fn register_host_func(&mut self, func: Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>) -> u32 {
        let idx = self.host_funcs.len() as u32;
        self.host_funcs.push(func);
        idx
    }

    /// Execute the current top frame until it returns.
    pub fn execute_frame(&mut self) -> Result<(), Trap> {
        loop {
            let fi = self.frames.len() - 1;
            let pc = self.frames[fi].pc;
            if pc >= self.frames[fi].instructions.len() {
                self.frames.pop();
                return Ok(());
            }
            let instr = self.frames[fi].instructions[pc].clone();
            self.frames[fi].pc = pc + 1;

            match instr {
                Instruction::Nop => {}
                Instruction::Unreachable => return Err(Trap::Unreachable),
                Instruction::Block(bt) =>
                    exec_control::exec_block(&self.stack, &mut self.frames[fi], bt, pc)?,
                Instruction::Loop(bt) =>
                    exec_control::exec_loop(&self.stack, &mut self.frames[fi], bt, pc)?,
                Instruction::If(bt) =>
                    exec_branch::exec_if(&mut self.stack, &mut self.frames[fi], bt, pc)?,
                Instruction::Else =>
                    exec_branch::exec_else(&mut self.stack, &mut self.frames[fi])?,
                Instruction::Br(l) =>
                    exec_branch::exec_br(&mut self.stack, &mut self.frames[fi], l)?,
                Instruction::BrIf(l) =>
                    exec_branch::exec_br_if(&mut self.stack, &mut self.frames[fi], l)?,
                Instruction::BrTable { ref targets, default } =>
                    exec_branch::exec_br_table(&mut self.stack, &mut self.frames[fi], targets, default)?,
                Instruction::Call(f) => self.exec_call(fi, f)?,
                Instruction::CallIndirect(t) => self.exec_call_indirect(fi, t)?,
                Instruction::I32Const(v) => self.stack.push(Value::I32(v)),
                Instruction::I64Const(v) => self.stack.push(Value::I64(v)),
                Instruction::F32Const(v) => self.stack.push(Value::F32(v)),
                Instruction::F64Const(v) => self.stack.push(Value::F64(v)),
                Instruction::Drop => exec_misc::exec_drop(&mut self.stack)?,
                Instruction::Select => exec_misc::exec_select(&mut self.stack)?,
                Instruction::Return => { self.frames.pop(); return Ok(()); }
                Instruction::End => {
                    if exec_control::exec_end(&mut self.stack, &mut self.frames[fi])? {
                        self.frames.pop();
                        return Ok(());
                    }
                }
                Instruction::GetLocal(i) =>
                    exec_local::exec_get_local(&mut self.stack, &self.frames[fi], i)?,
                Instruction::SetLocal(i) =>
                    exec_local::exec_set_local(&mut self.stack, &mut self.frames[fi], i)?,
                Instruction::TeeLocal(i) =>
                    exec_local::exec_tee_local(&mut self.stack, &mut self.frames[fi], i)?,
                Instruction::GetGlobal(i) => exec_global::exec_get_global(
                    &mut self.stack, &self.frames[fi], &self.modules, &self.store, i)?,
                Instruction::SetGlobal(i) => exec_global::exec_set_global(
                    &mut self.stack, &self.frames[fi], &self.modules, &mut self.store, i)?,
                // i32 operations
                Instruction::I32Eqz | Instruction::I32Eq | Instruction::I32Ne |
                Instruction::I32LtS | Instruction::I32LtU | Instruction::I32GtS |
                Instruction::I32GtU | Instruction::I32LeS | Instruction::I32LeU |
                Instruction::I32GeS | Instruction::I32GeU | Instruction::I32Clz |
                Instruction::I32Ctz | Instruction::I32Popcnt | Instruction::I32Add |
                Instruction::I32Sub | Instruction::I32Mul | Instruction::I32DivS |
                Instruction::I32DivU | Instruction::I32RemS | Instruction::I32RemU |
                Instruction::I32And | Instruction::I32Or | Instruction::I32Xor |
                Instruction::I32Shl | Instruction::I32ShrS | Instruction::I32ShrU |
                Instruction::I32Rotl | Instruction::I32Rotr =>
                    exec_numeric::dispatch_i32(&mut self.stack, &instr)?,
                // i64 operations
                Instruction::I64Eqz | Instruction::I64Eq | Instruction::I64Ne |
                Instruction::I64LtS | Instruction::I64LtU | Instruction::I64GtS |
                Instruction::I64GtU | Instruction::I64LeS | Instruction::I64LeU |
                Instruction::I64GeS | Instruction::I64GeU | Instruction::I64Clz |
                Instruction::I64Ctz | Instruction::I64Popcnt | Instruction::I64Add |
                Instruction::I64Sub | Instruction::I64Mul | Instruction::I64DivS |
                Instruction::I64DivU | Instruction::I64RemS | Instruction::I64RemU |
                Instruction::I64And | Instruction::I64Or | Instruction::I64Xor |
                Instruction::I64Shl | Instruction::I64ShrS | Instruction::I64ShrU |
                Instruction::I64Rotl | Instruction::I64Rotr =>
                    exec_numeric::dispatch_i64(&mut self.stack, &instr)?,
                // f32 operations
                Instruction::F32Eq | Instruction::F32Ne | Instruction::F32Lt |
                Instruction::F32Gt | Instruction::F32Le | Instruction::F32Ge |
                Instruction::F32Abs | Instruction::F32Neg | Instruction::F32Ceil |
                Instruction::F32Floor | Instruction::F32Trunc | Instruction::F32Nearest |
                Instruction::F32Sqrt | Instruction::F32Add | Instruction::F32Sub |
                Instruction::F32Mul | Instruction::F32Div | Instruction::F32Min |
                Instruction::F32Max | Instruction::F32Copysign =>
                    exec_f32::exec_f32(&mut self.stack, &instr)?,
                // f64 operations
                Instruction::F64Eq | Instruction::F64Ne | Instruction::F64Lt |
                Instruction::F64Gt | Instruction::F64Le | Instruction::F64Ge |
                Instruction::F64Abs | Instruction::F64Neg | Instruction::F64Ceil |
                Instruction::F64Floor | Instruction::F64Trunc | Instruction::F64Nearest |
                Instruction::F64Sqrt | Instruction::F64Add | Instruction::F64Sub |
                Instruction::F64Mul | Instruction::F64Div | Instruction::F64Min |
                Instruction::F64Max | Instruction::F64Copysign =>
                    exec_f64::exec_f64(&mut self.stack, &instr)?,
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
                Instruction::CurrentMemory | Instruction::GrowMemory =>
                    exec_mem::exec_mem(self, &instr)?,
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
                Instruction::F64ReinterpretI64 =>
                    exec_conv::exec_conv(&mut self.stack, &instr)?,
                _ => return Err(Trap::Other("unimplemented instruction".into())),
            }
        }
    }
}
