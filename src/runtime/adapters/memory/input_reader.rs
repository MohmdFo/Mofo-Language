use std::collections::VecDeque;

use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::ports::input_reader::InputReader;

/// In-memory `InputReader` adapter returning queued input lines for tests.
#[derive(Debug, Default, Clone)]
pub struct InMemoryInputReader {
    lines: VecDeque<String>,
}

impl InMemoryInputReader {
    pub fn new(lines: Vec<String>) -> Self {
        Self {
            lines: VecDeque::from(lines),
        }
    }
}

impl InputReader for InMemoryInputReader {
    fn read_line(&mut self) -> Result<String, RuntimeError> {
        let mut line = self
            .lines
            .pop_front()
            .ok_or_else(|| RuntimeError::InputFailure("EOF when reading a line".to_string()))?;

        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }

        Ok(line)
    }
}
