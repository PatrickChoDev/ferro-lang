//! Shared intermediate representations across the Ferro toolchain.

use serde::{Deserialize, Serialize};

pub mod types {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub enum Type {
        Unit,
        Bool,
        Int,
        Float,
        String,
        Bytes,
        Struct(String),
        Class(String),
        Actor(String),
        Future(Box<Type>),
        Result(Box<Type>, Box<Type>),
        Unknown,
    }
}

pub mod symbols {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct SymbolId(pub u32);

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct ModuleId(pub u32);
}

pub mod bytecode {
    use serde::{Deserialize, Serialize};

    use super::types::Type;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct Instruction {
        pub opcode: Opcode,
        pub operands: Vec<Operand>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub enum Opcode {
        Nop,
        LoadConst,
        Call,
        Return,
        Await,
        Spawn,
        Jump,
        JumpIfFalse,
        StructInit,
        ClassInit,
        ActorInit,
        Unknown,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub enum Operand {
        Int(i64),
        Float(f64),
        String(String),
        Register(u16),
        Offset(i32),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Function {
        pub name: String,
        pub params: Vec<Type>,
        pub result: Type,
        pub body: Vec<Instruction>,
    }

    impl Default for Function {
        fn default() -> Self {
            Self {
                name: String::new(),
                params: Vec::new(),
                result: Type::Unit,
                body: Vec::new(),
            }
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize, Default)]
    pub struct Module {
        pub name: String,
        pub functions: Vec<Function>,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Program {
    pub modules: Vec<bytecode::Module>,
}
