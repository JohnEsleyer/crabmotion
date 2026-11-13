pub mod ast;
pub mod diagnostics;
pub mod lexer;
pub mod parser;

pub use ast::*;
pub use diagnostics::{Diagnostic, DiagnosticSeverity, SourceSpan};
pub use parser::Parser;

pub fn parse_source(source: &str) -> Result<ast::ProjectFile, diagnostics::Diagnostic> {
    let mut parser = Parser::new(source);
    parser.parse_project_file()
}
