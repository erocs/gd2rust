//! GDScript parser — hand-written recursive descent; produces an untyped AST.
//!
//! See `docs/api/parser.md` for the full API specification.

use crate::ast::*;
use crate::lexer::Token;
use crate::shared::{Span, Spanned, Diagnostic, DiagnosticLevel};
use std::path::PathBuf;

#[cfg(test)]
mod tests;

// ── ParseError ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub expected: String,
    pub found: String,
    pub span: Span,
}

impl ParseError {
    pub fn into_diagnostic(self) -> Diagnostic {
        Diagnostic {
            level: DiagnosticLevel::Error,
            message: self.message,
            span: self.span,
            hint: None,
        }
    }
}

// ── parse() ───────────────────────────────────────────────────────────────────

pub fn parse(tokens: &[Spanned<Token>]) -> (File, Vec<ParseError>) {
    let mut p = Parser::new(tokens);
    let file = p.parse_file();
    (file, p.errors)
}

// ── Parser ────────────────────────────────────────────────────────────────────

struct Parser<'a> {
    tokens: &'a [Spanned<Token>],
    pos: usize,
    errors: Vec<ParseError>,
    file: PathBuf,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Spanned<Token>]) -> Self {
        let file = tokens.first().map(|t| t.span.file.clone()).unwrap_or_default();
        Parser { tokens, pos: 0, errors: Vec::new(), file }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).map(|t| &t.value).unwrap_or(&Token::Eof)
    }

    fn peek_at(&self, offset: usize) -> &Token {
        self.tokens.get(self.pos + offset).map(|t| &t.value).unwrap_or(&Token::Eof)
    }

    fn current_span(&self) -> Span {
        self.tokens.get(self.pos)
            .map(|t| t.span.clone())
            .unwrap_or_else(|| Span::new(self.file.clone(), 1, 1, 0))
    }

    fn prev_span(&self) -> Span {
        if self.pos == 0 { return self.current_span(); }
        self.tokens.get(self.pos.saturating_sub(1)).map(|t| t.span.clone())
            .unwrap_or_else(|| self.current_span())
    }

    fn advance(&mut self) -> Spanned<Token> {
        let tok = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() { self.pos += 1; }
        tok
    }

    fn eat(&mut self, expected: &Token) -> bool {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Token::Newline | Token::Nl) {
            self.advance();
        }
    }

    fn skip_to_newline(&mut self) {
        while !matches!(self.peek(), Token::Newline | Token::Nl | Token::Eof | Token::Dedent) {
            self.advance();
        }
        if matches!(self.peek(), Token::Newline | Token::Nl) {
            self.advance();
        }
    }

    /// Soft newline consume: advances if at newline, silently skips if not.
    fn consume_newline(&mut self) {
        if matches!(self.peek(), Token::Newline | Token::Nl) {
            self.advance();
        }
    }

    fn parse_ident(&mut self) -> Option<Spanned<String>> {
        let span = self.current_span();
        match self.peek().clone() {
            Token::Ident(name) => { self.advance(); Some(Spanned::new(name, span)) }
            _ => {
                let found = format!("{:?}", self.peek());
                self.errors.push(ParseError {
                    message: format!("expected identifier, found {found}"),
                    expected: "Ident".to_string(),
                    found,
                    span,
                });
                None
            }
        }
    }

    // ── parse_file ────────────────────────────────────────────────────────────

    fn parse_file(&mut self) -> File {
        let span = self.current_span();
        let mut class_name = None;
        let mut extends = None;
        let mut items = Vec::new();
        let mut pending_annotations: Vec<Annotation> = Vec::new();
        let mut is_tool = false;
        let mut is_abstract = false;
        let mut is_static_unload = false;

        loop {
            self.skip_newlines();
            match self.peek().clone() {
                Token::Eof => break,
                Token::ClassName => {
                    self.advance();
                    pending_annotations.clear();
                    if let Some(name) = self.parse_ident() { class_name = Some(name); }
                    self.consume_newline();
                }
                Token::Extends => {
                    self.advance();
                    pending_annotations.clear();
                    if let Some(name) = self.parse_ident() { extends = Some(name); }
                    self.consume_newline();
                }
                Token::Dedent => {
                    // Stray Dedent at top level (mismatched indentation from parsing errors) — skip it.
                    self.advance();
                }
                Token::Annotation(_) => {
                    if let Some(ann) = self.parse_annotation() {
                        if ann == Annotation::Tool {
                            is_tool = true;
                        } else if ann == Annotation::Abstract {
                            is_abstract = true;
                        } else if ann == Annotation::StaticUnload {
                            is_static_unload = true;
                        } else {
                            pending_annotations.push(ann);
                        }
                    }
                    if matches!(self.peek(), Token::Newline | Token::Nl) {
                        self.advance();
                    }
                }
                _ => {
                    let anns = std::mem::take(&mut pending_annotations);
                    match self.parse_top_level_item(anns) {
                        Some(item) => items.push(item),
                        None => {
                            if !matches!(self.peek(), Token::Eof) {
                                self.skip_to_newline();
                            }
                        }
                    }
                }
            }
        }

        File { span: Span::new(self.file.clone(), span.line, span.col, 0), class_name, extends, items, is_tool, is_abstract, is_static_unload }
    }

    fn parse_annotation(&mut self) -> Option<Annotation> {
        let ann_name = match self.peek().clone() {
            Token::Annotation(name) => { self.advance(); name }
            _ => return None,
        };
        match ann_name.as_str() {
            "export" => Some(Annotation::Export),
            "export_range" => {
                if !self.eat(&Token::LParen) { return Some(Annotation::Export); }
                let min = self.parse_number_literal().unwrap_or(0.0);
                self.eat(&Token::Comma);
                let max = self.parse_number_literal().unwrap_or(0.0);
                let step = if self.eat(&Token::Comma) {
                    Some(self.parse_number_literal().unwrap_or(0.0))
                } else { None };
                self.eat(&Token::RParen);
                Some(Annotation::ExportRange { min, max, step })
            }
            "export_enum" => {
                if !self.eat(&Token::LParen) {
                    return Some(Annotation::Unknown { name: ann_name, args: Vec::new() });
                }
                let mut variants = Vec::new();
                while !matches!(self.peek(), Token::RParen | Token::Eof) {
                    if let Token::StringLit(s) = self.peek().clone() {
                        self.advance(); variants.push(s);
                    } else { self.advance(); }
                    if !self.eat(&Token::Comma) { break; }
                }
                self.eat(&Token::RParen);
                Some(Annotation::ExportEnum { variants })
            }
            "export_group" => {
                self.eat(&Token::LParen);
                let name = match self.peek().clone() {
                    Token::StringLit(s) => { self.advance(); s }
                    _ => String::new(),
                };
                self.eat(&Token::RParen);
                Some(Annotation::ExportGroup(name))
            }
            "export_subgroup" => {
                self.eat(&Token::LParen);
                let name = match self.peek().clone() {
                    Token::StringLit(s) => { self.advance(); s }
                    _ => String::new(),
                };
                self.eat(&Token::RParen);
                Some(Annotation::ExportSubgroup(name))
            }
            "export_flags" => {
                if !self.eat(&Token::LParen) {
                    return Some(Annotation::ExportFlags(Vec::new()));
                }
                let mut variants = Vec::new();
                while !matches!(self.peek(), Token::RParen | Token::Eof) {
                    if let Token::StringLit(s) = self.peek().clone() {
                        self.advance(); variants.push(s);
                    } else if let Token::Ident(s) = self.peek().clone() {
                        self.advance(); variants.push(s);
                    } else { self.advance(); }
                    if !self.eat(&Token::Comma) { break; }
                }
                self.eat(&Token::RParen);
                Some(Annotation::ExportFlags(variants))
            }
            "export_multiline" => Some(Annotation::ExportMultiline),
            "export_placeholder" => {
                self.eat(&Token::LParen);
                let text = match self.peek().clone() {
                    Token::StringLit(s) => { self.advance(); s }
                    _ => String::new(),
                };
                self.eat(&Token::RParen);
                Some(Annotation::ExportPlaceholder(text))
            }
            "export_file" => Some(Annotation::ExportFile),
            "export_dir" => Some(Annotation::ExportDir),
            "export_global_file" => Some(Annotation::ExportGlobalFile),
            "export_global_dir" => Some(Annotation::ExportGlobalDir),
            "onready" => Some(Annotation::OnReady),
            "tool" => Some(Annotation::Tool),
            "abstract" => Some(Annotation::Abstract),
            "static_unload" => Some(Annotation::StaticUnload),
            "warning_ignore" => {
                self.eat(&Token::LParen);
                let w = match self.peek().clone() {
                    Token::StringLit(s) => { self.advance(); s }
                    _ => String::new(),
                };
                self.eat(&Token::RParen);
                Some(Annotation::WarningIgnore(w))
            }
            _ => {
                let mut args = Vec::new();
                if self.eat(&Token::LParen) {
                    while !matches!(self.peek(), Token::RParen | Token::Eof) {
                        args.push(format!("{:?}", self.peek()));
                        self.advance();
                        if !self.eat(&Token::Comma) { break; }
                    }
                    self.eat(&Token::RParen);
                }
                Some(Annotation::Unknown { name: ann_name, args })
            }
        }
    }

    fn parse_number_literal(&mut self) -> Option<f64> {
        match self.peek().clone() {
            Token::IntLit(n) => { self.advance(); Some(n as f64) }
            Token::FloatLit(f) => { self.advance(); Some(f) }
            Token::Minus => {
                self.advance();
                match self.peek().clone() {
                    Token::IntLit(n) => { self.advance(); Some(-(n as f64)) }
                    Token::FloatLit(f) => { self.advance(); Some(-f) }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    // ── Top-level items ───────────────────────────────────────────────────────

    fn parse_top_level_item(&mut self, annotations: Vec<Annotation>) -> Option<Item> {
        let span = self.current_span();
        match self.peek() {
            Token::Var => Some(Item::ClassVar(self.parse_class_var(annotations, span, false))),
            Token::Func => Some(Item::Func(self.parse_func(span, false))),
            Token::Static => {
                self.advance();
                if matches!(self.peek(), Token::Func) {
                    Some(Item::Func(self.parse_func(span, true)))
                } else if matches!(self.peek(), Token::Var) {
                    Some(Item::ClassVar(self.parse_class_var(annotations, span, true)))
                } else {
                    let found = format!("{:?}", self.peek());
                    self.errors.push(ParseError {
                        message: format!("expected 'func' or 'var' after 'static', found {found}"),
                        expected: "func or var".to_string(),
                        found,
                        span: self.current_span(),
                    });
                    None
                }
            }
            Token::Signal => Some(Item::Signal(self.parse_signal(span))),
            Token::Enum => Some(Item::Enum(self.parse_enum(span))),
            Token::Const => Some(Item::Const(self.parse_const(span))),
            Token::Class => Some(Item::InnerClass(self.parse_inner_class(span))),
            _ => {
                let found = format!("{:?}", self.peek());
                self.errors.push(ParseError {
                    message: format!("expected item declaration, found {found}"),
                    expected: "var/func/signal/enum/const/class".to_string(),
                    found,
                    span,
                });
                None
            }
        }
    }

    fn parse_class_var(&mut self, annotations: Vec<Annotation>, span: Span, is_static: bool) -> ClassVar {
        self.advance(); // consume 'var'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        // Walrus-style inferred assignment: var x := expr
        if self.eat(&Token::ColonEq) {
            let default_value = Some(self.parse_expr());
            self.consume_newline();
            return ClassVar { span, name, type_hint: None, default_value, annotations, inferred_type: None, is_static, getter: None, setter: None };
        }
        let type_hint = if self.eat(&Token::Colon) { Some(self.parse_type_expr()) } else { None };
        let default_value = if self.eat(&Token::Eq) { Some(self.parse_expr()) } else { None };

        // Check for property getter/setter block: var hp: int:\n    get: / set(val):
        // After type_hint parsing, if the next token is Colon followed by Newline+Indent,
        // this is a property block.
        let (getter, setter) = if self.eat(&Token::Colon) {
            self.parse_property_accessors()
        } else {
            self.consume_newline();
            (None, None)
        };

        ClassVar { span, name, type_hint, default_value, annotations, inferred_type: None, is_static, getter, setter }
    }

    /// Parse a property accessor block (get: and/or set(param):) after the trailing colon.
    /// Expects: Newline, Indent, then one or more accessor blocks, then Dedent.
    fn parse_property_accessors(&mut self) -> (Option<Vec<Stmt>>, Option<(String, Vec<Stmt>)>) {
        // Consume newline before indent
        if matches!(self.peek(), Token::Newline | Token::Nl) {
            self.advance();
        }
        if !self.eat(&Token::Indent) {
            // Not a property block — skip to newline
            self.skip_to_newline();
            self.consume_newline();
            return (None, None);
        }

        let mut getter: Option<Vec<Stmt>> = None;
        let mut setter: Option<(String, Vec<Stmt>)> = None;

        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::Dedent | Token::Eof) {
                break;
            }
            // Check for 'get' accessor
            if matches!(self.peek(), Token::Ident(ref s) if s == "get") {
                self.advance(); // consume 'get'
                self.eat(&Token::Colon);
                let body = self.parse_func_body();
                getter = Some(body);
            // Check for 'set' accessor
            } else if matches!(self.peek(), Token::Ident(ref s) if s == "set") {
                self.advance(); // consume 'set'
                // Parse optional parameter: set(param_name)
                let param_name = if self.eat(&Token::LParen) {
                    let param = if let Token::Ident(s) = self.peek().clone() {
                        self.advance();
                        s
                    } else {
                        "value".to_string()
                    };
                    self.eat(&Token::RParen);
                    param
                } else {
                    "value".to_string()
                };
                self.eat(&Token::Colon);
                let body = self.parse_func_body();
                setter = Some((param_name, body));
            } else {
                // Unknown token in property block — skip
                self.skip_to_newline();
                self.consume_newline();
            }
        }

        self.eat(&Token::Dedent);
        (getter, setter)
    }

    fn parse_func(&mut self, span: Span, is_static: bool) -> Func {
        self.advance(); // consume 'func'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        self.eat(&Token::LParen);
        let params = self.parse_param_list();
        self.eat(&Token::RParen);
        let return_type = if self.eat(&Token::Arrow) { Some(self.parse_type_expr()) } else { None };
        if !self.eat(&Token::Colon) {
            let found = format!("{:?}", self.peek());
            self.errors.push(ParseError {
                message: format!("expected ':' after function signature, found {found}"),
                expected: ":".to_string(),
                found,
                span: self.current_span(),
            });
        }
        let body = self.parse_func_body();
        let is_coroutine = contains_await_shallow(&body);
        Func { span, name, params, return_type, body, is_static, is_coroutine,
               is_virtual: false, virtual_trait: None, inferred_return_type: None }
    }

    /// Parse a function body. In indented source this is a normal block (Indent…Dedent).
    /// In flat source (no Indent token) parse all statements until EOF or a top-level
    /// declaration keyword — this supports compact test strings written with Rust line
    /// continuations that strip GDScript indentation.
    fn parse_func_body(&mut self) -> Vec<Stmt> {
        self.skip_newlines(); // consume Newline + any Nl tokens from comment-only lines
        if self.eat(&Token::Indent) {
            let mut stmts = Vec::new();
            loop {
                self.skip_newlines();
                if matches!(self.peek(), Token::Dedent | Token::Eof) { break; }
                let pos_before = self.pos;
                match self.parse_stmt() {
                    Some(s) => stmts.push(s),
                    None => {
                        if matches!(self.peek(), Token::Newline | Token::Nl) { self.advance(); }
                        else if !matches!(self.peek(), Token::Dedent | Token::Eof) { self.skip_to_newline(); }
                    }
                }
                // Guard: if parse_stmt consumed nothing, force progress to prevent infinite loops.
                if self.pos == pos_before { self.skip_to_newline(); }
            }
            self.eat(&Token::Dedent);
            stmts
        } else {
            // Flat mode: parse statements until EOF or top-level keyword.
            let body_span = self.current_span();
            let mut stmts = Vec::new();
            loop {
                self.skip_newlines();
                if matches!(self.peek(), Token::Eof | Token::Func | Token::Static
                    | Token::Signal | Token::Enum | Token::Class | Token::Const
                    | Token::Dedent) { break; }
                let pos_before = self.pos;
                match self.parse_stmt() {
                    Some(s) => stmts.push(s),
                    None => { self.skip_to_newline(); }
                }
                if self.pos == pos_before { self.skip_to_newline(); }
            }
            if stmts.is_empty() {
                self.errors.push(ParseError {
                    message: "function body is empty".to_string(),
                    expected: "statement".to_string(),
                    found: format!("{:?}", self.peek()),
                    span: body_span,
                });
            }
            stmts
        }
    }

    fn parse_param_list(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        while !matches!(self.peek(), Token::RParen | Token::Eof) {
            params.push(self.parse_param());
            if !self.eat(&Token::Comma) { break; }
        }
        params
    }

    fn parse_param(&mut self) -> Param {
        let span = self.current_span();
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        if self.eat(&Token::ColonEq) {
            let default_value = Some(self.parse_expr());
            return Param { span, name, type_hint: None, default_value, inferred_type: None };
        }
        let type_hint = if self.eat(&Token::Colon) { Some(self.parse_type_expr()) } else { None };
        let default_value = if self.eat(&Token::Eq) { Some(self.parse_expr()) } else { None };
        Param { span, name, type_hint, default_value, inferred_type: None }
    }

    fn parse_signal(&mut self, span: Span) -> Signal {
        self.advance(); // consume 'signal'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        let params = if self.eat(&Token::LParen) {
            let p = self.parse_param_list(); self.eat(&Token::RParen); p
        } else { Vec::new() };
        self.consume_newline();
        Signal { span, name, params }
    }

    fn parse_enum(&mut self, span: Span) -> GdEnum {
        self.advance(); // consume 'enum'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        self.eat(&Token::LBrace);
        // Multi-line enum: { \n Indent VAR, \n VAR, \n Dedent }
        self.skip_newlines();
        let multiline = self.eat(&Token::Indent);
        let mut variants = Vec::new();
        loop {
            // Skip blank/comment lines between variants
            self.skip_newlines();
            if matches!(self.peek(), Token::RBrace | Token::Dedent | Token::Eof) { break; }
            let vspan = self.current_span();
            if let Some(vname) = self.parse_ident() {
                let explicit_value = if self.eat(&Token::Eq) {
                    match self.peek().clone() {
                        Token::IntLit(n) => { self.advance(); Some(n) }
                        Token::Minus => {
                            self.advance();
                            if let Token::IntLit(n) = self.peek().clone() { self.advance(); Some(-n) } else { None }
                        }
                        _ => None,
                    }
                } else { None };
                variants.push(EnumVariant { span: vspan, name: vname, explicit_value });
            }
            if !self.eat(&Token::Comma) { break; }
            if matches!(self.peek(), Token::RBrace | Token::Dedent) { break; }
        }
        if multiline { self.eat(&Token::Dedent); }
        self.eat(&Token::RBrace);
        self.consume_newline();
        GdEnum { span, name, variants }
    }

    fn parse_const(&mut self, span: Span) -> Const {
        self.advance(); // consume 'const'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        // Walrus-style inferred assignment: const X := expr
        if self.eat(&Token::ColonEq) {
            let value = self.parse_expr();
            self.consume_newline();
            return Const { span, name, type_hint: None, value, inferred_type: None };
        }
        let type_hint = if self.eat(&Token::Colon) { Some(self.parse_type_expr()) } else { None };
        self.eat(&Token::Eq);
        let value = self.parse_expr();
        self.consume_newline();
        Const { span, name, type_hint, value, inferred_type: None }
    }

    fn parse_inner_class(&mut self, span: Span) -> InnerClass {
        self.advance(); // consume 'class'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        let extends = if self.eat(&Token::Extends) { self.parse_ident() } else { None };
        if !self.eat(&Token::Colon) {
            let found = format!("{:?}", self.peek());
            self.errors.push(ParseError {
                message: format!("expected ':' after class, found {found}"),
                expected: ":".to_string(), found,
                span: self.current_span(),
            });
        }
        let items = self.parse_class_body();
        InnerClass { span, name, extends, items }
    }

    fn parse_class_body(&mut self) -> Vec<Item> {
        if matches!(self.peek(), Token::Newline | Token::Nl) { self.advance(); }
        if !self.eat(&Token::Indent) { return Vec::new(); }
        let mut items = Vec::new();
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::Dedent | Token::Eof) { break; }
            let mut annotations = Vec::new();
            while let Token::Annotation(_) = self.peek() {
                if let Some(ann) = self.parse_annotation() { annotations.push(ann); }
                if matches!(self.peek(), Token::Newline | Token::Nl) { self.advance(); }
            }
            self.skip_newlines();
            if matches!(self.peek(), Token::Dedent | Token::Eof) { break; }
            let span = self.current_span();
            match self.peek() {
                Token::Pass => { self.advance(); self.consume_newline(); }
                Token::Var => items.push(Item::ClassVar(self.parse_class_var(annotations, span, false))),
                Token::Func => items.push(Item::Func(self.parse_func(span, false))),
                Token::Static => {
                    self.advance();
                    if matches!(self.peek(), Token::Func) {
                        items.push(Item::Func(self.parse_func(span, true)));
                    }
                }
                Token::Signal => items.push(Item::Signal(self.parse_signal(span))),
                Token::Enum => items.push(Item::Enum(self.parse_enum(span))),
                Token::Const => items.push(Item::Const(self.parse_const(span))),
                _ => { self.skip_to_newline(); }
            }
        }
        self.eat(&Token::Dedent);
        items
    }

    // ── Type expressions ──────────────────────────────────────────────────────

    fn parse_type_expr(&mut self) -> TypeExpr {
        let span = self.current_span();
        let name = match self.peek().clone() {
            Token::Ident(n) => { self.advance(); n }
            Token::Void => { self.advance(); "void".to_string() }
            _ => {
                let found = format!("{:?}", self.peek());
                self.errors.push(ParseError {
                    message: format!("expected type name, found {found}"),
                    expected: "type name".to_string(), found,
                    span: span.clone(),
                });
                return TypeExpr::Named(Spanned::new("_".to_string(), span));
            }
        };
        if self.eat(&Token::LBracket) {
            let mut params = vec![self.parse_type_expr()];
            while self.eat(&Token::Comma) { params.push(self.parse_type_expr()); }
            self.eat(&Token::RBracket);
            TypeExpr::Parameterized(Spanned::new(name, span), params)
        } else {
            TypeExpr::Named(Spanned::new(name, span))
        }
    }

    // ── Block ─────────────────────────────────────────────────────────────────

    fn parse_block(&mut self) -> Vec<Stmt> {
        self.skip_newlines(); // consume Newline + any Nl tokens from comment-only lines
        if self.eat(&Token::Indent) {
            let mut stmts = Vec::new();
            loop {
                self.skip_newlines();
                if matches!(self.peek(), Token::Dedent | Token::Eof) { break; }
                let pos_before = self.pos;
                match self.parse_stmt() {
                    Some(s) => stmts.push(s),
                    None => {
                        if matches!(self.peek(), Token::Newline | Token::Nl) { self.advance(); }
                        else if !matches!(self.peek(), Token::Dedent | Token::Eof) {
                            self.skip_to_newline();
                        }
                    }
                }
                // Guard: if parse_stmt consumed nothing, force progress to prevent infinite loops.
                if self.pos == pos_before { self.skip_to_newline(); }
            }
            self.eat(&Token::Dedent);
            stmts
        } else {
            // Flat mode (test strings with Rust line-continuation strip indentation, so
            // no Indent/Dedent tokens are produced). Parse exactly ONE statement.
            match self.parse_stmt() {
                Some(s) => vec![s],
                None => Vec::new(),
            }
        }
    }

    // ── Statements ────────────────────────────────────────────────────────────

    fn parse_stmt(&mut self) -> Option<Stmt> {
        let span = self.current_span();
        match self.peek() {
            Token::Pass => { self.advance(); self.consume_newline(); Some(Stmt { span, kind: StmtKind::Pass }) }
            Token::Break => { self.advance(); self.consume_newline(); Some(Stmt { span, kind: StmtKind::Break }) }
            Token::Continue => { self.advance(); self.consume_newline(); Some(Stmt { span, kind: StmtKind::Continue }) }
            Token::Breakpoint => { self.advance(); self.consume_newline(); Some(Stmt { span, kind: StmtKind::Breakpoint }) }
            Token::Assert => {
                self.advance(); // consume 'assert'
                self.eat(&Token::LParen);
                let condition = self.parse_expr();
                let message = if self.eat(&Token::Comma) {
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.eat(&Token::RParen);
                self.consume_newline();
                Some(Stmt { span, kind: StmtKind::Assert { condition, message } })
            }
            Token::Return => {
                self.advance();
                let value = if matches!(self.peek(), Token::Newline | Token::Nl | Token::Eof | Token::Dedent) {
                    None
                } else { Some(self.parse_expr()) };
                self.consume_newline();
                Some(Stmt { span, kind: StmtKind::Return(value) })
            }
            Token::Var => {
                let vd = self.parse_var_decl();
                Some(Stmt { span, kind: StmtKind::VarDecl(vd) })
            }
            Token::If => Some(self.parse_if_stmt(span)),
            Token::For => Some(self.parse_for_stmt(span)),
            Token::While => Some(self.parse_while_stmt(span)),
            Token::Match => Some(self.parse_match_stmt(span)),
            _ => {
                let expr = self.parse_expr();
                let kind = match self.peek() {
                    Token::Eq => {
                        // Collect all assignment targets for chained assign: a = b = value
                        let mut targets = vec![expr];
                        self.advance(); // consume first '='
                        loop {
                            let next = self.parse_expr();
                            if matches!(self.peek(), Token::Eq) {
                                targets.push(next);
                                self.advance(); // consume '='
                            } else {
                                // `next` is the final value
                                self.consume_newline();
                                if targets.len() == 1 {
                                    break StmtKind::Assign(AssignStmt { target: targets.remove(0), value: next });
                                } else {
                                    break StmtKind::ChainedAssign { targets, value: next };
                                }
                            }
                        }
                    }
                    Token::PlusEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::Add, value: v })
                    }
                    Token::MinusEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::Sub, value: v })
                    }
                    Token::StarEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::Mul, value: v })
                    }
                    Token::SlashEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::Div, value: v })
                    }
                    Token::PercentEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::Mod, value: v })
                    }
                    Token::AmpEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::BitAnd, value: v })
                    }
                    Token::PipeEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::BitOr, value: v })
                    }
                    Token::CaretEq => {
                        self.advance(); let v = self.parse_expr(); self.consume_newline();
                        StmtKind::AugAssign(AugAssignStmt { target: expr, op: AugAssignOp::BitXor, value: v })
                    }
                    _ => { self.consume_newline(); StmtKind::ExprStmt(expr) }
                };
                Some(Stmt { span, kind })
            }
        }
    }

    fn parse_var_decl(&mut self) -> VarDecl {
        self.advance(); // 'var'
        let name = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        if self.eat(&Token::ColonEq) {
            let init = Some(self.parse_expr());
            self.consume_newline();
            return VarDecl { name, type_hint: None, initializer: init, is_inferred: true, inferred_type: None };
        }
        let type_hint = if self.eat(&Token::Colon) { Some(self.parse_type_expr()) } else { None };
        let initializer = if self.eat(&Token::Eq) { Some(self.parse_expr()) } else { None };
        self.consume_newline();
        VarDecl { name, type_hint, initializer, is_inferred: false, inferred_type: None }
    }

    fn parse_if_stmt(&mut self, span: Span) -> Stmt {
        self.advance(); // 'if'
        let condition = self.parse_expr();
        self.eat(&Token::Colon);
        let then_body = self.parse_block();
        let mut elif_branches = Vec::new();
        let mut else_body = None;
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::Elif) {
                let elif_span = self.current_span();
                self.advance();
                let cond = self.parse_expr();
                self.eat(&Token::Colon);
                let body = self.parse_block();
                elif_branches.push(ElifBranch { span: elif_span, condition: cond, body });
            } else if matches!(self.peek(), Token::Else) {
                self.advance();
                self.eat(&Token::Colon);
                else_body = Some(self.parse_block());
                break;
            } else { break; }
        }
        Stmt { span, kind: StmtKind::If(IfStmt { condition, then_body, elif_branches, else_body }) }
    }

    fn parse_for_stmt(&mut self, span: Span) -> Stmt {
        self.advance(); // 'for'
        let var = self.parse_ident().unwrap_or_else(|| Spanned::dummy(String::new()));
        let type_hint = if self.eat(&Token::Colon) { Some(self.parse_type_expr()) } else { None };
        self.eat(&Token::In);
        let iterable = self.parse_expr();
        self.eat(&Token::Colon);
        let body = self.parse_block();
        Stmt { span, kind: StmtKind::For(ForStmt { variable: var, type_hint, iterable, body }) }
    }

    fn parse_while_stmt(&mut self, span: Span) -> Stmt {
        self.advance(); // 'while'
        let condition = self.parse_expr();
        self.eat(&Token::Colon);
        let body = self.parse_block();
        Stmt { span, kind: StmtKind::While(WhileStmt { condition, body }) }
    }

    fn parse_match_stmt(&mut self, span: Span) -> Stmt {
        self.advance(); // 'match'
        let value = self.parse_expr();
        self.eat(&Token::Colon);
        if matches!(self.peek(), Token::Newline | Token::Nl) { self.advance(); }
        let mut arms = Vec::new();
        if self.eat(&Token::Indent) {
            loop {
                self.skip_newlines();
                if matches!(self.peek(), Token::Dedent | Token::Eof) { break; }
                let arm_span = self.current_span();
                let pattern = self.parse_match_pattern();
                let guard = if let Token::Ident(kw) = self.peek().clone() {
                    if kw == "when" { self.advance(); Some(self.parse_expr()) } else { None }
                } else { None };
                self.eat(&Token::Colon);
                let body = self.parse_block();
                arms.push(MatchArm { span: arm_span, pattern, guard, body });
            }
            self.eat(&Token::Dedent);
        } else {
            // Flat mode: loop while current token can start a match arm pattern.
            loop {
                self.skip_newlines();
                if !self.can_start_match_pattern() { break; }
                let arm_span = self.current_span();
                let pattern = self.parse_match_pattern();
                let guard = if let Token::Ident(kw) = self.peek().clone() {
                    if kw == "when" { self.advance(); Some(self.parse_expr()) } else { None }
                } else { None };
                self.eat(&Token::Colon);
                let body = self.parse_block();
                arms.push(MatchArm { span: arm_span, pattern, guard, body });
            }
        }
        Stmt { span, kind: StmtKind::Match(MatchStmt { value, arms }) }
    }

    fn can_start_match_pattern(&self) -> bool {
        matches!(self.peek(),
            Token::IntLit(_) | Token::FloatLit(_) | Token::StringLit(_)
            | Token::BoolLit(_) | Token::Null | Token::Minus
            | Token::LBracket | Token::DotDot | Token::Ident(_))
    }

    fn parse_match_pattern(&mut self) -> MatchPattern {
        let first = self.parse_single_match_pattern();
        if matches!(self.peek(), Token::Comma) {
            let mut alts = vec![first];
            while self.eat(&Token::Comma) {
                if matches!(self.peek(), Token::Colon | Token::Eof) { break; }
                if let Token::Ident(kw) = self.peek() { if kw == "when" { break; } }
                alts.push(self.parse_single_match_pattern());
            }
            return MatchPattern::Alternative(alts);
        }
        first
    }

    fn parse_single_match_pattern(&mut self) -> MatchPattern {
        match self.peek().clone() {
            Token::Ident(n) if n == "_" => { self.advance(); MatchPattern::Wildcard }
            Token::DotDot => { self.advance(); MatchPattern::Rest }
            Token::Var => {
                // var-keyword binding pattern: `var name`
                self.advance(); // consume 'var'
                let ident_span = self.current_span();
                if let Token::Ident(n) = self.peek().clone() {
                    self.advance();
                    MatchPattern::Binding { name: Spanned::new(n, ident_span), inferred_type: None }
                } else {
                    MatchPattern::Wildcard
                }
            }
            Token::LBracket => {
                self.advance();
                let mut elems = Vec::new();
                while !matches!(self.peek(), Token::RBracket | Token::Eof) {
                    elems.push(self.parse_single_match_pattern());
                    if !self.eat(&Token::Comma) { break; }
                }
                self.eat(&Token::RBracket);
                MatchPattern::Array(elems)
            }
            Token::IntLit(_) | Token::FloatLit(_) | Token::StringLit(_)
            | Token::BoolLit(_) | Token::Null => {
                MatchPattern::Literal(self.parse_primary_expr())
            }
            Token::Minus => {
                // Negative number literal in pattern
                let span = self.current_span();
                self.advance();
                let inner = self.parse_primary_expr();
                MatchPattern::Literal(Expr {
                    span, inferred_type: None,
                    kind: ExprKind::UnaryOp(UnaryOp::Neg, Box::new(inner)),
                })
            }
            Token::Ident(_) => {
                let ident_span = self.current_span();
                let name = if let Token::Ident(n) = self.peek().clone() { n } else { unreachable!() };
                self.advance();
                if matches!(self.peek(), Token::Dot) {
                    self.advance();
                    let variant_span = self.current_span();
                    let variant_name = if let Token::Ident(n) = self.peek().clone() { self.advance(); n } else { String::new() };
                    MatchPattern::EnumVariant {
                        enum_name: Spanned::new(name, ident_span),
                        variant: Spanned::new(variant_name, variant_span),
                    }
                } else {
                    MatchPattern::Binding { name: Spanned::new(name, ident_span), inferred_type: None }
                }
            }
            // Unrecognised token — advance past it to avoid infinite loops in the
            // match-arm parsing loop (which runs until Dedent/Eof, not on token type).
            _ => { self.advance(); MatchPattern::Wildcard }
        }
    }

    // ── Expressions ───────────────────────────────────────────────────────────

    fn parse_expr(&mut self) -> Expr { self.parse_as_expr() }

    fn parse_as_expr(&mut self) -> Expr {
        let mut lhs = self.parse_ternary_expr();
        while matches!(self.peek(), Token::As) {
            let span = lhs.span.clone();
            self.advance();
            let ts = self.current_span();
            let type_name = if let Token::Ident(n) = self.peek().clone() { self.advance(); n } else { String::new() };
            let rhs = Expr { span: ts, inferred_type: None, kind: ExprKind::Name(type_name) };
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::As, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_ternary_expr(&mut self) -> Expr {
        let then_expr = self.parse_or_expr();
        if matches!(self.peek(), Token::If) {
            let span = then_expr.span.clone();
            self.advance();
            let condition = self.parse_or_expr();
            self.eat(&Token::Else);
            let else_expr = self.parse_ternary_expr();
            return Expr { span, inferred_type: None, kind: ExprKind::Ternary {
                condition: Box::new(condition),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            }};
        }
        then_expr
    }

    fn parse_or_expr(&mut self) -> Expr {
        let mut lhs = self.parse_and_expr();
        while matches!(self.peek(), Token::Or) {
            let span = lhs.span.clone(); self.advance();
           
            let rhs = self.parse_and_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::Or, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_and_expr(&mut self) -> Expr {
        let mut lhs = self.parse_not_expr();
        while matches!(self.peek(), Token::And) {
            let span = lhs.span.clone(); self.advance();
           
            let rhs = self.parse_not_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::And, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_not_expr(&mut self) -> Expr {
        if matches!(self.peek(), Token::Not) {
            let span = self.current_span(); self.advance();
            let operand = self.parse_not_expr();
            return Expr { span, inferred_type: None, kind: ExprKind::UnaryOp(UnaryOp::Not, Box::new(operand)) };
        }
        self.parse_in_expr()
    }

    fn parse_in_expr(&mut self) -> Expr {
        let mut lhs = self.parse_cmp_expr();
        loop {
            match self.peek() {
                Token::In => {
                    let span = lhs.span.clone(); self.advance();
                    let rhs = self.parse_cmp_expr();
                    lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::In, Box::new(rhs)) };
                }
                Token::Not if matches!(self.peek_at(1), Token::In) => {
                    let span = lhs.span.clone(); self.advance(); self.advance();
                    let rhs = self.parse_cmp_expr();
                    lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::NotIn, Box::new(rhs)) };
                }
                _ => break,
            }
        }
        lhs
    }

    fn parse_cmp_expr(&mut self) -> Expr {
        let lhs = self.parse_bitor_expr();
        let op = match self.peek() {
            Token::EqEq => BinOp::Eq, Token::BangEq => BinOp::Ne,
            Token::Lt => BinOp::Lt,   Token::Gt => BinOp::Gt,
            Token::LtEq => BinOp::Le, Token::GtEq => BinOp::Ge,
            _ => return lhs,
        };
        let span = lhs.span.clone(); self.advance();
        let rhs = self.parse_bitor_expr();
        Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), op, Box::new(rhs)) }
    }

    fn parse_bitor_expr(&mut self) -> Expr {
        let mut lhs = self.parse_bitxor_expr();
        while matches!(self.peek(), Token::Pipe) {
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_bitxor_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::BitOr, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_bitxor_expr(&mut self) -> Expr {
        let mut lhs = self.parse_bitand_expr();
        while matches!(self.peek(), Token::Caret) {
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_bitand_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::BitXor, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_bitand_expr(&mut self) -> Expr {
        let mut lhs = self.parse_shift_expr();
        while matches!(self.peek(), Token::Amp) {
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_shift_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::BitAnd, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_shift_expr(&mut self) -> Expr {
        let mut lhs = self.parse_additive_expr();
        loop {
            let op = match self.peek() { Token::LtLt => BinOp::Shl, Token::GtGt => BinOp::Shr, _ => break };
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_additive_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), op, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_additive_expr(&mut self) -> Expr {
        let mut lhs = self.parse_multiplicative_expr();
        loop {
            let op = match self.peek() { Token::Plus => BinOp::Add, Token::Minus => BinOp::Sub, _ => break };
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_multiplicative_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), op, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_multiplicative_expr(&mut self) -> Expr {
        let mut lhs = self.parse_unary_prefix_expr();
        loop {
            let op = match self.peek() {
                Token::Star => BinOp::Mul, Token::Slash => BinOp::Div, Token::Percent => BinOp::Mod, _ => break
            };
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_unary_prefix_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), op, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_unary_prefix_expr(&mut self) -> Expr {
        match self.peek() {
            Token::Minus => {
                let span = self.current_span(); self.advance();
                let operand = self.parse_bitnot_expr();
                Expr { span, inferred_type: None, kind: ExprKind::UnaryOp(UnaryOp::Neg, Box::new(operand)) }
            }
            Token::Plus => { self.advance(); self.parse_bitnot_expr() }
            _ => self.parse_bitnot_expr(),
        }
    }

    fn parse_bitnot_expr(&mut self) -> Expr {
        if matches!(self.peek(), Token::Tilde) {
            let span = self.current_span(); self.advance();
            let operand = self.parse_pow_expr();
            return Expr { span, inferred_type: None, kind: ExprKind::UnaryOp(UnaryOp::BitNot, Box::new(operand)) };
        }
        self.parse_pow_expr()
    }

    fn parse_pow_expr(&mut self) -> Expr {
        let mut lhs = self.parse_is_expr();
        while matches!(self.peek(), Token::StarStar) {
            let span = lhs.span.clone(); self.advance();
            let rhs = self.parse_is_expr();
            lhs = Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), BinOp::Pow, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_is_expr(&mut self) -> Expr {
        let lhs = self.parse_await_postfix_expr();
        if matches!(self.peek(), Token::Is) {
            let span = lhs.span.clone(); self.advance();
            let is_not = if matches!(self.peek(), Token::Not) { self.advance(); true } else { false };
            let ts = self.current_span();
            let type_name = if let Token::Ident(n) = self.peek().clone() { self.advance(); n } else { String::new() };
            let rhs = Expr { span: ts, inferred_type: None, kind: ExprKind::Name(type_name) };
            let op = if is_not { BinOp::IsNot } else { BinOp::Is };
            return Expr { span, inferred_type: None, kind: ExprKind::BinOp(Box::new(lhs), op, Box::new(rhs)) };
        }
        lhs
    }

    fn parse_await_postfix_expr(&mut self) -> Expr {
        if matches!(self.peek(), Token::Await) {
            let span = self.current_span(); self.advance();
            let inner = self.parse_postfix_expr();
            return Expr { span, inferred_type: None, kind: ExprKind::Await(Box::new(inner)) };
        }
        self.parse_postfix_expr()
    }

    fn parse_postfix_expr(&mut self) -> Expr {
        let mut expr = self.parse_primary_expr();
        loop {
            match self.peek() {
                Token::LBracket => {
                    let span = expr.span.clone(); self.advance();
                    // Detect slice syntax: arr[:b], arr[a:b], arr[a:]
                    if matches!(self.peek(), Token::Colon) {
                        // arr[:b] — no start
                        self.advance(); // consume ':'
                        let stop = if matches!(self.peek(), Token::RBracket) {
                            None
                        } else {
                            Some(Box::new(self.parse_expr()))
                        };
                        self.eat(&Token::RBracket);
                        expr = Expr { span, inferred_type: None, kind: ExprKind::Slice {
                            object: Box::new(expr), start: None, stop,
                        }};
                    } else {
                        let first = self.parse_expr();
                        if matches!(self.peek(), Token::Colon) {
                            // arr[a:b] or arr[a:]
                            self.advance(); // consume ':'
                            let stop = if matches!(self.peek(), Token::RBracket) {
                                None
                            } else {
                                Some(Box::new(self.parse_expr()))
                            };
                            self.eat(&Token::RBracket);
                            expr = Expr { span, inferred_type: None, kind: ExprKind::Slice {
                                object: Box::new(expr), start: Some(Box::new(first)), stop,
                            }};
                        } else {
                            self.eat(&Token::RBracket);
                            expr = Expr { span, inferred_type: None, kind: ExprKind::Subscript(Box::new(expr), Box::new(first)) };
                        }
                    }
                }
                Token::Dot => {
                    let span = expr.span.clone(); self.advance();
                    let attr_span = self.current_span();
                    let attr_name = match self.peek().clone() {
                        Token::Ident(n) => { self.advance(); n }
                        other => { let s = format!("{other:?}"); self.advance(); s }
                    };
                    expr = Expr { span, inferred_type: None, kind: ExprKind::Attribute(Box::new(expr), Spanned::new(attr_name, attr_span)) };
                }
                Token::LParen => {
                    let span = expr.span.clone(); self.advance();
                    let (args, kwargs) = self.parse_call_args(); self.eat(&Token::RParen);
                    expr = Expr { span, inferred_type: None, kind: ExprKind::Call { callee: Box::new(expr), args, kwargs } };
                }
                _ => break,
            }
        }
        expr
    }

    fn parse_call_args(&mut self) -> (Vec<Expr>, Vec<(String, Expr)>) {
        let mut args = Vec::new();
        let mut kwargs = Vec::new();
        while !matches!(self.peek(), Token::RParen | Token::Eof) {
            let is_kwarg = matches!(self.peek(), Token::Ident(_)) && matches!(self.peek_at(1), Token::Eq);
            if is_kwarg {
                let name = if let Token::Ident(n) = self.peek().clone() { self.advance(); n } else { String::new() };
                self.advance(); // '='
                let value = self.parse_expr();
                kwargs.push((name, value));
            } else {
                args.push(self.parse_expr());
            }
            if !self.eat(&Token::Comma) { break; }
        }
        (args, kwargs)
    }

    fn parse_primary_expr(&mut self) -> Expr {
        let span = self.current_span();
        match self.peek().clone() {
            Token::IntLit(n) => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::IntLit(n) } }
            Token::FloatLit(f) => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::FloatLit(f) } }
            Token::StringLit(s) => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::StringLit(s) } }
            Token::BoolLit(b) => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::BoolLit(b) } }
            Token::Amp if matches!(self.peek_at(1), Token::StringLit(_)) => {
                self.advance(); // consume &
                let s = if let Token::StringLit(s) = self.peek().clone() { self.advance(); s } else { String::new() };
                Expr { span, inferred_type: None, kind: ExprKind::StringNameLit(s) }
            }
            Token::Caret if matches!(self.peek_at(1), Token::StringLit(_)) => {
                self.advance(); // consume ^
                let s = if let Token::StringLit(s) = self.peek().clone() { self.advance(); s } else { String::new() };
                // NodePath literal — represent as a string literal (Rust: NodePath::from("..."))
                Expr { span, inferred_type: None, kind: ExprKind::NodePathLit(s) }
            }
            Token::Null => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::Null } }
            Token::SelfKw => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::SelfExpr } }
            Token::Super => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::SuperExpr } }
            Token::Dollar => {
                self.advance();
                let path = self.parse_node_path();
                let ps = self.prev_span();
                Expr { span, inferred_type: None, kind: ExprKind::GetNode(Spanned::new(path, ps)) }
            }
            Token::Percent => {
                self.advance();
                let ns = self.current_span();
                let name = if let Token::Ident(n) = self.peek().clone() { self.advance(); n } else { String::new() };
                Expr { span, inferred_type: None, kind: ExprKind::UniqueNode(Spanned::new(name, ns)) }
            }
            Token::Func => self.parse_lambda_expr(span),
            Token::LParen => {
                self.advance();
                let inner = self.parse_expr();
                if !self.eat(&Token::RParen) {
                    let found = format!("{:?}", self.peek());
                    self.errors.push(ParseError {
                        message: format!("unclosed parenthesis: expected ')' found {found}"),
                        expected: ")".to_string(), found,
                        span: self.current_span(),
                    });
                }
                inner
            }
            Token::LBracket => {
                self.advance();
                let mut elems = Vec::new();
                while !matches!(self.peek(), Token::RBracket | Token::Eof) {
                    elems.push(self.parse_expr());
                    if !self.eat(&Token::Comma) { break; }
                }
                self.eat(&Token::RBracket);
                Expr { span, inferred_type: None, kind: ExprKind::Array(elems) }
            }
            Token::LBrace => {
                self.advance();
                let mut pairs = Vec::new();
                while !matches!(self.peek(), Token::RBrace | Token::Eof) {
                    let k = self.parse_expr(); self.eat(&Token::Colon); let v = self.parse_expr();
                    pairs.push((k, v));
                    if !self.eat(&Token::Comma) { break; }
                }
                self.eat(&Token::RBrace);
                Expr { span, inferred_type: None, kind: ExprKind::Dict(pairs) }
            }
            Token::Ident(name) => { self.advance(); Expr { span, inferred_type: None, kind: ExprKind::Name(name) } }
            _ => {
                let found = format!("{:?}", self.peek());
                self.errors.push(ParseError {
                    message: format!("unexpected token in expression: {found}"),
                    expected: "expression".to_string(), found: found.clone(),
                    span: span.clone(),
                });
                // Advance to prevent infinite loops — don't consume structural tokens.
                if !matches!(self.peek(), Token::Eof | Token::Newline | Token::Nl
                    | Token::Dedent | Token::RParen | Token::RBracket | Token::RBrace) {
                    self.advance();
                }
                Expr { span, inferred_type: None, kind: ExprKind::Null }
            }
        }
    }

    fn parse_node_path(&mut self) -> String {
        let mut parts = Vec::new();
        if let Token::Ident(n) = self.peek().clone() { self.advance(); parts.push(n); }
        while matches!(self.peek(), Token::Slash) {
            if let Token::Ident(_) = self.peek_at(1) {
                self.advance();
                if let Token::Ident(n) = self.peek().clone() { self.advance(); parts.push(n); }
            } else { break; }
        }
        parts.join("/")
    }

    fn parse_lambda_expr(&mut self, span: Span) -> Expr {
        self.advance(); // 'func'
        self.eat(&Token::LParen);
        let params = self.parse_param_list();
        self.eat(&Token::RParen);
        self.eat(&Token::Colon);
        let body = if matches!(self.peek(), Token::Newline | Token::Nl) {
            self.parse_block()
        } else {
            let e = self.parse_expr();
            let es = e.span.clone();
            vec![Stmt { span: es, kind: StmtKind::ExprStmt(e) }]
        };
        let is_coroutine = contains_await_shallow(&body);
        Expr { span, inferred_type: None, kind: ExprKind::Lambda { params, body, is_coroutine } }
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Returns true if any `Await` expression appears directly in `stmts`,
/// not recursing into nested `Lambda` or inner `Func` expressions.
fn contains_await_shallow(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| stmt_has_await_shallow(s))
}

fn stmt_has_await_shallow(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::ExprStmt(e) => expr_has_await_shallow(e),
        StmtKind::Return(Some(e)) => expr_has_await_shallow(e),
        StmtKind::Assign(a) => expr_has_await_shallow(&a.target) || expr_has_await_shallow(&a.value),
        StmtKind::AugAssign(a) => expr_has_await_shallow(&a.target) || expr_has_await_shallow(&a.value),
        StmtKind::VarDecl(v) => v.initializer.as_ref().map_or(false, |e| expr_has_await_shallow(e)),
        StmtKind::If(s) => {
            stmt_has_await_shallow_block(&s.then_body)
                || s.elif_branches.iter().any(|b| stmt_has_await_shallow_block(&b.body))
                || s.else_body.as_ref().map_or(false, |b| stmt_has_await_shallow_block(b))
                || expr_has_await_shallow(&s.condition)
        }
        StmtKind::While(s) => expr_has_await_shallow(&s.condition) || stmt_has_await_shallow_block(&s.body),
        StmtKind::For(s) => expr_has_await_shallow(&s.iterable) || stmt_has_await_shallow_block(&s.body),
        StmtKind::Match(s) => {
            expr_has_await_shallow(&s.value) || s.arms.iter().any(|a| stmt_has_await_shallow_block(&a.body))
        }
        _ => false,
    }
}

fn stmt_has_await_shallow_block(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| stmt_has_await_shallow(s))
}

fn expr_has_await_shallow(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Await(_) => true,
        // Do NOT recurse into Lambda — it has its own scope
        ExprKind::Lambda { .. } => false,
        ExprKind::BinOp(l, _, r) => expr_has_await_shallow(l) || expr_has_await_shallow(r),
        ExprKind::UnaryOp(_, e) => expr_has_await_shallow(e),
        ExprKind::Call { callee, args, kwargs } => {
            expr_has_await_shallow(callee)
                || args.iter().any(expr_has_await_shallow)
                || kwargs.iter().any(|(_, e)| expr_has_await_shallow(e))
        }
        ExprKind::Attribute(e, _) => expr_has_await_shallow(e),
        ExprKind::Subscript(e, i) => expr_has_await_shallow(e) || expr_has_await_shallow(i),
        ExprKind::Ternary { condition, then_expr, else_expr } => {
            expr_has_await_shallow(condition) || expr_has_await_shallow(then_expr) || expr_has_await_shallow(else_expr)
        }
        ExprKind::Array(elems) => elems.iter().any(expr_has_await_shallow),
        ExprKind::Dict(pairs) => pairs.iter().any(|(k, v)| expr_has_await_shallow(k) || expr_has_await_shallow(v)),
        _ => false,
    }
}
