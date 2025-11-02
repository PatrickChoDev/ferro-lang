//! Ferro language lexer, parser, and AST definitions.

use ferro_tools::diagnostics::{Diagnostic, DiagnosticSink};
use ferro_tools::source::SourceFile;

pub mod ast {
    use ferro_tools::diagnostics::Span;

    #[derive(Debug, Clone)]
    pub struct Module {
        pub header: Option<ModuleHeader>,
        pub items: Vec<Item>,
        pub span: Span,
    }

    impl Default for Module {
        fn default() -> Self {
            Self {
                header: None,
                items: Vec::new(),
                span: Span::new(0, 0),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct ModuleHeader {
        pub path: ModulePath,
        pub version: Option<String>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct ModulePath {
        pub segments: Vec<Identifier>,
        pub span: Span,
    }

    impl ModulePath {
        pub fn merge(&self, other: &ModulePath) -> ModulePath {
            let mut segments = self.segments.clone();
            segments.extend_from_slice(&other.segments);
            ModulePath {
                segments,
                span: self.span.merge(other.span),
            }
        }
    }

    impl Default for ModulePath {
        fn default() -> Self {
            Self {
                segments: Vec::new(),
                span: Span::new(0, 0),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Identifier {
        pub name: String,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct Item {
        pub kind: ItemKind,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub enum ItemKind {
        Import(ImportDecl),
        Struct(StructDecl),
        Class(ClassDecl),
        Actor(ActorDecl),
        Function(FunctionDecl),
        Ffi(FfiDecl),
        Statement(Statement),
        Unknown,
    }

    #[derive(Debug, Clone)]
    pub struct ImportDecl {
        pub path: ModulePath,
        pub version: Option<String>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct StructDecl {
        pub name: Identifier,
        pub fields: Vec<StructField>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct StructField {
        pub name: Identifier,
        pub ty: TypeExpr,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct ClassDecl {
        pub name: Identifier,
        pub members: Vec<ClassMember>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub enum ClassMember {
        Field(FieldDecl),
        Method(FunctionDecl),
    }

    #[derive(Debug, Clone)]
    pub struct ActorDecl {
        pub name: Identifier,
        pub members: Vec<ClassMember>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct FieldDecl {
        pub name: Identifier,
        pub ty: TypeExpr,
        pub initializer: Option<Expression>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct FunctionDecl {
        pub name: Identifier,
        pub params: Vec<Parameter>,
        pub return_type: Option<TypeExpr>,
        pub body: Block,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct FfiDecl {
        pub name: Identifier,
        pub params: Vec<Parameter>,
        pub return_type: Option<TypeExpr>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct Parameter {
        pub name: Identifier,
        pub ty: Option<TypeExpr>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct TypeExpr {
        pub path: ModulePath,
        pub generics: Vec<TypeExpr>,
        pub span: Span,
    }

    impl TypeExpr {
        pub fn new(path: ModulePath) -> Self {
            let span = path.span;
            Self {
                path,
                generics: Vec::new(),
                span,
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Block {
        pub statements: Vec<Statement>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub enum Statement {
        Let(LetStatement),
        Return(ReturnStatement),
        For(ForStatement),
        Match(MatchStatement),
        Spawn(SpawnStatement),
        Try(TryStatement),
        Block(Block),
        Expression(Expression),
    }

    impl Statement {
        pub fn span(&self) -> Span {
            match self {
                Statement::Let(stmt) => stmt.span,
                Statement::Return(stmt) => stmt.span,
                Statement::For(stmt) => stmt.span,
                Statement::Match(stmt) => stmt.span,
                Statement::Spawn(stmt) => stmt.span,
                Statement::Try(stmt) => stmt.span,
                Statement::Block(block) => block.span,
                Statement::Expression(expr) => expr.span,
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct LetStatement {
        pub pattern: Pattern,
        pub ty: Option<TypeExpr>,
        pub value: Expression,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct ReturnStatement {
        pub value: Option<Expression>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct ForStatement {
        pub pattern: Pattern,
        pub iterable: Expression,
        pub body: Block,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct MatchStatement {
        pub scrutinee: Expression,
        pub arms: Vec<MatchArm>,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct MatchArm {
        pub pattern: Pattern,
        pub body: MatchArmBody,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub enum MatchArmBody {
        Block(Block),
        Expression(Expression),
    }

    #[derive(Debug, Clone)]
    pub struct SpawnStatement {
        pub task: Expression,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub struct TryStatement {
        pub body: Block,
        pub error: Pattern,
        pub handler: Block,
        pub span: Span,
    }

    #[derive(Debug, Clone)]
    pub enum Pattern {
        Wildcard(Span),
        Identifier(Identifier),
        Literal(Literal),
    }

    impl Pattern {
        pub fn span(&self) -> Span {
            match self {
                Pattern::Wildcard(span) => *span,
                Pattern::Identifier(ident) => ident.span,
                Pattern::Literal(lit) => lit.span(),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Expression {
        pub span: Span,
        pub kind: ExpressionKind,
    }

    impl Expression {
        pub fn new(span: Span, kind: ExpressionKind) -> Self {
            Self { span, kind }
        }
    }

    #[derive(Debug, Clone)]
    pub enum ExpressionKind {
        Path(ModulePath),
        Literal(Literal),
        Call {
            callee: Box<Expression>,
            arguments: Vec<Expression>,
        },
        Member {
            receiver: Box<Expression>,
            member: Identifier,
        },
        Index {
            target: Box<Expression>,
            index: Box<Expression>,
        },
        Unary {
            op: UnaryOperator,
            operand: Box<Expression>,
        },
        Binary {
            op: BinaryOperator,
            left: Box<Expression>,
            right: Box<Expression>,
        },
        Assignment {
            target: Box<Expression>,
            op: AssignmentOperator,
            value: Box<Expression>,
        },
        Await(Box<Expression>),
        Async(Block),
        List(Vec<Expression>),
    }

    #[derive(Debug, Clone, Copy)]
    pub enum UnaryOperator {
        Neg,
        Not,
    }

    #[derive(Debug, Clone, Copy)]
    pub enum BinaryOperator {
        Or,
        And,
        Equal,
        NotEqual,
        Less,
        LessEqual,
        Greater,
        GreaterEqual,
        Add,
        Sub,
        Mul,
        Div,
        Mod,
    }

    #[derive(Debug, Clone, Copy)]
    pub enum AssignmentOperator {
        Assign,
        AddAssign,
        SubAssign,
        MulAssign,
        DivAssign,
        ModAssign,
    }

    #[derive(Debug, Clone)]
    pub enum Literal {
        Integer(String, Span),
        Float(String, Span),
        String(String, Span),
        Boolean(bool, Span),
    }

    impl Literal {
        pub fn span(&self) -> Span {
            match self {
                Literal::Integer(_, span)
                | Literal::Float(_, span)
                | Literal::String(_, span)
                | Literal::Boolean(_, span) => *span,
            }
        }
    }
}

pub mod tokens {
    use ferro_tools::diagnostics::Span;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Keyword {
        Module,
        Import,
        Export,
        Struct,
        Class,
        Actor,
        Fn,
        Async,
        Await,
        Let,
        Var,
        Return,
        Match,
        Try,
        Catch,
        Spawn,
        For,
        In,
        True,
        False,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TokenKind {
        Identifier,
        Integer,
        Float,
        String,
        Keyword(Keyword),
        LBrace,
        RBrace,
        LParen,
        RParen,
        LBracket,
        RBracket,
        Comma,
        Dot,
        Colon,
        Semicolon,
        Arrow,
        FatArrow,
        Plus,
        Minus,
        Star,
        Slash,
        Percent,
        PlusEq,
        MinusEq,
        StarEq,
        SlashEq,
        PercentEq,
        Eq,
        EqEq,
        Bang,
        BangEq,
        Lt,
        LtEq,
        Gt,
        GtEq,
        AmpAmp,
        PipePipe,
        Question,
        At,
        Unknown,
        Eof,
    }

    #[derive(Debug, Clone)]
    pub struct Token {
        pub kind: TokenKind,
        pub span: Span,
    }
}

pub mod lexer {
    use ferro_tools::diagnostics::{Diagnostic, DiagnosticSink, Severity, Span};
    use ferro_tools::source::SourceFile;

    use super::tokens::{Keyword, Token, TokenKind};

    pub fn lex(source: &SourceFile, sink: &mut DiagnosticSink) -> Vec<Token> {
        let mut lexer = Lexer::new(source, sink);
        lexer.lex_all()
    }

    struct Lexer<'a> {
        source: &'a SourceFile,
        input: &'a str,
        bytes: &'a [u8],
        pos: usize,
        sink: &'a mut DiagnosticSink,
    }

    impl<'a> Lexer<'a> {
        fn new(source: &'a SourceFile, sink: &'a mut DiagnosticSink) -> Self {
            Self {
                source,
                input: &source.text,
                bytes: source.text.as_bytes(),
                pos: 0,
                sink,
            }
        }

        fn lex_all(&mut self) -> Vec<Token> {
            let mut tokens = Vec::new();
            loop {
                self.skip_trivia();
                if self.is_eof() {
                    tokens.push(Token {
                        kind: TokenKind::Eof,
                        span: Span::new(self.pos, self.pos),
                    });
                    break;
                }

                let token = match self.current_char() {
                    '{' => Some(self.single(TokenKind::LBrace)),
                    '}' => Some(self.single(TokenKind::RBrace)),
                    '(' => Some(self.single(TokenKind::LParen)),
                    ')' => Some(self.single(TokenKind::RParen)),
                    '[' => Some(self.single(TokenKind::LBracket)),
                    ']' => Some(self.single(TokenKind::RBracket)),
                    ',' => Some(self.single(TokenKind::Comma)),
                    '.' => Some(self.single(TokenKind::Dot)),
                    ':' => Some(self.single(TokenKind::Colon)),
                    ';' => Some(self.single(TokenKind::Semicolon)),
                    '?' => Some(self.single(TokenKind::Question)),
                    '@' => Some(self.single(TokenKind::At)),
                    '+' => Some(self.consume_op(TokenKind::Plus, &[('=', TokenKind::PlusEq)])),
                    '-' => Some(self.lex_minus()),
                    '*' => Some(self.consume_op(TokenKind::Star, &[('=', TokenKind::StarEq)])),
                    '%' => {
                        Some(self.consume_op(TokenKind::Percent, &[('=', TokenKind::PercentEq)]))
                    }
                    '!' => Some(self.consume_op(TokenKind::Bang, &[('=', TokenKind::BangEq)])),
                    '=' => Some(self.lex_equals()),
                    '<' => Some(self.consume_op(TokenKind::Lt, &[('=', TokenKind::LtEq)])),
                    '>' => Some(self.consume_op(TokenKind::Gt, &[('=', TokenKind::GtEq)])),
                    '&' => self.consume_double('&', TokenKind::AmpAmp),
                    '|' => self.consume_double('|', TokenKind::PipePipe),
                    '/' => self.lex_slash(),
                    '"' => Some(self.lex_string()),
                    c if c.is_ascii_digit() => Some(self.lex_number()),
                    c if is_ident_start(c) => Some(self.lex_identifier_or_keyword()),
                    ch => {
                        let span = self.advance();
                        self.sink.push(
                            Diagnostic::new(
                                Severity::Warning,
                                format!("unrecognized character `{}`", ch.escape_default()),
                            )
                            .with_span(span),
                        );
                        None
                    }
                };

                if let Some(token) = token {
                    if token.kind != TokenKind::Unknown {
                        tokens.push(token);
                    }
                }
            }

            tokens
        }

        fn is_eof(&self) -> bool {
            self.pos >= self.bytes.len()
        }

        fn current_char(&self) -> char {
            self.input[self.pos..].chars().next().unwrap()
        }

        fn single(&mut self, kind: TokenKind) -> Token {
            let span = self.advance();
            Token { kind, span }
        }

        fn advance(&mut self) -> Span {
            let start = self.pos;
            if let Some((idx, ch)) = self.input[self.pos..].char_indices().next() {
                self.pos += idx + ch.len_utf8();
            } else {
                self.pos = self.bytes.len();
            }
            Span::new(start, self.pos)
        }

        fn consume_if(&mut self, expected: char) -> bool {
            if !self.is_eof() && self.current_char() == expected {
                self.advance();
                true
            } else {
                false
            }
        }

        fn consume_double(&mut self, expected: char, success: TokenKind) -> Option<Token> {
            let start = self.pos;
            self.advance();
            if self.consume_if(expected) {
                Some(Token {
                    kind: success,
                    span: Span::new(start, self.pos),
                })
            } else {
                self.sink.push(
                    Diagnostic::new(Severity::Error, "unexpected token")
                        .with_span(Span::new(start, self.pos)),
                );
                None
            }
        }

        fn consume_op(&mut self, base: TokenKind, variants: &[(char, TokenKind)]) -> Token {
            let start = self.pos;
            self.advance();
            for (ch, kind) in variants {
                if self.consume_if(*ch) {
                    return Token {
                        kind: *kind,
                        span: Span::new(start, self.pos),
                    };
                }
            }
            Token {
                kind: base,
                span: Span::new(start, self.pos),
            }
        }

        fn lex_minus(&mut self) -> Token {
            let start = self.pos;
            self.advance();
            if self.consume_if('>') {
                return Token {
                    kind: TokenKind::Arrow,
                    span: Span::new(start, self.pos),
                };
            }
            if self.consume_if('=') {
                return Token {
                    kind: TokenKind::MinusEq,
                    span: Span::new(start, self.pos),
                };
            }
            Token {
                kind: TokenKind::Minus,
                span: Span::new(start, self.pos),
            }
        }

        fn lex_equals(&mut self) -> Token {
            let start = self.pos;
            self.advance();
            if self.consume_if('>') {
                return Token {
                    kind: TokenKind::FatArrow,
                    span: Span::new(start, self.pos),
                };
            }
            if self.consume_if('=') {
                return Token {
                    kind: TokenKind::EqEq,
                    span: Span::new(start, self.pos),
                };
            }
            Token {
                kind: TokenKind::Eq,
                span: Span::new(start, self.pos),
            }
        }

        fn lex_slash(&mut self) -> Option<Token> {
            let start = self.pos;
            self.advance();
            if self.consume_if('/') {
                self.skip_line();
                return None;
            }
            if self.consume_if('*') {
                self.skip_block_comment(start);
                return None;
            }
            if self.consume_if('=') {
                return Some(Token {
                    kind: TokenKind::SlashEq,
                    span: Span::new(start, self.pos),
                });
            }
            Some(Token {
                kind: TokenKind::Slash,
                span: Span::new(start, self.pos),
            })
        }

        fn skip_line(&mut self) {
            while !self.is_eof() {
                let ch = self.current_char();
                self.advance();
                if ch == '\n' {
                    break;
                }
            }
        }

        fn skip_block_comment(&mut self, start: usize) {
            let mut depth = 1usize;
            while !self.is_eof() {
                let ch = self.current_char();
                if ch == '/' && self.peek_char() == Some('*') {
                    self.advance();
                    self.advance();
                    depth += 1;
                    continue;
                }
                if ch == '*' && self.peek_char() == Some('/') {
                    self.advance();
                    self.advance();
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                self.advance();
            }
            if depth != 0 {
                self.sink.push(
                    Diagnostic::new(Severity::Error, "unterminated block comment")
                        .with_span(Span::new(start, self.pos)),
                );
            }
        }

        fn peek_char(&self) -> Option<char> {
            let mut iter = self.input[self.pos..].chars();
            iter.next()?;
            iter.next()
        }

        fn lex_string(&mut self) -> Token {
            let start = self.pos;
            self.advance(); // opening quote
            while !self.is_eof() {
                let ch = self.current_char();
                self.advance();
                if ch == '"' {
                    break;
                }
                if ch == '\\' {
                    if self.is_eof() {
                        break;
                    }
                    self.advance();
                }
            }
            if self.bytes.get(self.pos - 1) != Some(&b'"') {
                self.sink.push(
                    Diagnostic::new(Severity::Error, "unterminated string literal")
                        .with_span(Span::new(start, self.pos)),
                );
            }
            Token {
                kind: TokenKind::String,
                span: Span::new(start, self.pos),
            }
        }

        fn lex_number(&mut self) -> Token {
            let start = self.pos;
            self.consume_digits();
            let mut is_float = false;
            if !self.is_eof() && self.current_char() == '.' {
                if self
                    .peek_char()
                    .map(|c| c.is_ascii_digit())
                    .unwrap_or(false)
                {
                    is_float = true;
                    self.advance();
                    self.consume_digits();
                }
            }
            if !self.is_eof() {
                if matches!(self.current_char(), 'e' | 'E') {
                    is_float = true;
                    self.advance();
                    if matches!(self.current_char(), '+' | '-') {
                        self.advance();
                    }
                    self.consume_digits();
                }
            }
            let kind = if is_float {
                TokenKind::Float
            } else {
                TokenKind::Integer
            };
            Token {
                kind,
                span: Span::new(start, self.pos),
            }
        }

        fn consume_digits(&mut self) {
            while !self.is_eof() && self.current_char().is_ascii_digit() {
                self.advance();
            }
        }

        fn lex_identifier_or_keyword(&mut self) -> Token {
            let start = self.pos;
            self.advance();
            while !self.is_eof() && is_ident_continue(self.current_char()) {
                self.advance();
            }
            let span = Span::new(start, self.pos);
            let text = &self.source.text[span.start..span.end];
            let kind = keyword_from(text).map_or(TokenKind::Identifier, TokenKind::Keyword);
            Token { kind, span }
        }

        fn skip_trivia(&mut self) {
            loop {
                if self.is_eof() {
                    break;
                }
                let ch = self.current_char();
                if ch.is_whitespace() {
                    self.advance();
                    continue;
                }
                if ch == '/' {
                    if self.peek_char() == Some('/') || self.peek_char() == Some('*') {
                        let _ = self.lex_slash();
                        continue;
                    }
                }
                if ch == '#' {
                    self.advance();
                    self.skip_line();
                    continue;
                }
                break;
            }
        }
    }

    fn keyword_from(text: &str) -> Option<Keyword> {
        match text {
            "module" => Some(Keyword::Module),
            "import" => Some(Keyword::Import),
            "export" => Some(Keyword::Export),
            "struct" => Some(Keyword::Struct),
            "class" => Some(Keyword::Class),
            "actor" => Some(Keyword::Actor),
            "fn" => Some(Keyword::Fn),
            "async" => Some(Keyword::Async),
            "await" => Some(Keyword::Await),
            "let" => Some(Keyword::Let),
            "var" => Some(Keyword::Var),
            "return" => Some(Keyword::Return),
            "match" => Some(Keyword::Match),
            "try" => Some(Keyword::Try),
            "catch" => Some(Keyword::Catch),
            "spawn" => Some(Keyword::Spawn),
            "for" => Some(Keyword::For),
            "in" => Some(Keyword::In),
            "true" => Some(Keyword::True),
            "false" => Some(Keyword::False),
            _ => None,
        }
    }

    fn is_ident_start(ch: char) -> bool {
        ch.is_ascii_alphabetic() || ch == '_'
    }

    fn is_ident_continue(ch: char) -> bool {
        ch.is_ascii_alphanumeric() || ch == '_'
    }
}

mod parser {
    use ferro_tools::diagnostics::{Diagnostic, DiagnosticSink, Severity, Span};
    use ferro_tools::source::SourceFile;

    use super::ast::*;
    use super::lexer;
    use super::tokens::{Keyword, Token, TokenKind};

    pub(crate) fn parse(
        source: &SourceFile,
        sink: &mut DiagnosticSink,
    ) -> (Module, Vec<Diagnostic>) {
        let tokens = lexer::lex(source, sink);
        let mut parser = Parser::new(source, tokens);
        let module = parser.parse_module();
        (module, parser.diagnostics)
    }

    struct Parser<'a> {
        source: &'a SourceFile,
        tokens: Vec<Token>,
        cursor: usize,
        diagnostics: Vec<Diagnostic>,
    }

    impl<'a> Parser<'a> {
        fn new(source: &'a SourceFile, tokens: Vec<Token>) -> Self {
            Self {
                source,
                tokens,
                cursor: 0,
                diagnostics: Vec::new(),
            }
        }

        fn parse_module(&mut self) -> Module {
            let mut module = Module {
                span: Span::new(0, self.source.text.len()),
                ..Module::default()
            };

            if self.at_keyword(Keyword::Module) {
                if let Some((header, mut body_items)) = self.parse_module_header() {
                    module.header = Some(header);
                    module.items.append(&mut body_items);
                }
            }

            module.items.extend(self.parse_items_until(TokenKind::Eof));
            module
        }

        fn parse_module_header(&mut self) -> Option<(ModuleHeader, Vec<Item>)> {
            let module_kw = self.expect_keyword(Keyword::Module)?;
            let path = self.parse_module_path()?;
            let version = if self.at_identifier("v") {
                self.bump();
                if self.at(TokenKind::String) {
                    let token = self.bump();
                    Some(self.slice(token.span).to_string())
                } else {
                    self.push_error("expected version string after `v`", self.current_span());
                    None
                }
            } else {
                None
            };
            self.expect(TokenKind::LBrace)?;
            let body_items = self.parse_items_until(TokenKind::RBrace);
            let end = self
                .expect(TokenKind::RBrace)
                .map(|tok| tok.span.end)
                .unwrap_or(path.span.end);

            let header = ModuleHeader {
                path,
                version,
                span: Span::new(module_kw.span.start, end),
            };

            Some((header, body_items))
        }

        fn parse_items_until(&mut self, terminator: TokenKind) -> Vec<Item> {
            let mut items = Vec::new();
            while !self.at(terminator) && !self.at(TokenKind::Eof) {
                match self.parse_item() {
                    Some(item) => items.push(item),
                    None => {
                        self.bump();
                    }
                }
            }
            items
        }

        fn parse_item(&mut self) -> Option<Item> {
            let kind = self.current_kind()?;
            match kind {
                TokenKind::Keyword(Keyword::Import) => self.parse_import().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Import(decl),
                }),
                TokenKind::Keyword(Keyword::Struct) => self.parse_struct().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Struct(decl),
                }),
                TokenKind::Keyword(Keyword::Class) => self.parse_class().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Class(decl),
                }),
                TokenKind::Keyword(Keyword::Actor) => self.parse_actor().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Actor(decl),
                }),
                TokenKind::Keyword(Keyword::Fn) => self.parse_function_decl().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Function(decl),
                }),
                TokenKind::At => self.parse_ffi().map(|decl| Item {
                    span: decl.span,
                    kind: ItemKind::Ffi(decl),
                }),
                TokenKind::Eof => None,
                _ => {
                    let current_span = self.current_span();
                    let checkpoint = self.cursor;
                    if let Some(statement) = self.parse_statement() {
                        return Some(Item {
                            span: statement.span(),
                            kind: ItemKind::Statement(statement),
                        });
                    }
                    self.cursor = checkpoint;
                    self.push_error("unexpected token at top level", current_span);
                    None
                }
            }
        }

        fn parse_import(&mut self) -> Option<ImportDecl> {
            let start = self.expect_keyword(Keyword::Import)?.span.start;
            let path = self.parse_module_path()?;
            let version = if self.at(TokenKind::String) {
                let token = self.bump();
                Some(self.slice(token.span).to_string())
            } else {
                None
            };
            self.optional_terminator();
            let end = self.previous_span().end;
            Some(ImportDecl {
                path,
                version,
                span: Span::new(start, end),
            })
        }

        fn parse_struct(&mut self) -> Option<StructDecl> {
            let start = self.expect_keyword(Keyword::Struct)?.span.start;
            let name = self.expect_identifier()?;
            self.expect(TokenKind::LBrace)?;
            let mut fields = Vec::new();
            while !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) {
                let field_name = self.expect_identifier()?;
                self.expect(TokenKind::Colon)?;
                let ty = self.parse_type()?;
                let span = field_name.span.merge(ty.span);
                fields.push(StructField {
                    name: field_name,
                    ty,
                    span,
                });
                self.consume_field_separator();
            }
            let end = self.expect(TokenKind::RBrace)?.span.end;
            Some(StructDecl {
                name,
                fields,
                span: Span::new(start, end),
            })
        }

        fn parse_class(&mut self) -> Option<ClassDecl> {
            let start = self.expect_keyword(Keyword::Class)?.span.start;
            let name = self.expect_identifier()?;
            self.expect(TokenKind::LBrace)?;
            let members = self.parse_class_members();
            let end = self.expect(TokenKind::RBrace)?.span.end;
            Some(ClassDecl {
                name,
                members,
                span: Span::new(start, end),
            })
        }

        fn parse_actor(&mut self) -> Option<ActorDecl> {
            let start = self.expect_keyword(Keyword::Actor)?.span.start;
            let name = self.expect_identifier()?;
            self.expect(TokenKind::LBrace)?;
            let members = self.parse_class_members();
            let end = self.expect(TokenKind::RBrace)?.span.end;
            Some(ActorDecl {
                name,
                members,
                span: Span::new(start, end),
            })
        }

        fn parse_class_members(&mut self) -> Vec<ClassMember> {
            let mut members = Vec::new();
            while !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) {
                if self.at_keyword(Keyword::Var) {
                    if let Some(field) = self.parse_field_decl() {
                        members.push(ClassMember::Field(field));
                    }
                    continue;
                }
                if self.at_keyword(Keyword::Fn) {
                    if let Some(function) = self.parse_function_decl() {
                        members.push(ClassMember::Method(function));
                    }
                    continue;
                }
                self.push_error("unrecognized class or actor member", self.current_span());
                self.bump();
            }
            members
        }

        fn parse_field_decl(&mut self) -> Option<FieldDecl> {
            let start = self.expect_keyword(Keyword::Var)?.span.start;
            let name = self.expect_identifier()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let initializer = if self.consume(TokenKind::Eq) {
                self.parse_expression()
            } else {
                None
            };
            self.optional_terminator();
            let end = self.previous_span().end;
            Some(FieldDecl {
                name,
                ty,
                initializer,
                span: Span::new(start, end),
            })
        }

        fn parse_function_decl(&mut self) -> Option<FunctionDecl> {
            let start = self.expect_keyword(Keyword::Fn)?.span.start;
            let name = self.expect_identifier()?;
            let params = self.parse_parameters()?;
            let return_type = if self.consume(TokenKind::Arrow) {
                self.parse_type()
            } else {
                None
            };
            let body = self.parse_block();
            let span = Span::new(start, body.span.end);
            Some(FunctionDecl {
                name,
                params,
                return_type,
                body,
                span,
            })
        }

        fn parse_ffi(&mut self) -> Option<FfiDecl> {
            let start = self.expect(TokenKind::At)?.span.start;
            let ident = self.expect_identifier()?;
            if ident.name != "ffi" {
                self.push_error("expected `ffi` after `@`", ident.span);
            }
            self.expect_keyword(Keyword::Fn)?;
            let name = self.expect_identifier()?;
            let params = self.parse_parameters()?;
            let return_type = if self.consume(TokenKind::Arrow) {
                self.parse_type()
            } else {
                None
            };
            self.optional_terminator();
            let end = self.previous_span().end;
            Some(FfiDecl {
                name,
                params,
                return_type,
                span: Span::new(start, end),
            })
        }

        fn parse_parameters(&mut self) -> Option<Vec<Parameter>> {
            self.expect(TokenKind::LParen)?;
            let mut params = Vec::new();
            while !self.at(TokenKind::RParen) && !self.at(TokenKind::Eof) {
                let name = self.expect_identifier()?;
                let ty = if self.consume(TokenKind::Colon) {
                    Some(self.parse_type()?)
                } else {
                    None
                };
                let span = ty
                    .as_ref()
                    .map(|ty| name.span.merge(ty.span))
                    .unwrap_or(name.span);
                params.push(Parameter { name, ty, span });
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::RParen)?;
            Some(params)
        }

        fn parse_block(&mut self) -> Block {
            let open = match self.expect(TokenKind::LBrace) {
                Some(token) => token,
                None => {
                    return Block {
                        statements: Vec::new(),
                        span: self.current_span(),
                    };
                }
            };
            let mut statements = Vec::new();
            while !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) {
                if let Some(stmt) = self.parse_statement() {
                    statements.push(stmt);
                } else {
                    self.bump();
                }
            }
            let end = self
                .expect(TokenKind::RBrace)
                .map(|tok| tok.span.end)
                .unwrap_or(open.span.end);
            Block {
                statements,
                span: Span::new(open.span.start, end),
            }
        }

        fn parse_statement(&mut self) -> Option<Statement> {
            if self.at_keyword(Keyword::Let) {
                return self.parse_let_statement().map(Statement::Let);
            }
            if self.at_keyword(Keyword::Return) {
                return self.parse_return_statement().map(Statement::Return);
            }
            if self.at_keyword(Keyword::For) {
                return self.parse_for_statement().map(Statement::For);
            }
            if self.at_keyword(Keyword::Match) {
                return self.parse_match_statement().map(Statement::Match);
            }
            if self.at_keyword(Keyword::Spawn) {
                return self.parse_spawn_statement().map(Statement::Spawn);
            }
            if self.at_keyword(Keyword::Try) {
                return self.parse_try_statement().map(Statement::Try);
            }
            if self.at(TokenKind::LBrace) {
                return Some(Statement::Block(self.parse_block()));
            }
            let expr = self.parse_expression()?;
            self.optional_terminator();
            Some(Statement::Expression(expr))
        }

        fn parse_let_statement(&mut self) -> Option<LetStatement> {
            let start = self.expect_keyword(Keyword::Let)?.span.start;
            let pattern = self.parse_pattern()?;
            let ty = if self.consume(TokenKind::Colon) {
                self.parse_type()
            } else {
                None
            };
            self.expect(TokenKind::Eq)?;
            let value = self.parse_expression()?;
            self.optional_terminator();
            let span = pattern.span().merge(value.span);
            Some(LetStatement {
                pattern,
                ty,
                value,
                span: Span::new(start, span.end),
            })
        }

        fn parse_return_statement(&mut self) -> Option<ReturnStatement> {
            let start = self.expect_keyword(Keyword::Return)?.span.start;
            if self.at(TokenKind::Semicolon) || self.at(TokenKind::RBrace) {
                self.optional_terminator();
                return Some(ReturnStatement {
                    value: None,
                    span: Span::new(start, self.previous_span().end.max(start)),
                });
            }
            if self.at(TokenKind::Eof) {
                return Some(ReturnStatement {
                    value: None,
                    span: Span::new(start, start),
                });
            }
            let value = self.parse_expression()?;
            let end = value.span.end;
            self.optional_terminator();
            Some(ReturnStatement {
                value: Some(value),
                span: Span::new(start, end),
            })
        }

        fn parse_for_statement(&mut self) -> Option<ForStatement> {
            let start = self.expect_keyword(Keyword::For)?.span.start;
            let pattern = self.parse_pattern()?;
            self.expect_keyword(Keyword::In)?;
            let iterable = self.parse_expression()?;
            let body = self.parse_block();
            let span = Span::new(start, body.span.end);
            Some(ForStatement {
                pattern,
                iterable,
                body,
                span,
            })
        }

        fn parse_match_statement(&mut self) -> Option<MatchStatement> {
            let start = self.expect_keyword(Keyword::Match)?.span.start;
            let scrutinee = self.parse_expression()?;
            self.expect(TokenKind::LBrace)?;
            let mut arms = Vec::new();
            while !self.at(TokenKind::RBrace) && !self.at(TokenKind::Eof) {
                let pattern = self.parse_pattern()?;
                self.expect(TokenKind::FatArrow)?;
                let body_span_start = self.current_span().start;
                let body = if self.at(TokenKind::LBrace) {
                    MatchArmBody::Block(self.parse_block())
                } else {
                    let expr = self.parse_expression()?;
                    MatchArmBody::Expression(expr)
                };
                let body_span_end = match &body {
                    MatchArmBody::Block(block) => block.span.end,
                    MatchArmBody::Expression(expr) => expr.span.end,
                };
                let span = Span::new(pattern.span().start.min(body_span_start), body_span_end);
                arms.push(MatchArm {
                    pattern,
                    body,
                    span,
                });
                if self.consume(TokenKind::Comma) || self.consume(TokenKind::Semicolon) {
                    continue;
                }
            }
            let end = self.expect(TokenKind::RBrace)?.span.end;
            Some(MatchStatement {
                scrutinee,
                arms,
                span: Span::new(start, end),
            })
        }

        fn parse_spawn_statement(&mut self) -> Option<SpawnStatement> {
            let start = self.expect_keyword(Keyword::Spawn)?.span.start;
            let task = self.parse_expression()?;
            let end = task.span.end;
            self.optional_terminator();
            Some(SpawnStatement {
                task,
                span: Span::new(start, end),
            })
        }

        fn parse_try_statement(&mut self) -> Option<TryStatement> {
            let start = self.expect_keyword(Keyword::Try)?.span.start;
            let body = self.parse_block();
            self.expect_keyword(Keyword::Catch)?;
            let error = self.parse_pattern()?;
            let handler = self.parse_block();
            let span = Span::new(start, handler.span.end);
            Some(TryStatement {
                body,
                error,
                handler,
                span,
            })
        }

        fn parse_pattern(&mut self) -> Option<Pattern> {
            if self.at(TokenKind::Identifier) {
                let ident = self.expect_identifier()?;
                if ident.name == "_" {
                    return Some(Pattern::Wildcard(ident.span));
                }
                return Some(Pattern::Identifier(ident));
            }
            if let Some(lit) = self.parse_literal() {
                return Some(Pattern::Literal(lit));
            }
            self.push_error("expected pattern", self.current_span());
            None
        }

        fn parse_expression(&mut self) -> Option<Expression> {
            self.parse_assignment_expression()
        }

        fn parse_assignment_expression(&mut self) -> Option<Expression> {
            let mut expr = self.parse_binary_expression(0)?;
            if let Some(op) = self.peek_assignment_operator() {
                let op_token = self.bump();
                let target_start = expr.span.start;
                let value = self.parse_assignment_expression()?;
                let span = Span::new(target_start.min(op_token.span.start), value.span.end);
                expr = Expression::new(
                    span,
                    ExpressionKind::Assignment {
                        target: Box::new(expr),
                        op,
                        value: Box::new(value),
                    },
                );
            }
            Some(expr)
        }

        fn parse_binary_expression(&mut self, min_prec: u8) -> Option<Expression> {
            let mut left = self.parse_unary_expression()?;
            loop {
                let (op, precedence) = match self.peek_binary_operator() {
                    Some(value) => value,
                    None => break,
                };
                if precedence < min_prec {
                    break;
                }
                self.bump();
                let right = self.parse_binary_expression(precedence + 1)?;
                let span = left.span.merge(right.span);
                left = Expression::new(
                    span,
                    ExpressionKind::Binary {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                );
            }
            Some(left)
        }

        fn parse_unary_expression(&mut self) -> Option<Expression> {
            if self.at(TokenKind::Minus) {
                let start = self.bump().span.start;
                let operand = self.parse_unary_expression()?;
                let span = Span::new(start, operand.span.end);
                return Some(Expression::new(
                    span,
                    ExpressionKind::Unary {
                        op: UnaryOperator::Neg,
                        operand: Box::new(operand),
                    },
                ));
            }
            if self.at(TokenKind::Bang) {
                let start = self.bump().span.start;
                let operand = self.parse_unary_expression()?;
                let span = Span::new(start, operand.span.end);
                return Some(Expression::new(
                    span,
                    ExpressionKind::Unary {
                        op: UnaryOperator::Not,
                        operand: Box::new(operand),
                    },
                ));
            }
            if self.at_keyword(Keyword::Await) {
                let start = self.bump().span.start;
                let operand = self.parse_unary_expression()?;
                let span = Span::new(start, operand.span.end);
                return Some(Expression::new(
                    span,
                    ExpressionKind::Await(Box::new(operand)),
                ));
            }
            self.parse_postfix_expression()
        }

        fn parse_postfix_expression(&mut self) -> Option<Expression> {
            let mut expr = self.parse_primary_expression()?;
            loop {
                if self.consume(TokenKind::LParen) {
                    let mut args = Vec::new();
                    while !self.at(TokenKind::RParen) && !self.at(TokenKind::Eof) {
                        let arg = self.parse_expression()?;
                        args.push(arg);
                        if !self.consume(TokenKind::Comma) {
                            break;
                        }
                    }
                    let end = self.expect(TokenKind::RParen)?.span.end;
                    let span = Span::new(expr.span.start, end);
                    expr = Expression::new(
                        span,
                        ExpressionKind::Call {
                            callee: Box::new(expr),
                            arguments: args,
                        },
                    );
                    continue;
                }
                if self.consume(TokenKind::Dot) {
                    let member = self.expect_identifier()?;
                    let span = Span::new(expr.span.start, member.span.end);
                    expr = Expression::new(
                        span,
                        ExpressionKind::Member {
                            receiver: Box::new(expr),
                            member,
                        },
                    );
                    continue;
                }
                if self.consume(TokenKind::LBracket) {
                    let index = self.parse_expression()?;
                    let end = self.expect(TokenKind::RBracket)?.span.end;
                    let span = Span::new(expr.span.start, end);
                    expr = Expression::new(
                        span,
                        ExpressionKind::Index {
                            target: Box::new(expr),
                            index: Box::new(index),
                        },
                    );
                    continue;
                }
                break;
            }
            Some(expr)
        }

        fn parse_primary_expression(&mut self) -> Option<Expression> {
            let token = self.current_kind()?;
            match token {
                TokenKind::Identifier => {
                    let ident = self.expect_identifier()?;
                    let path = ModulePath {
                        span: ident.span,
                        segments: vec![ident.clone()],
                    };
                    Some(Expression::new(ident.span, ExpressionKind::Path(path)))
                }
                TokenKind::Integer | TokenKind::Float | TokenKind::String => {
                    let literal = self.parse_literal()?;
                    Some(Expression::new(
                        literal.span(),
                        ExpressionKind::Literal(literal),
                    ))
                }
                TokenKind::Keyword(Keyword::True) | TokenKind::Keyword(Keyword::False) => {
                    let token = self.bump();
                    let value = matches!(token.kind, TokenKind::Keyword(Keyword::True));
                    let literal = Literal::Boolean(value, token.span);
                    Some(Expression::new(
                        token.span,
                        ExpressionKind::Literal(literal),
                    ))
                }
                TokenKind::Keyword(Keyword::Async) => self.parse_async_expression(),
                TokenKind::LParen => {
                    self.bump();
                    let expr = self.parse_expression()?;
                    let end = self.expect(TokenKind::RParen)?.span.end;
                    Some(Expression::new(Span::new(expr.span.start, end), expr.kind))
                }
                TokenKind::LBracket => self.parse_list_literal(),
                TokenKind::LBrace => {
                    let block = self.parse_block();
                    Some(Expression::new(block.span, ExpressionKind::Async(block)))
                }
                _ => {
                    self.push_error("expected expression", self.current_span());
                    None
                }
            }
        }

        fn parse_async_expression(&mut self) -> Option<Expression> {
            let start = self.expect_keyword(Keyword::Async)?.span.start;
            let block = self.parse_block();
            Some(Expression::new(
                Span::new(start, block.span.end),
                ExpressionKind::Async(block),
            ))
        }

        fn parse_list_literal(&mut self) -> Option<Expression> {
            let start = self.expect(TokenKind::LBracket)?.span.start;
            let mut elements = Vec::new();
            while !self.at(TokenKind::RBracket) && !self.at(TokenKind::Eof) {
                let expr = self.parse_expression()?;
                elements.push(expr);
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
            let end = self.expect(TokenKind::RBracket)?.span.end;
            Some(Expression::new(
                Span::new(start, end),
                ExpressionKind::List(elements),
            ))
        }

        fn parse_literal(&mut self) -> Option<Literal> {
            match self.current_kind()? {
                TokenKind::Integer => {
                    let token = self.bump();
                    let text = self.slice(token.span).to_string();
                    Some(Literal::Integer(text, token.span))
                }
                TokenKind::Float => {
                    let token = self.bump();
                    let text = self.slice(token.span).to_string();
                    Some(Literal::Float(text, token.span))
                }
                TokenKind::String => {
                    let token = self.bump();
                    let text = self.slice(token.span).to_string();
                    Some(Literal::String(text, token.span))
                }
                _ => None,
            }
        }

        fn parse_type(&mut self) -> Option<TypeExpr> {
            let path = self.parse_module_path()?;
            let start = path.span.start;
            let mut ty = TypeExpr::new(path);
            if self.consume(TokenKind::LBracket) {
                let mut generics = Vec::new();
                while !self.at(TokenKind::RBracket) && !self.at(TokenKind::Eof) {
                    let inner = self.parse_type()?;
                    generics.push(inner);
                    if !self.consume(TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.expect(TokenKind::RBracket)?.span.end;
                ty.generics = generics;
                ty.span = Span::new(start, end);
            }
            Some(ty)
        }

        fn parse_module_path(&mut self) -> Option<ModulePath> {
            let mut segments = Vec::new();
            let mut span: Option<Span> = None;
            loop {
                let ident = self.expect_identifier()?;
                span = Some(match span {
                    None => ident.span,
                    Some(prev) => prev.merge(ident.span),
                });
                segments.push(ident);
                if !self.consume(TokenKind::Dot) {
                    break;
                }
            }
            Some(ModulePath {
                segments,
                span: span.unwrap_or_else(|| self.current_span()),
            })
        }

        fn peek_assignment_operator(&self) -> Option<AssignmentOperator> {
            match self.current_kind()? {
                TokenKind::Eq => Some(AssignmentOperator::Assign),
                TokenKind::PlusEq => Some(AssignmentOperator::AddAssign),
                TokenKind::MinusEq => Some(AssignmentOperator::SubAssign),
                TokenKind::StarEq => Some(AssignmentOperator::MulAssign),
                TokenKind::SlashEq => Some(AssignmentOperator::DivAssign),
                TokenKind::PercentEq => Some(AssignmentOperator::ModAssign),
                _ => None,
            }
        }

        fn peek_binary_operator(&self) -> Option<(BinaryOperator, u8)> {
            let operator = match self.current_kind()? {
                TokenKind::PipePipe => (BinaryOperator::Or, 1),
                TokenKind::AmpAmp => (BinaryOperator::And, 2),
                TokenKind::EqEq => (BinaryOperator::Equal, 3),
                TokenKind::BangEq => (BinaryOperator::NotEqual, 3),
                TokenKind::Lt => (BinaryOperator::Less, 4),
                TokenKind::LtEq => (BinaryOperator::LessEqual, 4),
                TokenKind::Gt => (BinaryOperator::Greater, 4),
                TokenKind::GtEq => (BinaryOperator::GreaterEqual, 4),
                TokenKind::Plus => (BinaryOperator::Add, 5),
                TokenKind::Minus => (BinaryOperator::Sub, 5),
                TokenKind::Star => (BinaryOperator::Mul, 6),
                TokenKind::Slash => (BinaryOperator::Div, 6),
                TokenKind::Percent => (BinaryOperator::Mod, 6),
                _ => return None,
            };
            Some(operator)
        }

        fn optional_terminator(&mut self) {
            let _ = self.consume(TokenKind::Semicolon);
        }

        fn consume_field_separator(&mut self) {
            let _ = self.consume(TokenKind::Comma) || self.consume(TokenKind::Semicolon);
        }

        fn expect(&mut self, kind: TokenKind) -> Option<Token> {
            if self.at(kind) {
                Some(self.bump())
            } else {
                self.push_error(&format!("expected `{kind:?}`"), self.current_span());
                None
            }
        }

        fn expect_keyword(&mut self, keyword: Keyword) -> Option<Token> {
            if self.at_keyword(keyword) {
                Some(self.bump())
            } else {
                self.push_error(
                    &format!("expected keyword `{keyword:?}`"),
                    self.current_span(),
                );
                None
            }
        }

        fn expect_identifier(&mut self) -> Option<Identifier> {
            if self.at(TokenKind::Identifier) {
                let token = self.bump();
                let text = self.slice(token.span).to_string();
                Some(Identifier {
                    name: text,
                    span: token.span,
                })
            } else {
                self.push_error("expected identifier", self.current_span());
                None
            }
        }

        fn at(&self, kind: TokenKind) -> bool {
            matches!(self.tokens.get(self.cursor), Some(token) if token.kind == kind)
        }

        fn at_keyword(&self, keyword: Keyword) -> bool {
            matches!(
                self.tokens.get(self.cursor),
                Some(token) if token.kind == TokenKind::Keyword(keyword)
            )
        }

        fn at_identifier(&self, expected: &str) -> bool {
            matches!(
                self.tokens.get(self.cursor),
                Some(token) if token.kind == TokenKind::Identifier && self.slice(token.span) == expected
            )
        }

        fn consume(&mut self, kind: TokenKind) -> bool {
            if self.at(kind) {
                self.bump();
                true
            } else {
                false
            }
        }

        fn bump(&mut self) -> Token {
            let token = self.tokens.get(self.cursor).cloned().unwrap_or(Token {
                kind: TokenKind::Eof,
                span: Span::new(self.source.text.len(), self.source.text.len()),
            });
            if self.cursor < self.tokens.len() {
                self.cursor += 1;
            }
            token
        }

        fn current_kind(&self) -> Option<TokenKind> {
            self.tokens.get(self.cursor).map(|t| t.kind)
        }

        fn current_span(&self) -> Span {
            self.tokens
                .get(self.cursor)
                .map(|t| t.span)
                .unwrap_or_else(|| Span::new(self.source.text.len(), self.source.text.len()))
        }

        fn previous_span(&self) -> Span {
            if self.cursor == 0 {
                Span::new(0, 0)
            } else {
                self.tokens
                    .get(self.cursor - 1)
                    .map(|t| t.span)
                    .unwrap_or_else(|| Span::new(0, 0))
            }
        }

        fn slice(&self, span: Span) -> &str {
            &self.source.text[span.start..span.end]
        }

        fn push_error(&mut self, message: &str, span: Span) {
            self.diagnostics
                .push(Diagnostic::new(Severity::Error, message).with_span(span));
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ParseOptions {
    pub collect_trivia: bool,
}

#[derive(Debug)]
pub struct ParseOutput {
    pub module: ast::Module,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn parse_module(source: &SourceFile, _options: &ParseOptions) -> ParseOutput {
    let mut sink = DiagnosticSink::default();
    let (module, mut diagnostics) = parser::parse(source, &mut sink);
    diagnostics.extend(sink.diagnostics);
    ParseOutput {
        module,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::ast::ItemKind;
    use super::*;

    #[test]
    fn parse_basic_module() {
        let text = r#"
            module demo.app v"1.0" {
                import std.io

                struct Task { id: int, data: str }

                fn main() {
                    let value: int = 42;
                    return;
                }
            }
        "#;
        let source = SourceFile::new("demo.ferro", text);
        let output = parse_module(&source, &ParseOptions::default());
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output.module.header.is_some());
        assert_eq!(output.module.items.len(), 3);
        match &output.module.items[2].kind {
            ItemKind::Function(func) => {
                assert_eq!(func.body.statements.len(), 2);
            }
            kind => panic!("expected function, got {kind:?}"),
        }
    }

    #[test]
    fn parse_class_with_methods() {
        let text = r#"
            class Counter {
                var value: int = 0;

                fn inc() {
                    value = value + 1
                }
            }
        "#;
        let source = SourceFile::new("counter.ferro", text);
        let output = parse_module(&source, &ParseOptions::default());
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_eq!(output.module.items.len(), 1);
        match &output.module.items[0].kind {
            ItemKind::Class(class_decl) => {
                assert_eq!(class_decl.members.len(), 2);
            }
            kind => panic!("expected class, got {kind:?}"),
        }
    }

    #[test]
    fn parse_script_top_level_statements() {
        let text = r#"
            let msg: str = "hello"
            print(msg)
            fn main() { return }
        "#;
        let source = SourceFile::new("script.ferro", text);
        let output = parse_module(&source, &ParseOptions::default());
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output.module.header.is_none());
        assert_eq!(output.module.items.len(), 3);
        match &output.module.items[0].kind {
            ItemKind::Statement(_) => {}
            kind => panic!("expected statement item, got {kind:?}"),
        }
    }

    #[test]
    fn parse_with_hash_comments() {
        let text = r#"
            # leading comment
            fn main() {
                # inside block
                let answer = 42
                print(answer) # trailing comment
            }
        "#;
        let source = SourceFile::new("comments.ferro", text);
        let output = parse_module(&source, &ParseOptions::default());
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_eq!(output.module.items.len(), 1);
        match &output.module.items[0].kind {
            ItemKind::Function(func) => {
                assert_eq!(func.body.statements.len(), 2);
            }
            kind => panic!("expected function, got {kind:?}"),
        }
    }

    #[test]
    fn parse_function_with_inferred_params() {
        let text = r#"
            fn greet(name, times: int) {
                print(name)
            }
        "#;
        let source = SourceFile::new("inferred.ferro", text);
        let output = parse_module(&source, &ParseOptions::default());
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let func = match &output.module.items[0].kind {
            ItemKind::Function(func) => func,
            kind => panic!("expected function, got {kind:?}"),
        };
        assert_eq!(func.params.len(), 2);
        assert!(func.params[0].ty.is_none());
        assert!(func.params[1].ty.is_some());
    }
}
