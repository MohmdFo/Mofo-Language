use std::collections::HashMap;

use crate::runtime::domain::entities::variable::VariableRecord;
use crate::runtime::ports::symbol_repository::SymbolRepository;

/// In-memory HashMap-backed `SymbolRepository` adapter.
#[derive(Debug, Default)]
pub struct InMemorySymbolRepository {
    records: HashMap<String, VariableRecord>,
}

impl InMemorySymbolRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SymbolRepository for InMemorySymbolRepository {
    fn get(&self, name: &str) -> Option<&VariableRecord> {
        self.records.get(name)
    }

    fn save(&mut self, record: VariableRecord) {
        self.records.insert(record.name.clone(), record);
    }
}
