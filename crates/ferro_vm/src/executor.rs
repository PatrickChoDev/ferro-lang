use std::collections::VecDeque;

use anyhow::{Result, anyhow};
use ferro_ir::bytecode::{Function as BytecodeFunction, Instruction, Opcode, Operand};

use crate::value::Value;

pub struct BytecodeExecutor {
    frame: ExecutionFrame,
}

impl BytecodeExecutor {
    pub fn new(function: &BytecodeFunction) -> Self {
        Self {
            frame: ExecutionFrame::new(function),
        }
    }

    pub fn run(&mut self) -> Result<Value> {
        loop {
            let instruction = self
                .frame
                .fetch()
                .ok_or_else(|| anyhow!("missing bytecode instructions"))?;
            match instruction.opcode {
                Opcode::Nop => {}
                Opcode::LoadConst => {
                    let value = self.decode_constant(&instruction.operands)?;
                    self.frame.push(value);
                }
                Opcode::Return => {
                    let value = self.frame.pop().unwrap_or(Value::Unit);
                    return Ok(value);
                }
                Opcode::Call | Opcode::Await | Opcode::Spawn => {
                    // Future expansion: call/await/spawn support.
                    return Err(anyhow!(
                        "opcode {:?} not yet implemented",
                        instruction.opcode
                    ));
                }
                Opcode::Jump | Opcode::JumpIfFalse => {
                    return Err(anyhow!("control flow opcodes not yet implemented"));
                }
                Opcode::StructInit | Opcode::ClassInit | Opcode::ActorInit => {
                    return Err(anyhow!("initializers not yet implemented"));
                }
                Opcode::Unknown => {
                    return Err(anyhow!("encountered unknown opcode"));
                }
            }
        }
    }

    fn decode_constant(&self, operands: &[Operand]) -> Result<Value> {
        let operand = operands.get(0).ok_or_else(|| anyhow!("missing operand"))?;
        let value = match operand {
            Operand::Int(i) => Value::Int(*i),
            Operand::Float(f) => Value::Float(*f),
            Operand::String(s) => Value::String(s.clone()),
            Operand::Register(_) | Operand::Offset(_) => {
                return Err(anyhow!("unsupported operand for LoadConst"));
            }
        };
        Ok(value)
    }
}

pub struct ExecutionFrame {
    stack: Vec<Value>,
    instructions: VecDeque<Instruction>,
}

impl ExecutionFrame {
    pub fn new(function: &BytecodeFunction) -> Self {
        Self {
            stack: Vec::new(),
            instructions: VecDeque::from(function.body.clone()),
        }
    }

    fn fetch(&mut self) -> Option<Instruction> {
        self.instructions.pop_front()
    }

    fn push(&mut self, value: Value) {
        self.stack.push(value);
    }

    fn pop(&mut self) -> Option<Value> {
        self.stack.pop()
    }
}
