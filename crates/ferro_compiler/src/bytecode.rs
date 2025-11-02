use ferro_ir::bytecode::{Function as BytecodeFunction, Instruction, Module as BytecodeModule};
use ferro_ir::bytecode::{Opcode, Operand};
use ferro_parser::ast::{self};

use crate::semantic::{FunctionInfo, SemanticModule};

pub fn emit_bytecode(module: &SemanticModule, ast: &ast::Module) -> BytecodeModule {
    let mut bytecode = BytecodeModule {
        name: module.name.clone(),
        functions: Vec::new(),
    };

    for function in &module.functions {
        let ast_func = ast
            .items
            .iter()
            .find_map(|item| match &item.kind {
                ast::ItemKind::Function(func) if func.name.name == function.name => Some(func),
                _ => None,
            })
            .expect("semantic function should have AST counterpart");

        let body = emit_function_body(ast_func, function);
        bytecode.functions.push(BytecodeFunction {
            name: function.name.clone(),
            params: function.param_types.clone(),
            result: function.return_type.clone(),
            body,
        });
    }

    bytecode
}

fn emit_function_body(function: &ast::FunctionDecl, _info: &FunctionInfo) -> Vec<Instruction> {
    let mut builder = BytecodeBuilder::new();
    for statement in &function.body.statements {
        emit_statement(statement, &mut builder);
    }
    builder.emit(Opcode::Return, vec![]);
    builder.finish()
}

fn emit_statement(statement: &ast::Statement, builder: &mut BytecodeBuilder) {
    use ast::Statement::*;
    match statement {
        Expression(expr) => {
            emit_expression(expr, builder);
        }
        Return(ret) => {
            if let Some(expr) = &ret.value {
                emit_expression(expr, builder);
            }
            builder.emit(Opcode::Return, vec![]);
        }
        Let(_) | For(_) | Match(_) | Spawn(_) | Try(_) | Block(_) => {
            builder.emit(Opcode::Nop, vec![]);
        }
    }
}

fn emit_expression(expr: &ast::Expression, builder: &mut BytecodeBuilder) {
    use ast::ExpressionKind::*;
    match &expr.kind {
        Literal(lit) => match lit {
            ast::Literal::Integer(value, _) => {
                let value = value.parse::<i64>().unwrap_or_default();
                builder.emit(Opcode::LoadConst, vec![Operand::Int(value)]);
            }
            ast::Literal::Float(value, _) => {
                let value = value.parse::<f64>().unwrap_or_default();
                builder.emit(Opcode::LoadConst, vec![Operand::Float(value)]);
            }
            ast::Literal::String(value, _) => {
                builder.emit(Opcode::LoadConst, vec![Operand::String(value.clone())]);
            }
            ast::Literal::Boolean(value, _) => {
                builder.emit(
                    Opcode::LoadConst,
                    vec![Operand::Int(if *value { 1 } else { 0 })],
                );
            }
        },
        Path(_) => {
            builder.emit(Opcode::Unknown, vec![]);
        }
        Call { .. }
        | Member { .. }
        | Index { .. }
        | Unary { .. }
        | Binary { .. }
        | Assignment { .. }
        | Await(_)
        | Async(_)
        | List(_) => {
            builder.emit(Opcode::Unknown, vec![]);
        }
    }
}

struct BytecodeBuilder {
    instructions: Vec<Instruction>,
}

impl BytecodeBuilder {
    fn new() -> Self {
        Self {
            instructions: Vec::new(),
        }
    }

    fn emit(&mut self, opcode: Opcode, operands: Vec<Operand>) {
        self.instructions.push(Instruction { opcode, operands });
    }

    fn finish(self) -> Vec<Instruction> {
        self.instructions
    }
}
