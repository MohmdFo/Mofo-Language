use std::fmt;

/// Domain errors raised while executing a Mofo program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    UndefinedVariable(String),
    UnsupportedType { name: String, var_type: String },
    OutputFailure(String),
    InputFailure(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndefinedVariable(name) => write!(f, "Undefined variable: {}", name),
            Self::UnsupportedType { name, var_type } => {
                write!(f, "Unsupported type '{}' for variable '{}'.", var_type, name)
            }
            Self::OutputFailure(msg) => write!(f, "Output error: {}", msg),
            Self::InputFailure(msg) => write!(f, "Input error: {}", msg),
        }
    }
}

impl std::error::Error for RuntimeError {}
