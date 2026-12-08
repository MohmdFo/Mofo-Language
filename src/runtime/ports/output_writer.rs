use crate::runtime::domain::exceptions::runtime_error::RuntimeError;

/// Port for emitting program output lines (stdout, in-memory buffer, etc.).
pub trait OutputWriter {
    fn write_line(&mut self, line: &str) -> Result<(), RuntimeError>;
}
