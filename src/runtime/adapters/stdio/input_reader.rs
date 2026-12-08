use std::io::{self, BufRead};

use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::ports::input_reader::InputReader;

/// Standard input adapter implementing `InputReader` with Python-like `input()` semantics.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdinInputReader;

impl StdinInputReader {
    pub fn new() -> Self {
        Self
    }
}

impl InputReader for StdinInputReader {
    fn read_line(&mut self) -> Result<String, RuntimeError> {
        let mut line = String::new();
        let bytes_read = io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|err| RuntimeError::InputFailure(err.to_string()))?;

        if bytes_read == 0 {
            return Err(RuntimeError::InputFailure(
                "EOF when reading a line".to_string(),
            ));
        }

        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }

        Ok(line)
    }
}
