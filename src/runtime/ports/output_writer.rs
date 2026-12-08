use crate::runtime::domain::exceptions::runtime_error::RuntimeError;

/// Port for emitting program output (stdout, in-memory buffer, etc.).
pub trait OutputWriter {
    /// Writes text without a trailing newline and flushes immediately (used for prompts).
    fn write(&mut self, text: &str) -> Result<(), RuntimeError>;

    /// Writes text followed by a newline.
    fn write_line(&mut self, line: &str) -> Result<(), RuntimeError>;
}
