use crate::compiler::domain::exceptions::compile_error::CompileError;

/// Port for reading `.mofo` source code from a location (filesystem, memory, etc.).
pub trait SourceReader {
    fn read_source(&self, location: &str) -> Result<String, CompileError>;
}
