use std::fmt;
use std::str::FromStr;

/// Cross-cutting static type identifiers supported by Mofo Language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Str,
    Int,
    Type,
}

impl DataType {
    /// Returns the canonical source-code label for this type.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Str => "str",
            Self::Int => "int",
            Self::Type => "type",
        }
    }
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DataType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "str" => Ok(Self::Str),
            "int" => Ok(Self::Int),
            "type" => Ok(Self::Type),
            other => Err(format!("Unsupported type '{}'.", other)),
        }
    }
}
