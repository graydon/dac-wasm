/// Call-related execution helpers and core VM types.

use crate::exec_control::Label;
use crate::func_instance::FuncInstance;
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
    pub instructions: Vec<crate::instruction::Instruction>,
    pub return_arity: usize,
    pub labels: Vec<Label>,
}

/// A boxed host function callback.
pub type HostFunc = Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>;

/// The virtual machine state.
pub struct Vm {
    pub stack: Vec<Value>,
    pub frames: Vec<Frame>,
    pub store: Store,
    pub modules: Vec<ModuleInstance>,
    pub(crate) host_funcs: Vec<HostFunc>,
    pub(crate) module_names: Vec<String>,
}

impl std::fmt::Debug for Vm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vm")
            .field("stack", &self.stack)
            .field("frames", &self.frames)
            .field("store", &self.store)
            .field("modules", &self.modules)
            .field("host_funcs", &format!("[{} host funcs]", self.host_funcs.len()))
            .field("module_names", &self.module_names)
            .finish()
    }
}

impl Vm {
    /// Create a new VM with the given store and module instances.
    pub fn new(store: Store, modules: Vec<ModuleInstance>) -> Self {
        Self {
            stack: Vec::new(),
            frames: Vec::new(),
            store,
            modules,
            host_funcs: Vec::new(),
            module_names: Vec::new(),
        }
    }

    /// Register a host function callback. Returns the index that can be
    /// used as the `host_index` field in `FuncInstance::Host`.
    pub fn register_host_func(&mut self, func: HostFunc) -> u32 {
        let idx = self.host_funcs.len() as u32;
        self.host_funcs.push(func);
        idx
    }

    /// Return an immutable reference to the store.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// Execute the `call` instruction.
    pub(crate) fn exec_call_instr(&mut self, func_idx: u32) -> Result<(), Trap> {
        let module_idx = self
            .frames
            .last()
            .ok_or_else(|| Trap::Other("no frame".into()))?
            .module_idx;
        let func_addr = self.modules[module_idx as usize]
            .func_addr(func_idx)
            .ok_or_else(|| Trap::Other("unknown function index".into()))?;
        self.call_function(func_addr)
    }

    /// Execute the `call_indirect` instruction.
    pub(crate) fn exec_call_indirect_instr(
        &mut self,
        type_idx: u32,
    ) -> Result<(), Trap> {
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
                FuncInstance::Host {
                    type_idx: ft,
                    module_idx: mi,
                    ..
                } => self
                    .modules
                    .get(*mi as usize)
                    .and_then(|m| m.types.get(*ft as usize))
                    .ok_or_else(|| Trap::Other("invalid type index".into()))?
                    .clone(),
            }
        };
        if expected_type != actual_type {
            return Err(Trap::IndirectCallTypeMismatch);
        }
        self.call_function(func_addr)
    }
}
