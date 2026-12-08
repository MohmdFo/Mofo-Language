use std::fmt;

/// Cross-cutting application error categories across bounded contexts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MofoError {
    Io(String),
    Compile(String),
    Runtime(String),
    CliUsage(String),
}

impl MofoError {
    /// Returns the CLI exit code associated with this error.
    pub fn exit_code(&self) -> i32 {
        1
    }
}

impl fmt::Display for MofoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "Error reading file: {}", msg),
            Self::Compile(msg) => write!(f, "{}", msg),
            Self::Runtime(msg) => write!(f, "Execution Error: {}", msg),
            Self::CliUsage(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for MofoError {}
