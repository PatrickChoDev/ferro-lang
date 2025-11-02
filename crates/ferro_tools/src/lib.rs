//! Shared utilities and infrastructure used across Ferro crates.

pub mod diagnostics {
    use std::fmt;

    /// A half-open byte span within a source file.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Span {
        pub start: usize,
        pub end: usize,
    }

    impl Span {
        pub const fn new(start: usize, end: usize) -> Self {
            Self { start, end }
        }

        pub fn merge(self, other: Span) -> Span {
            Span {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Severity {
        Error,
        Warning,
        Info,
        Hint,
    }

    /// Structured diagnostic information shared across the toolchain.
    #[derive(Debug, Clone)]
    pub struct Diagnostic {
        pub severity: Severity,
        pub message: String,
        pub span: Option<Span>,
        pub notes: Vec<String>,
    }

    impl Diagnostic {
        pub fn new(severity: Severity, message: impl Into<String>) -> Self {
            Self {
                severity,
                message: message.into(),
                span: None,
                notes: Vec::new(),
            }
        }

        pub fn with_span(mut self, span: Span) -> Self {
            self.span = Some(span);
            self
        }

        pub fn with_note(mut self, note: impl Into<String>) -> Self {
            self.notes.push(note.into());
            self
        }
    }

    impl fmt::Display for Diagnostic {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{:?}: {}", self.severity, self.message)?;
            if let Some(span) = self.span {
                write!(f, " @{}..{}", span.start, span.end)?;
            }
            for note in &self.notes {
                write!(f, "\n  note: {}", note)?;
            }
            Ok(())
        }
    }

    impl std::error::Error for Diagnostic {}

    /// Helpers for aggregating diagnostics.
    #[derive(Debug, Default, Clone)]
    pub struct DiagnosticSink {
        pub diagnostics: Vec<Diagnostic>,
    }

    impl DiagnosticSink {
        pub fn push(&mut self, diagnostic: Diagnostic) {
            self.diagnostics.push(diagnostic);
        }

        pub fn is_empty(&self) -> bool {
            self.diagnostics.is_empty()
        }
    }
}

pub mod source {
    use std::sync::Arc;

    use crate::diagnostics::Span;

    /// Atomically reference-counted source buffer.
    #[derive(Debug, Clone)]
    pub struct SourceFile {
        pub name: Arc<str>,
        pub text: Arc<str>,
    }

    impl SourceFile {
        pub fn new(name: impl Into<Arc<str>>, text: impl Into<Arc<str>>) -> Self {
            Self {
                name: name.into(),
                text: text.into(),
            }
        }

        pub fn slice(&self, span: Span) -> &str {
            &self.text[span.start..span.end]
        }
    }
}
