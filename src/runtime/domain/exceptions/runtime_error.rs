use std::fmt;

use crate::shared::enums::DataType;

/// Domain errors raised while executing a Mofo program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    UndefinedVariable(String),
    UnsupportedType {
        name: String,
        var_type: String,
    },
    TypeMismatch {
        name: String,
        expected: DataType,
        actual: DataType,
    },
    InvalidOperatorTypes {
        op: &'static str,
        left: DataType,
        right: DataType,
    },
    InvalidUnaryOperatorType {
        op: &'static str,
        actual: DataType,
    },
    InvalidArgumentType {
        func: &'static str,
        expected: &'static str,
        actual: DataType,
    },
    ValueError(String),
    DivisionByZero,
    ArithmeticOverflow(String),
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
            Self::TypeMismatch {
                name,
                expected,
                actual,
            } => write!(
                f,
                "Type mismatch for variable '{}': expected '{}', got '{}'.",
                name, expected, actual
            ),
            Self::InvalidOperatorTypes { op, left, right } => write!(
                f,
                "Unsupported operand type(s) for '{}': '{}' and '{}'.",
                op, left, right
            ),
            Self::InvalidUnaryOperatorType { op, actual } => {
                write!(f, "Bad operand type for unary '{}': '{}'.", op, actual)
            }
            Self::InvalidArgumentType {
                func,
                expected,
                actual,
            } => write!(
                f,
                "Invalid argument type for {}(): expected '{}', got '{}'.",
                func, expected, actual
            ),
            Self::ValueError(msg) => write!(f, "ValueError: {}", msg),
            Self::DivisionByZero => write!(f, "ZeroDivisionError: integer division or modulo by zero"),
            Self::ArithmeticOverflow(msg) => write!(f, "OverflowError: {}", msg),
            Self::OutputFailure(msg) => write!(f, "Output error: {}", msg),
            Self::InputFailure(msg) => write!(f, "Input error: {}", msg),
        }
    }
}

impl std::error::Error for RuntimeError {}
