use std::collections::HashMap;

use crate::compiler::domain::exceptions::compile_error::CompileError;
use crate::compiler::ports::source_reader::SourceReader;

/// In-memory `SourceReader` adapter for tests and embedded execution.
#[derive(Debug, Default, Clone)]
pub struct InMemorySourceReader {
    files: HashMap<String, String>,
}

impl InMemorySourceReader {
    pub fn new(files: HashMap<String, String>) -> Self {
        Self { files }
    }
}

impl SourceReader for InMemorySourceReader {
    fn read_source(&self, location: &str) -> Result<String, CompileError> {
        self.files
            .get(location)
            .cloned()
            .ok_or_else(|| CompileError::SourceRead(format!("Source '{}' not found.", location)))
    }
}
