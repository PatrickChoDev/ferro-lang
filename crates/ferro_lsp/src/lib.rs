//! Ferro language server implementation.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use ferro_compiler::Compiler;
use ferro_tools::diagnostics::{Diagnostic as FerroDiagnostic, Severity, Span};
use ferro_tools::source::SourceFile;
use tokio::io::{stdin, stdout};
use tokio::sync::RwLock;
use tower_lsp::jsonrpc::Result as LspResult;
use tower_lsp::lsp_types::{
    Diagnostic as LspDiagnostic, DiagnosticSeverity, InitializeParams, InitializeResult,
    MessageType, Position, Range, ServerCapabilities, TextDocumentSyncCapability,
    TextDocumentSyncKind, TextDocumentSyncOptions, Url,
};
use tower_lsp::{Client, LanguageServer, LspService, Server};

#[derive(Debug, Default)]
struct DocumentState {
    _text: String,
}

#[derive(Debug)]
pub struct Backend {
    client: Client,
    compiler: Compiler,
    documents: RwLock<HashMap<Url, DocumentState>>,
}

impl Backend {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            compiler: Compiler::new(),
            documents: RwLock::new(HashMap::new()),
        }
    }

    async fn update_document(&self, uri: &Url, text: String) -> Result<()> {
        {
            let mut docs = self.documents.write().await;
            docs.insert(
                uri.clone(),
                DocumentState {
                    _text: text.clone(),
                },
            );
        }

        let diagnostics = self.compile(uri, &text)?;
        self.client
            .publish_diagnostics(
                uri.clone(),
                diagnostics,
                None, // version
            )
            .await;

        Ok(())
    }

    fn compile(&self, uri: &Url, text: &str) -> Result<Vec<LspDiagnostic>> {
        let source = SourceFile::new(
            Arc::<str>::from(uri.to_string()),
            Arc::<str>::from(text.to_owned()),
        );
        let output = self.compiler.compile_source(&source);
        Ok(map_diagnostics(&output.diagnostics, text))
    }

    async fn remove_document(&self, uri: &Url) {
        let mut docs = self.documents.write().await;
        docs.remove(uri);
        self.client
            .publish_diagnostics(uri.clone(), Vec::new(), None)
            .await;
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _params: InitializeParams) -> LspResult<InitializeResult> {
        let sync_options = TextDocumentSyncOptions {
            open_close: Some(true),
            change: Some(TextDocumentSyncKind::FULL),
            will_save: Some(false),
            will_save_wait_until: Some(false),
            save: None,
        };

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Options(sync_options)),
                ..ServerCapabilities::default()
            },
            server_info: None,
        })
    }

    async fn initialized(&self, _: tower_lsp::lsp_types::InitializedParams) {
        let _ = self
            .client
            .log_message(MessageType::INFO, "Ferro language server ready.")
            .await;
    }

    async fn shutdown(&self) -> LspResult<()> {
        Ok(())
    }

    async fn did_open(&self, params: tower_lsp::lsp_types::DidOpenTextDocumentParams) {
        if let Err(err) = self
            .update_document(&params.text_document.uri, params.text_document.text)
            .await
        {
            let _ = self
                .client
                .log_message(MessageType::ERROR, err.to_string())
                .await;
        }
    }

    async fn did_change(&self, params: tower_lsp::lsp_types::DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.into_iter().last() {
            match self
                .update_document(&params.text_document.uri, change.text)
                .await
            {
                Ok(_) => {}
                Err(err) => {
                    let _ = self
                        .client
                        .log_message(MessageType::ERROR, err.to_string())
                        .await;
                }
            }
        }
    }

    async fn did_close(&self, params: tower_lsp::lsp_types::DidCloseTextDocumentParams) {
        self.remove_document(&params.text_document.uri).await;
    }
}

fn map_diagnostics(diags: &[FerroDiagnostic], text: &str) -> Vec<LspDiagnostic> {
    diags
        .iter()
        .map(|diag| {
            let range = diag
                .span
                .map(|span| span_to_range(text, span))
                .unwrap_or_else(|| Range::new(Position::new(0, 0), Position::new(0, 0)));

            let message = if diag.notes.is_empty() {
                diag.message.clone()
            } else {
                format!("{}\n{}", diag.message, diag.notes.join("\n"))
            };

            LspDiagnostic {
                range,
                severity: lsp_severity(diag.severity),
                code: None,
                code_description: None,
                source: Some("ferro".to_string()),
                message,
                related_information: None,
                tags: None,
                data: None,
            }
        })
        .collect()
}

fn lsp_severity(severity: Severity) -> Option<DiagnosticSeverity> {
    match severity {
        Severity::Error => Some(DiagnosticSeverity::ERROR),
        Severity::Warning => Some(DiagnosticSeverity::WARNING),
        Severity::Info => Some(DiagnosticSeverity::INFORMATION),
        Severity::Hint => Some(DiagnosticSeverity::HINT),
    }
}

fn span_to_range(text: &str, span: Span) -> Range {
    let start = offset_to_position(text, span.start);
    let end = offset_to_position(text, span.end);
    Range::new(start, end)
}

fn offset_to_position(text: &str, offset: usize) -> Position {
    let mut line = 0u32;
    let mut col = 0u32;
    let mut count = 0usize;

    for ch in text.chars() {
        if count >= offset {
            break;
        }
        count += ch.len_utf8();
        if ch == '\n' {
            line += 1;
            col = 0;
        } else {
            col += 1;
        }
    }

    Position::new(line, col)
}

/// Run the language server over stdio.
pub async fn run_stdio() -> Result<()> {
    let (service, socket) = LspService::new(|client| Backend::new(client));
    Server::new(stdin(), stdout(), socket).serve(service).await;
    Ok(())
}
