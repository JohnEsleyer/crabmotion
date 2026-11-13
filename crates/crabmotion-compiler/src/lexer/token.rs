use crate::diagnostics::SourceSpan;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Project,
    Component,
    Box,
    Text,
    Clip,
    Audio,
    Overlay,
    Transition,
    Effect,
    At,
    For,
    Ease,
    Spring,
    Animate,

    // Identifiers & Literals
    Ident(String),
    StringLit(String),
    Number(f64),
    HexColor(String),

    // Units
    Seconds(f64),
    Milliseconds(f64),
    Pixels(f32),
    Percentage(f32),
    Fps(f64),
    Resolution(u32, u32),

    // Delimiters
    OpenBrace,
    CloseBrace,
    OpenParen,
    CloseParen,
    Colon,
    Comma,
    Plus,
    Minus,
    Arrow,
    DotDot,
    
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: SourceSpan,
}

impl Token {
    pub fn new(kind: TokenKind, span: SourceSpan) -> Self {
        Self { kind, span }
    }
}
