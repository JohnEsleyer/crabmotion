pub mod token;
use token::{Token, TokenKind};
use crate::diagnostics::{Diagnostic, SourceSpan};

pub struct Lexer<'a> {
    source: &'a str,
    chars: Vec<(usize, char)>,
    cursor: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().collect(),
            cursor: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.cursor).map(|(_, c)| *c)
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.cursor + 1).map(|(_, c)| *c)
    }

    fn advance(&mut self) -> Option<char> {
        if let Some((_, c)) = self.chars.get(self.cursor) {
            let ch = *c;
            self.cursor += 1;
            if ch == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
            Some(ch)
        } else {
            None
        }
    }

    fn current_pos(&self) -> usize {
        self.chars.get(self.cursor).map(|(pos, _)| *pos).unwrap_or(self.source.len())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
                continue;
            }

            // Comments
            if ch == '/' && self.peek_next() == Some('/') {
                while let Some(c) = self.advance() {
                    if c == '\n' { break; }
                }
                continue;
            }

            let start_pos = self.current_pos();
            let start_line = self.line;
            let start_col = self.col;

            let make_span = |end_pos: usize| SourceSpan::new(start_pos, end_pos, start_line, start_col);

            match ch {
                '{' => { self.advance(); tokens.push(Token::new(TokenKind::OpenBrace, make_span(self.current_pos()))); }
                '}' => { self.advance(); tokens.push(Token::new(TokenKind::CloseBrace, make_span(self.current_pos()))); }
                '(' => { self.advance(); tokens.push(Token::new(TokenKind::OpenParen, make_span(self.current_pos()))); }
                ')' => { self.advance(); tokens.push(Token::new(TokenKind::CloseParen, make_span(self.current_pos()))); }
                ':' => { self.advance(); tokens.push(Token::new(TokenKind::Colon, make_span(self.current_pos()))); }
                ',' => { self.advance(); tokens.push(Token::new(TokenKind::Comma, make_span(self.current_pos()))); }
                '+' => { self.advance(); tokens.push(Token::new(TokenKind::Plus, make_span(self.current_pos()))); }
                '-' => {
                    if self.peek_next() == Some('>') {
                        self.advance();
                        self.advance();
                        tokens.push(Token::new(TokenKind::Arrow, make_span(self.current_pos())));
                    } else {
                        self.advance();
                        tokens.push(Token::new(TokenKind::Minus, make_span(self.current_pos())));
                    }
                }
                '.' => {
                    if self.peek_next() == Some('.') {
                        self.advance();
                        self.advance();
                        tokens.push(Token::new(TokenKind::DotDot, make_span(self.current_pos())));
                    } else {
                        return Err(Diagnostic::error("Unexpected isolated dot '.'", make_span(start_pos + 1)));
                    }
                }
                '#' => {
                    self.advance();
                    let mut hex = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_ascii_hexdigit() {
                            hex.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token::new(TokenKind::HexColor(format!("#{hex}")), make_span(self.current_pos())));
                }
                '"' => {
                    self.advance();
                    let mut text = String::new();
                    let mut closed = false;
                    while let Some(c) = self.advance() {
                        if c == '"' {
                            closed = true;
                            break;
                        }
                        text.push(c);
                    }
                    if !closed {
                        return Err(Diagnostic::error("Unterminated string literal", make_span(self.current_pos())));
                    }
                    tokens.push(Token::new(TokenKind::StringLit(text), make_span(self.current_pos())));
                }
                c if c.is_ascii_digit() => {
                    let token = self.lex_number_or_unit(start_pos, start_line, start_col)?;
                    tokens.push(token);
                }
                c if c.is_alphabetic() || c == '_' => {
                    let mut ident = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_alphanumeric() || c == '_' {
                            ident.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }

                    let kind = match ident.as_str() {
                        "project" => TokenKind::Project,
                        "component" => TokenKind::Component,
                        "box" => TokenKind::Box,
                        "text" => TokenKind::Text,
                        "clip" => TokenKind::Clip,
                        "audio" => TokenKind::Audio,
                        "overlay" => TokenKind::Overlay,
                        "transition" => TokenKind::Transition,
                        "effect" => TokenKind::Effect,
                        "at" => TokenKind::At,
                        "for" => TokenKind::For,
                        "ease" => TokenKind::Ease,
                        "spring" => TokenKind::Spring,
                        "animate" => TokenKind::Animate,
                        _ => TokenKind::Ident(ident),
                    };

                    tokens.push(Token::new(kind, make_span(self.current_pos())));
                }
                _ => {
                    let span = make_span(start_pos + 1);
                    return Err(Diagnostic::error(format!("Unexpected character: '{ch}'"), span));
                }
            }
        }

        tokens.push(Token::new(TokenKind::Eof, SourceSpan::new(self.source.len(), self.source.len(), self.line, self.col)));
        Ok(tokens)
    }

    fn lex_number_or_unit(&mut self, start_pos: usize, line: usize, col: usize) -> Result<Token, Diagnostic> {
        let mut num_str = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' {
                num_str.push(c);
                self.advance();
            } else {
                break;
            }
        }

        // Check for resolution e.g. 1920x1080
        if self.peek() == Some('x') && self.peek_next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            self.advance(); // consume 'x'
            let mut height_str = String::new();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    height_str.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
            let w = num_str.parse::<u32>().map_err(|_| Diagnostic::error("Invalid resolution width", SourceSpan::new(start_pos, self.current_pos(), line, col)))?;
            let h = height_str.parse::<u32>().map_err(|_| Diagnostic::error("Invalid resolution height", SourceSpan::new(start_pos, self.current_pos(), line, col)))?;
            return Ok(Token::new(TokenKind::Resolution(w, h), SourceSpan::new(start_pos, self.current_pos(), line, col)));
        }

        let num_val = num_str.parse::<f64>().map_err(|_| Diagnostic::error("Invalid numeric literal", SourceSpan::new(start_pos, self.current_pos(), line, col)))?;

        // Units
        let mut unit = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphabetic() || c == '%' {
                unit.push(c);
                self.advance();
            } else {
                break;
            }
        }

        let kind = match unit.as_str() {
            "s" => TokenKind::Seconds(num_val),
            "ms" => TokenKind::Milliseconds(num_val),
            "px" => TokenKind::Pixels(num_val as f32),
            "%" => TokenKind::Percentage(num_val as f32),
            "fps" => TokenKind::Fps(num_val),
            "" => TokenKind::Number(num_val),
            other => {
                return Err(Diagnostic::error(
                    format!("Unknown unit '{other}' on number {num_val}"),
                    SourceSpan::new(start_pos, self.current_pos(), line, col),
                ));
            }
        };

        Ok(Token::new(kind, SourceSpan::new(start_pos, self.current_pos(), line, col)))
    }
}
