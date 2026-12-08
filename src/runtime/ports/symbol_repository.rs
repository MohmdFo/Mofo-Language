use crate::runtime::domain::entities::variable::VariableRecord;

/// Port for storing and resolving runtime variables.
pub trait SymbolRepository {
    fn get(&self, name: &str) -> Option<&VariableRecord>;
    fn save(&mut self, record: VariableRecord);
}
