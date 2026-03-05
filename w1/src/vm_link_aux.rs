/// Additional VM methods: invoke and call_function.

use crate::exec_call::{Frame, Vm};
use crate::func_instance::FuncInstance;
use crate::trap::Trap;
use crate::values::Value;

impl Vm {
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
            FuncInstance::Host {
                type_idx,
                module_idx,
                host_index,
                name,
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
                let param_count = func_type.params.len();
                if args.len() != param_count {
                    return Err(Trap::Other(format!(
                        "host function '{}': expected {} args, got {}",
                        name, param_count, args.len()
                    )));
                }
                let host_fn = self
                    .host_funcs
                    .get(host_index as usize)
                    .ok_or_else(|| {
                        Trap::Other(format!("host function '{}' not registered", name))
                    })?;
                let results = host_fn(&args)?;
                if results.len() != return_arity {
                    return Err(Trap::Other(format!(
                        "host function '{}': expected {} results, got {}",
                        name, return_arity, results.len()
                    )));
                }
                Ok(results)
            }
        }
    }

    /// Call a function by its store-level address.
    pub(crate) fn call_function(&mut self, func_addr: u32) -> Result<(), Trap> {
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
            FuncInstance::Host {
                type_idx,
                module_idx,
                host_index,
                name,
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
                    return Err(Trap::Other("stack underflow on host call".into()));
                }
                let args = self.stack.split_off(self.stack.len() - param_count);
                let host_fn = self
                    .host_funcs
                    .get(host_index as usize)
                    .ok_or_else(|| {
                        Trap::Other(format!("host function '{}' not registered", name))
                    })?;
                let results = host_fn(&args)?;
                if results.len() != return_arity {
                    return Err(Trap::Other(format!(
                        "host function '{}': expected {} results, got {}",
                        name, return_arity, results.len()
                    )));
                }
                self.stack.extend(results);
                Ok(())
            }
        }
    }
}
