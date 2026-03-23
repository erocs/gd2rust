//! GDScript lexer — converts raw source text into a flat token stream.
//!
//! See `docs/api/lexer.md` for the full API specification.

use std::path::PathBuf;
use crate::shared::{Span, Spanned, Diagnostic};

#[cfg(test)]
mod tests;

// ── Token ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    BoolLit(bool),
    Null,

    // Identifiers & annotations
    Ident(String),
    Annotation(String),

    // Keywords
    And,
    As,
    Assert,
    Await,
    Break,
    Breakpoint,
    ClassName,
    Class,
    Const,
    Continue,
    Elif,
    Else,
    Enum,
    Extends,
    For,
    Func,
    If,
    In,
    Is,
    Match,
    Not,
    Or,
    Pass,
    Return,
    SelfKw,
    Signal,
    Static,
    Super,
    Var,
    Void,
    While,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    Amp,
    Pipe,
    Caret,
    Tilde,
    LtLt,
    GtGt,

    // Comparison
    EqEq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,

    // Assignment
    Eq,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    AmpEq,
    PipeEq,
    CaretEq,

    // Delimiters
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Dot,
    DotDot,
    Colon,
    Arrow,
    ColonEq,
    Dollar,

    // Structure
    Newline,
    Indent,
    Dedent,
    Nl,
    Eof,
}

// ── LexError ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl LexError {
    pub fn into_diagnostic(self) -> Diagnostic {
        Diagnostic::error(self.message, self.span)
    }
}

// ── PartialEq helpers ─────────────────────────────────────────────────────────

impl PartialEq<Token> for Spanned<Token> {
    fn eq(&self, other: &Token) -> bool {
        &self.value == other
    }
}

// ── lex() ─────────────────────────────────────────────────────────────────────

pub fn lex(source: &str, file: PathBuf) -> (Vec<Spanned<Token>>, Vec<LexError>) {
    Lexer::new(source, file).tokenize()
}

// ── Internal Lexer ────────────────────────────────────────────────────────────

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: u32,
    col: u32,
    file: PathBuf,
    tokens: Vec<Spanned<Token>>,
    errors: Vec<LexError>,
    indent_stack: Vec<usize>,
    any_newline_seen: bool,
    /// Bracket nesting depth for (, [, {. When > 0, newlines are suppressed
    /// (treated as whitespace) so multi-line expressions inside brackets don't
    /// emit spurious Newline/Indent/Dedent tokens.
    bracket_depth: i32,
}

impl Lexer {
    fn new(source: &str, file: PathBuf) -> Self {
        Lexer {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            file,
            tokens: Vec::new(),
            errors: Vec::new(),
            indent_stack: vec![0],
            any_newline_seen: false,
            bracket_depth: 0,
        }
    }

    fn span(&self, line: u32, col: u32, len: u32) -> Span {
        Span::new(self.file.clone(), line, col, len)
    }

    fn push(&mut self, token: Token, line: u32, col: u32, len: u32) {
        let span = self.span(line, col, len);
        self.tokens.push(Spanned::new(token, span));
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn tokenize(mut self) -> (Vec<Spanned<Token>>, Vec<LexError>) {
        let mut at_start_of_logical_line = true;

        loop {
            if at_start_of_logical_line {
                at_start_of_logical_line = false;

                // Count leading whitespace (indentation)
                let indent_start_pos = self.pos;
                let mut indent: usize = 0;
                while self.pos < self.chars.len()
                    && (self.chars[self.pos] == ' ' || self.chars[self.pos] == '\t')
                {
                    if self.chars[self.pos] == '\t' {
                        indent += 4;
                    } else {
                        indent += 1;
                    }
                    self.pos += 1;
                    self.col += 1;
                }
                let _ = indent_start_pos;

                // Check if rest of line is blank or comment-only
                let first = self.chars.get(self.pos).copied();
                let rest_is_empty =
                    self.pos >= self.chars.len() || first == Some('\n') || first == Some('#');

                if rest_is_empty {
                    // Skip comment if present
                    while self.pos < self.chars.len() && self.chars[self.pos] != '\n' {
                        self.pos += 1;
                        self.col += 1;
                    }
                    if self.pos < self.chars.len() && self.chars[self.pos] == '\n' {
                        let span = self.span(self.line, 1, 1);
                        self.tokens.push(Spanned::new(Token::Nl, span));
                        self.pos += 1;
                        self.line += 1;
                        self.col = 1;
                        at_start_of_logical_line = true;
                    }
                    // else: EOF after blank line — exit on next loop check
                    continue;
                }

                // Handle indentation changes
                let current_level = *self.indent_stack.last().unwrap();

                if indent > current_level {
                    if !self.any_newline_seen {
                        // Unexpected indentation at start of file
                        let span = self.span(self.line, 1, indent as u32);
                        self.errors.push(LexError {
                            message: "unexpected indentation".to_string(),
                            span,
                        });
                    }
                    self.indent_stack.push(indent);
                    let span = self.span(self.line, 1, indent as u32);
                    self.tokens.push(Spanned::new(Token::Indent, span));
                } else if indent < current_level {
                    // Pop levels, emitting Dedent for each
                    while self.indent_stack.len() > 1 && *self.indent_stack.last().unwrap() > indent {
                        self.indent_stack.pop();
                        let span = self.span(self.line, 1, 0);
                        self.tokens.push(Spanned::new(Token::Dedent, span));
                    }
                    if *self.indent_stack.last().unwrap() != indent {
                        let span = self.span(self.line, 1, indent as u32);
                        self.errors.push(LexError {
                            message: "mismatched indentation".to_string(),
                            span,
                        });
                    }
                }
                // indent == current_level: nothing to do
                // Fall through to token lexing
            }

            // Check for EOF
            if self.pos >= self.chars.len() {
                break;
            }

            let c = self.chars[self.pos];

            // Skip horizontal whitespace
            if c == ' ' || c == '\t' {
                self.pos += 1;
                self.col += 1;
                continue;
            }

            match c {
                '\n' => {
                    let line = self.line;
                    let col = self.col;
                    self.pos += 1;
                    self.line += 1;
                    self.col = 1;
                    if self.bracket_depth > 0 {
                        // Inside brackets: treat newline as whitespace — no token, no indent handling.
                        continue;
                    }
                    let span = self.span(line, col, 1);
                    self.tokens.push(Spanned::new(Token::Newline, span));
                    self.any_newline_seen = true;
                    at_start_of_logical_line = true;
                }
                '#' => {
                    // Inline comment — skip to end of line
                    while self.pos < self.chars.len() && self.chars[self.pos] != '\n' {
                        self.pos += 1;
                        self.col += 1;
                    }
                }
                '\\' if self.peek_at(1) == Some('\n') => {
                    // Line continuation — consume '\' and '\n', skip leading whitespace
                    // on the next line, and emit nothing. The continued line is treated
                    // as if it were part of the same logical line.
                    self.pos += 2;
                    self.line += 1;
                    self.col = 1;
                    while self.pos < self.chars.len()
                        && (self.chars[self.pos] == ' ' || self.chars[self.pos] == '\t')
                    {
                        self.pos += 1;
                        self.col += 1;
                    }
                }
                _ => {
                    self.lex_token();
                }
            }
        }

        // Emit pending Dedents
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            let span = self.span(self.line, self.col, 0);
            self.tokens.push(Spanned::new(Token::Dedent, span));
        }

        // Emit EOF
        let span = self.span(self.line, self.col, 0);
        self.tokens.push(Spanned::new(Token::Eof, span));

        (self.tokens, self.errors)
    }

    fn lex_token(&mut self) {
        let start_line = self.line;
        let start_col = self.col;
        let c = self.chars[self.pos];

        match c {
            'a'..='z' | 'A'..='Z' | '_' => self.lex_ident_or_keyword(start_line, start_col),
            '0'..='9' => self.lex_number(start_line, start_col),
            '"' if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') => {
                self.lex_triple_string(start_line, start_col);
            }
            '"' | '\'' => self.lex_string(start_line, start_col),
            '@' => self.lex_annotation(start_line, start_col),

            '+' => self.lex_maybe_eq(Token::Plus, Token::PlusEq, start_line, start_col),
            '-' => {
                if self.peek_at(1) == Some('>') {
                    self.push(Token::Arrow, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.lex_maybe_eq(Token::Minus, Token::MinusEq, start_line, start_col);
                }
            }
            '*' => {
                if self.peek_at(1) == Some('*') {
                    self.push(Token::StarStar, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.lex_maybe_eq(Token::Star, Token::StarEq, start_line, start_col);
                }
            }
            '/' => self.lex_maybe_eq(Token::Slash, Token::SlashEq, start_line, start_col),
            '%' => self.lex_maybe_eq(Token::Percent, Token::PercentEq, start_line, start_col),
            '&' => self.lex_maybe_eq(Token::Amp, Token::AmpEq, start_line, start_col),
            '|' => self.lex_maybe_eq(Token::Pipe, Token::PipeEq, start_line, start_col),
            '^' => self.lex_maybe_eq(Token::Caret, Token::CaretEq, start_line, start_col),
            '~' => {
                self.push(Token::Tilde, start_line, start_col, 1);
                self.pos += 1;
                self.col += 1;
            }
            '<' => {
                if self.peek_at(1) == Some('<') {
                    self.push(Token::LtLt, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else if self.peek_at(1) == Some('=') {
                    self.push(Token::LtEq, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.push(Token::Lt, start_line, start_col, 1);
                    self.pos += 1;
                    self.col += 1;
                }
            }
            '>' => {
                if self.peek_at(1) == Some('>') {
                    self.push(Token::GtGt, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else if self.peek_at(1) == Some('=') {
                    self.push(Token::GtEq, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.push(Token::Gt, start_line, start_col, 1);
                    self.pos += 1;
                    self.col += 1;
                }
            }
            '=' => {
                if self.peek_at(1) == Some('=') {
                    self.push(Token::EqEq, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.push(Token::Eq, start_line, start_col, 1);
                    self.pos += 1;
                    self.col += 1;
                }
            }
            '!' => {
                if self.peek_at(1) == Some('=') {
                    self.push(Token::BangEq, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.errors.push(LexError {
                        message: format!("unexpected character '{c}'"),
                        span: self.span(start_line, start_col, 1),
                    });
                    self.pos += 1;
                    self.col += 1;
                }
            }
            ':' => {
                if self.peek_at(1) == Some('=') {
                    self.push(Token::ColonEq, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.push(Token::Colon, start_line, start_col, 1);
                    self.pos += 1;
                    self.col += 1;
                }
            }
            '.' => {
                if self.peek_at(1) == Some('.') {
                    self.push(Token::DotDot, start_line, start_col, 2);
                    self.pos += 2;
                    self.col += 2;
                } else {
                    self.push(Token::Dot, start_line, start_col, 1);
                    self.pos += 1;
                    self.col += 1;
                }
            }
            '(' => { self.bracket_depth += 1; self.push(Token::LParen, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            ')' => { self.bracket_depth -= 1; self.push(Token::RParen, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            '[' => { self.bracket_depth += 1; self.push(Token::LBracket, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            ']' => { self.bracket_depth -= 1; self.push(Token::RBracket, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            '{' => { self.bracket_depth += 1; self.push(Token::LBrace, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            '}' => { self.bracket_depth -= 1; self.push(Token::RBrace, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            ',' => { self.push(Token::Comma, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            '$' => { self.push(Token::Dollar, start_line, start_col, 1); self.pos += 1; self.col += 1; }
            _ => {
                self.errors.push(LexError {
                    message: format!("unexpected character '{c}'"),
                    span: self.span(start_line, start_col, 1),
                });
                self.pos += 1;
                self.col += 1;
            }
        }
    }

    fn lex_maybe_eq(&mut self, plain: Token, with_eq: Token, line: u32, col: u32) {
        if self.peek_at(1) == Some('=') {
            self.push(with_eq, line, col, 2);
            self.pos += 2;
            self.col += 2;
        } else {
            self.push(plain, line, col, 1);
            self.pos += 1;
            self.col += 1;
        }
    }

    fn lex_ident_or_keyword(&mut self, start_line: u32, start_col: u32) {
        let start = self.pos;
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
        {
            self.pos += 1;
            self.col += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        let len = (self.pos - start) as u32;
        let span = self.span(start_line, start_col, len);

        let token = match name.as_str() {
            "and" => Token::And,
            "as" => Token::As,
            "assert" => Token::Assert,
            "await" => Token::Await,
            "break" => Token::Break,
            "breakpoint" => Token::Breakpoint,
            "class_name" => Token::ClassName,
            "class" => Token::Class,
            "const" => Token::Const,
            "continue" => Token::Continue,
            "elif" => Token::Elif,
            "else" => Token::Else,
            "enum" => Token::Enum,
            "extends" => Token::Extends,
            "false" => Token::BoolLit(false),
            "for" => Token::For,
            "func" => Token::Func,
            "if" => Token::If,
            "in" => Token::In,
            "is" => Token::Is,
            "match" => Token::Match,
            "not" => Token::Not,
            "null" => Token::Null,
            "or" => Token::Or,
            "pass" => Token::Pass,
            "return" => Token::Return,
            "self" => Token::SelfKw,
            "signal" => Token::Signal,
            "static" => Token::Static,
            "super" => Token::Super,
            "true" => Token::BoolLit(true),
            "var" => Token::Var,
            "void" => Token::Void,
            "while" => Token::While,
            _ => Token::Ident(name),
        };

        self.tokens.push(Spanned::new(token, span));
    }

    fn lex_number(&mut self, start_line: u32, start_col: u32) {
        let start = self.pos;

        // Check for 0x or 0b prefix
        if self.chars[self.pos] == '0' {
            match self.peek_at(1) {
                Some('x') | Some('X') => {
                    self.pos += 2;
                    self.col += 2;
                    let hex_start = self.pos;
                    while self.pos < self.chars.len()
                        && (self.chars[self.pos].is_ascii_hexdigit() || self.chars[self.pos] == '_')
                    {
                        self.pos += 1;
                        self.col += 1;
                    }
                    let hex_str: String = self.chars[hex_start..self.pos]
                        .iter()
                        .filter(|&&c| c != '_')
                        .collect();
                    let value = i64::from_str_radix(&hex_str, 16).unwrap_or(0);
                    let len = (self.pos - start) as u32;
                    let span = self.span(start_line, start_col, len);
                    self.tokens.push(Spanned::new(Token::IntLit(value), span));
                    return;
                }
                Some('b') | Some('B') => {
                    self.pos += 2;
                    self.col += 2;
                    let bin_start = self.pos;
                    while self.pos < self.chars.len()
                        && (self.chars[self.pos] == '0'
                            || self.chars[self.pos] == '1'
                            || self.chars[self.pos] == '_')
                    {
                        self.pos += 1;
                        self.col += 1;
                    }
                    let bin_str: String = self.chars[bin_start..self.pos]
                        .iter()
                        .filter(|&&c| c != '_')
                        .collect();
                    let value = i64::from_str_radix(&bin_str, 2).unwrap_or(0);
                    let len = (self.pos - start) as u32;
                    let span = self.span(start_line, start_col, len);
                    self.tokens.push(Spanned::new(Token::IntLit(value), span));
                    return;
                }
                _ => {}
            }
        }

        // Consume decimal digits (with optional underscores)
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '_')
        {
            self.pos += 1;
            self.col += 1;
        }

        let mut is_float = false;

        // Check for decimal point (but not .. range operator)
        if self.pos < self.chars.len() && self.chars[self.pos] == '.' {
            if self.peek_at(1) == Some('.') {
                // It's the range `..` operator — do not consume the dot
            } else {
                is_float = true;
                self.pos += 1; // consume '.'
                self.col += 1;
                while self.pos < self.chars.len()
                    && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '_')
                {
                    self.pos += 1;
                    self.col += 1;
                }
            }
        }

        // Check for exponent
        if self.pos < self.chars.len()
            && (self.chars[self.pos] == 'e' || self.chars[self.pos] == 'E')
        {
            is_float = true;
            self.pos += 1;
            self.col += 1;
            // Optional sign
            if self.pos < self.chars.len()
                && (self.chars[self.pos] == '+' || self.chars[self.pos] == '-')
            {
                self.pos += 1;
                self.col += 1;
            }
            while self.pos < self.chars.len()
                && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '_')
            {
                self.pos += 1;
                self.col += 1;
            }
        }

        let num_str: String = self.chars[start..self.pos]
            .iter()
            .filter(|&&c| c != '_')
            .collect();
        let len = (self.pos - start) as u32;
        let span = self.span(start_line, start_col, len);

        if is_float {
            let value: f64 = num_str.parse().unwrap_or(0.0);
            self.tokens.push(Spanned::new(Token::FloatLit(value), span));
        } else {
            let value: i64 = num_str.parse().unwrap_or(0);
            self.tokens.push(Spanned::new(Token::IntLit(value), span));
        }
    }

    fn lex_string(&mut self, start_line: u32, start_col: u32) {
        let token_start = self.pos;
        let quote = self.chars[self.pos];
        self.pos += 1;
        self.col += 1;

        let mut value = String::new();
        let mut terminated = false;

        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c == quote {
                self.pos += 1;
                self.col += 1;
                terminated = true;
                break;
            } else if c == '\n' {
                // Unterminated string
                break;
            } else if c == '\\' {
                self.pos += 1;
                self.col += 1;
                if self.pos >= self.chars.len() {
                    break;
                }
                let esc_line = self.line;
                let esc_col = self.col - 1; // col of the backslash
                let esc = self.chars[self.pos];
                self.pos += 1;
                self.col += 1;
                match esc {
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    '\'' => value.push('\''),
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    'b' => value.push('\x08'),
                    'a' => value.push('\x07'),
                    'u' => {
                        if self.pos < self.chars.len() && self.chars[self.pos] == '{' {
                            self.pos += 1;
                            self.col += 1;
                            let hex_start = self.pos;
                            while self.pos < self.chars.len() && self.chars[self.pos] != '}' {
                                self.pos += 1;
                                self.col += 1;
                            }
                            let hex_str: String =
                                self.chars[hex_start..self.pos].iter().collect();
                            if self.pos < self.chars.len() && self.chars[self.pos] == '}' {
                                self.pos += 1;
                                self.col += 1;
                            }
                            if let Ok(code) = u32::from_str_radix(&hex_str, 16) {
                                if let Some(ch) = char::from_u32(code) {
                                    value.push(ch);
                                }
                            }
                        } else {
                            let span = self.span(esc_line, esc_col, 2);
                            self.errors.push(LexError {
                                message: "invalid escape sequence '\\u' (expected '{')".to_string(),
                                span,
                            });
                        }
                    }
                    other => {
                        let span = self.span(esc_line, esc_col, 2);
                        self.errors.push(LexError {
                            message: format!("invalid escape sequence '\\{other}'"),
                            span,
                        });
                        // Don't push to value on invalid escape
                    }
                }
            } else {
                value.push(c);
                self.pos += 1;
                self.col += 1;
            }
        }

        if !terminated {
            let len = (self.pos - token_start) as u32;
            self.errors.push(LexError {
                message: "unterminated string literal".to_string(),
                span: self.span(start_line, start_col, len.max(1)),
            });
        }

        let len = (self.pos - token_start) as u32;
        let span = self.span(start_line, start_col, len);
        self.tokens.push(Spanned::new(Token::StringLit(value), span));
    }

    fn lex_triple_string(&mut self, start_line: u32, start_col: u32) {
        let token_start = self.pos;
        // consume the opening """
        self.pos += 3;
        self.col += 3;

        let mut value = String::new();
        let mut terminated = false;

        while self.pos < self.chars.len() {
            // Check for closing """
            if self.chars[self.pos] == '"'
                && self.peek_at(1) == Some('"')
                && self.peek_at(2) == Some('"')
            {
                self.pos += 3;
                self.col += 3;
                terminated = true;
                break;
            }
            let c = self.chars[self.pos];
            if c == '\n' {
                value.push('\n');
                self.pos += 1;
                self.line += 1;
                self.col = 1;
            } else {
                value.push(c);
                self.pos += 1;
                self.col += 1;
            }
        }

        if !terminated {
            let len = (self.pos - token_start) as u32;
            self.errors.push(LexError {
                message: "unterminated triple-quoted string literal".to_string(),
                span: self.span(start_line, start_col, len.max(1)),
            });
        }

        let len = (self.pos - token_start) as u32;
        let span = self.span(start_line, start_col, len);
        self.tokens.push(Spanned::new(Token::StringLit(value), span));
    }

    fn lex_annotation(&mut self, start_line: u32, start_col: u32) {
        let token_start = self.pos;
        self.pos += 1; // consume '@'
        self.col += 1;
        let name_start = self.pos;
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
        {
            self.pos += 1;
            self.col += 1;
        }
        let name: String = self.chars[name_start..self.pos].iter().collect();
        let len = (self.pos - token_start) as u32;
        let span = self.span(start_line, start_col, len);
        self.tokens.push(Spanned::new(Token::Annotation(name), span));
    }
}
