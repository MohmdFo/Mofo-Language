use std::io::{self, Write};

use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::ports::output_writer::OutputWriter;

/// Standard output adapter implementing `OutputWriter`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdoutOutputWriter;

impl StdoutOutputWriter {
    pub fn new() -> Self {
        Self
    }
}

impl OutputWriter for StdoutOutputWriter {
    fn write(&mut self, text: &str) -> Result<(), RuntimeError> {
        let mut stdout = io::stdout().lock();
        write!(stdout, "{}", text).map_err(|err| RuntimeError::OutputFailure(err.to_string()))?;
        stdout
            .flush()
            .map_err(|err| RuntimeError::OutputFailure(err.to_string()))
    }

    fn write_line(&mut self, line: &str) -> Result<(), RuntimeError> {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{}", line).map_err(|err| RuntimeError::OutputFailure(err.to_string()))
    }
}
