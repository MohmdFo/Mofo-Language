use std::collections::HashMap;

use crate::compiler::adapters::fs::source_reader::FsSourceReader;
use crate::compiler::adapters::memory::source_reader::InMemorySourceReader;
use crate::compiler::services::compile_service::CompileService;

/// Builds a `CompileService` wired to the filesystem source reader.
pub fn build_compile_service() -> CompileService {
    CompileService::new(Box::new(FsSourceReader::new()))
}

/// Builds a `CompileService` wired to an in-memory source map (for tests).
pub fn build_in_memory_compile_service(files: HashMap<String, String>) -> CompileService {
    CompileService::new(Box::new(InMemorySourceReader::new(files)))
}
