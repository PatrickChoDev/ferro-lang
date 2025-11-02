//! Ferro compiler frontend and semantic lowering pipeline.

mod bytecode;
mod semantic;

use ferro_ir::bytecode::Module as BytecodeModule;
use ferro_parser::{ParseOptions, parse_module};
use ferro_tools::diagnostics::Diagnostic;
use ferro_tools::source::SourceFile;

pub use semantic::{FunctionInfo, SemanticModule};

#[derive(Debug, Default)]
pub struct Compiler {
    parse_options: ParseOptions,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            parse_options: ParseOptions::default(),
        }
    }

    pub fn with_parse_options(mut self, options: ParseOptions) -> Self {
        self.parse_options = options;
        self
    }

    /// Compile a single source file into a bytecode module with semantic metadata.
    pub fn compile_source(&self, source: &SourceFile) -> CompileOutput {
        let parse_output = parse_module(source, &self.parse_options);
        let semantic = semantic::analyze(&parse_output.module);
        let mut diagnostics = parse_output.diagnostics;
        diagnostics.extend(semantic.diagnostics.clone());
        let bytecode = bytecode::emit_bytecode(&semantic, &parse_output.module);

        CompileOutput {
            bytecode,
            semantic,
            diagnostics,
        }
    }
}

#[derive(Debug)]
pub struct CompileOutput {
    pub bytecode: BytecodeModule,
    pub semantic: SemanticModule,
    pub diagnostics: Vec<Diagnostic>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferro_ir::bytecode::Opcode;
    use ferro_ir::types::Type;
    use ferro_tools::diagnostics::Severity;

    #[test]
    fn compile_function_with_inferred_params() {
        let source_text = r#"
            fn add(lhs, rhs: int) {
                return lhs + rhs
            }
        "#;
        let source = SourceFile::new("add.ferro", source_text);
        let compiler = Compiler::new();
        let output = compiler.compile_source(&source);
        assert!(
            output
                .diagnostics
                .iter()
                .all(|d| matches!(d.severity, Severity::Hint | Severity::Info)),
            "{:?}",
            output.diagnostics
        );
        assert_eq!(output.semantic.functions.len(), 1);
        let func = &output.semantic.functions[0];
        assert_eq!(func.name, "add");
        assert_eq!(func.param_types.len(), 2);
        assert_eq!(func.param_types[0], Type::Unknown);
        assert_eq!(func.param_types[1], Type::Int);
        assert_eq!(func.return_type, Type::Unknown);

        let bytecode_func = &output.bytecode.functions[0];
        assert_eq!(bytecode_func.params, func.param_types);
        assert_eq!(bytecode_func.result, func.return_type);
    }

    #[test]
    fn compile_future_result_types() {
        let source_text = r#"
            fn fetch() -> Future[Result[str, int]] {
                return async { return Err(1) }
            }
        "#;
        let source = SourceFile::new("fetch.ferro", source_text);
        let compiler = Compiler::new();
        let output = compiler.compile_source(&source);
        assert!(
            output
                .diagnostics
                .iter()
                .all(|d| !matches!(d.severity, Severity::Error | Severity::Warning)),
            "{:?}",
            output.diagnostics
        );
        let func = &output.semantic.functions[0];
        assert_eq!(
            func.return_type,
            Type::Future(Box::new(Type::Result(
                Box::new(Type::String),
                Box::new(Type::Int)
            )))
        );
    }

    #[test]
    fn bytecode_emits_literal_return() {
        let source_text = r#"
            fn answer() {
                42
            }
        "#;
        let source = SourceFile::new("answer.ferro", source_text);
        let compiler = Compiler::new();
        let output = compiler.compile_source(&source);
        let func = &output.bytecode.functions[0];
        assert_eq!(func.body.len(), 2);
        assert_eq!(func.body[0].opcode, Opcode::LoadConst);
        assert_eq!(func.body[1].opcode, Opcode::Return);
    }
}
