use std::fmt;

use crate::shared::enums::DataType;

/// Runtime value stored in variables and produced by expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Int(i64),
    Type(DataType),
}

impl Value {
    /// Returns the static `DataType` corresponding to this value.
    pub fn data_type(&self) -> DataType {
        match self {
            Self::Str(_) => DataType::Str,
            Self::Int(_) => DataType::Int,
            Self::Type(_) => DataType::Type,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Str(s) => f.write_str(s),
            Self::Int(n) => write!(f, "{}", n),
            Self::Type(dt) => write!(f, "<class '{}'>", dt),
        }
    }
}

/// Stored variable binding inside the runtime symbol table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableRecord {
    pub name: String,
    pub data_type: DataType,
    pub value: Value,
}
