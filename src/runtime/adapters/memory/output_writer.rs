use std::sync::{Arc, Mutex};

use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::ports::output_writer::OutputWriter;

/// Shared handle to inspect lines written to `BufferOutputWriter`.
#[derive(Debug, Clone, Default)]
pub struct OutputBuffer {
    lines: Arc<Mutex<Vec<String>>>,
}

impl OutputBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a snapshot of all emitted lines.
    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().expect("output buffer lock poisoned").clone()
    }
}

/// In-memory `OutputWriter` adapter capturing printed lines for tests and embedding.
#[derive(Debug, Clone, Default)]
pub struct BufferOutputWriter {
    buffer: OutputBuffer,
}

impl BufferOutputWriter {
    pub fn new(buffer: OutputBuffer) -> Self {
        Self { buffer }
    }
}

impl OutputWriter for BufferOutputWriter {
    fn write_line(&mut self, line: &str) -> Result<(), RuntimeError> {
        let mut guard = self
            .buffer
            .lines
            .lock()
            .map_err(|err| RuntimeError::OutputFailure(err.to_string()))?;
        guard.push(line.to_string());
        Ok(())
    }
}
