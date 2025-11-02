//! Ferro virtual machine runtime and actor scheduler.

use std::collections::HashMap;
use std::fmt;

use anyhow::{Result, bail};
use ferro_ir::bytecode;
use tokio::runtime::Runtime;

mod executor;
mod value;

pub use executor::BytecodeExecutor;
pub use value::Value;

pub struct Vm {
    modules: HashMap<String, bytecode::Module>,
    runtime: Runtime,
}

impl Vm {
    pub fn new() -> Result<Self> {
        let runtime = Runtime::new()?;
        Ok(Self {
            modules: HashMap::new(),
            runtime,
        })
    }

    pub fn load_module(&mut self, module: bytecode::Module) {
        self.modules.insert(module.name.clone(), module);
    }

    /// Execute a module function as the program entry point.
    pub fn execute_entry(&self, module_name: &str, function: &str) -> Result<ExecutionResult> {
        let module = self
            .modules
            .get(module_name)
            .ok_or_else(|| anyhow::anyhow!("module `{module_name}` not loaded"))?;

        let func = module
            .functions
            .iter()
            .find(|f| f.name == function)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "function `{function}` missing from module `{}`",
                    module.name
                )
            })?;

        if func.body.is_empty() {
            bail!(
                "function `{}` has no bytecode; compiler lowering not implemented yet",
                function
            );
        }

        let mut executor = executor::BytecodeExecutor::new(func);
        let value = executor.run()?;
        Ok(ExecutionResult::Finished(value))
    }

    /// Run an async task inside the VM runtime.
    pub fn block_on<F, T>(&self, fut: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        self.runtime.block_on(fut)
    }
}

impl fmt::Debug for Vm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Vm")
            .field("modules", &self.modules.keys().collect::<Vec<_>>())
            .finish()
    }
}

#[derive(Debug)]
pub enum ExecutionResult {
    Finished(Value),
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferro_ir::bytecode::{Function, Instruction, Module, Opcode, Operand};
    use ferro_ir::types::Type;

    #[test]
    fn executes_constant_function() {
        let module = Module {
            name: "test".to_string(),
            functions: vec![Function {
                name: "answer".to_string(),
                params: Vec::new(),
                result: Type::Int,
                body: vec![
                    Instruction {
                        opcode: Opcode::LoadConst,
                        operands: vec![Operand::Int(42)],
                    },
                    Instruction {
                        opcode: Opcode::Return,
                        operands: Vec::new(),
                    },
                ],
            }],
        };

        let module_name = module.name.clone();
        let mut vm = Vm::new().expect("vm");
        vm.load_module(module);
        match vm.execute_entry(&module_name, "answer").expect("exec") {
            ExecutionResult::Finished(Value::Int(v)) => assert_eq!(v, 42),
            other => panic!("unexpected result {other:?}"),
        }
    }
}
