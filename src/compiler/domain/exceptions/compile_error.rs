use std::fmt;

/// Domain errors raised during source loading, lexing, or parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    SourceRead(String),
    UnexpectedCharacter { ch: char, byte_offset: usize },
    UnterminatedString { start_offset: usize },
    ParseError(String),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SourceRead(msg) => write!(f, "Error reading file: {}", msg),
            Self::UnexpectedCharacter { ch, byte_offset } => {
                write!(f, "Lexing Error: Unexpected character '{}' at byte {}.", ch, byte_offset)
            }
            Self::UnterminatedString { start_offset } => {
                write!(f, "Lexing Error: Unterminated string literal starting at byte {}.", start_offset)
            }
            Self::ParseError(msg) => write!(f, "Parsing Error: {}", msg),
        }
    }
}

impl std::error::Error for CompileError {}
