/// Lexical tokens emitted by the Mofo lexer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    KeywordPrintf,
    KeywordInputf,
    KeywordTypef,
    Identifier(String),
    StringLiteral(String),
    IntLiteral(String),
    Type(String),
    Colon,
    ParenOpen,
    ParenClose,
    Assign,
    Minus,
    Eof,
}
