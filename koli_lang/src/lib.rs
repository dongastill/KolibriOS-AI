//! Koli Lang - Custom Programming Language for KolibriOS AI
//!
//! A systems programming language designed for cell-based concurrency,
//! memory safety, and low-level hardware access.

/// Token types for the Koli Lang lexer.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    Integer(i64),
    Float(f64),
    StringLiteral(String),
    Identifier(String),

    // Keywords
    Cell,
    Fn,
    Let,
    Mut,
    If,
    Else,
    Loop,
    Return,
    Spawn,
    Send,
    Receive,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Equals,
    Arrow,

    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Semicolon,
    Comma,

    // Special
    Eof,
}

/// A token produced by the lexer.
#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(kind: TokenKind, line: usize, column: usize) -> Self {
        Token { kind, line, column }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = Token::new(TokenKind::Cell, 1, 0);
        assert_eq!(token.kind, TokenKind::Cell);
        assert_eq!(token.line, 1);
        assert_eq!(token.column, 0);
    }
}
