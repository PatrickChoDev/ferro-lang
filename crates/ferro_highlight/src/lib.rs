//! Syntax highlighting metadata generation for Ferro.

use anyhow::Result;
use ferro_parser::{ParseOptions, parse_module};
use ferro_tools::diagnostics::Diagnostic;
use ferro_tools::source::SourceFile;

#[derive(Debug, Default)]
pub struct SyntaxHighlighter {
    options: ParseOptions,
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn analyze(&self, source: &SourceFile) -> Result<HighlightReport> {
        let parse = parse_module(source, &self.options);
        let mut scopes = Vec::new();

        for item in &parse.module.items {
            use ferro_parser::ast::ItemKind;

            let scope = match &item.kind {
                ItemKind::Import(_) => "meta.import",
                ItemKind::Struct(_) => "entity.name.type.struct",
                ItemKind::Class(_) => "entity.name.type.class",
                ItemKind::Actor(_) => "entity.name.type.actor",
                ItemKind::Function(_) => "entity.name.function",
                ItemKind::Ffi(_) => "storage.modifier.extern",
                ItemKind::Statement(_) => "meta.statement",
                ItemKind::Unknown => "invalid.illegal",
            };

            scopes.push(HighlightToken {
                scope: scope.to_string(),
                span_start: item.span.start,
                span_end: item.span.end,
            });
        }

        Ok(HighlightReport {
            scopes,
            diagnostics: parse.diagnostics,
        })
    }
}

#[derive(Debug, Clone)]
pub struct HighlightToken {
    pub scope: String,
    pub span_start: usize,
    pub span_end: usize,
}

#[derive(Debug)]
pub struct HighlightReport {
    pub scopes: Vec<HighlightToken>,
    pub diagnostics: Vec<Diagnostic>,
}
