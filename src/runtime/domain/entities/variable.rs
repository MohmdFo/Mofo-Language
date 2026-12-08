use crate::shared::enums::DataType;

/// Stored variable binding inside the runtime symbol table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableRecord {
    pub name: String,
    pub data_type: DataType,
    pub value: String,
}
