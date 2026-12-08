use std::fs;

use crate::compiler::domain::exceptions::compile_error::CompileError;
use crate::compiler::ports::source_reader::SourceReader;

/// Filesystem adapter implementing `SourceReader`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsSourceReader;

impl FsSourceReader {
    pub fn new() -> Self {
        Self
    }
}

impl SourceReader for FsSourceReader {
    fn read_source(&self, location: &str) -> Result<String, CompileError> {
        fs::read_to_string(location).map_err(|err| CompileError::SourceRead(err.to_string()))
    }
}
