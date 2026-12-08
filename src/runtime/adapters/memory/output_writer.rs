use std::sync::{Arc, Mutex};

use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::ports::output_writer::OutputWriter;

#[derive(Debug, Default)]
struct BufferState {
    lines: Vec<String>,
    raw: String,
}

/// Shared handle to inspect output written to `BufferOutputWriter`.
#[derive(Debug, Clone, Default)]
pub struct OutputBuffer {
    state: Arc<Mutex<BufferState>>,
}

impl OutputBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a snapshot of lines emitted via `write_line`.
    pub fn lines(&self) -> Vec<String> {
        self.state
            .lock()
            .expect("output buffer lock poisoned")
            .lines
            .clone()
    }

    /// Returns the exact raw output emitted via both `write` (prompts) and `write_line`.
    pub fn raw(&self) -> String {
        self.state
            .lock()
            .expect("output buffer lock poisoned")
            .raw
            .clone()
    }
}

/// In-memory `OutputWriter` adapter capturing printed text for tests and embedding.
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
    fn write(&mut self, text: &str) -> Result<(), RuntimeError> {
        let mut guard = self
            .buffer
            .state
            .lock()
            .map_err(|err| RuntimeError::OutputFailure(err.to_string()))?;
        guard.raw.push_str(text);
        Ok(())
    }

    fn write_line(&mut self, line: &str) -> Result<(), RuntimeError> {
        let mut guard = self
            .buffer
            .state
            .lock()
            .map_err(|err| RuntimeError::OutputFailure(err.to_string()))?;
        guard.lines.push(line.to_string());
        guard.raw.push_str(line);
        guard.raw.push('\n');
        Ok(())
    }
}
