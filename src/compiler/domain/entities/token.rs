/// Lexical tokens emitted by the Mofo lexer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    KeywordPrintf,
    Identifier(String),
    StringLiteral(String),
    IntLiteral(String),
    Type(String),
    Colon,
    Comma,
    ParenOpen,
    ParenClose,
    Assign,
    Plus,
    Minus,
    Star,
    DoubleStar,
    Slash,
    DoubleSlash,
    Percent,
    Eof,
}
