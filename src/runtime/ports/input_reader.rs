use crate::runtime::domain::exceptions::runtime_error::RuntimeError;

/// Port for reading a single line of user input (trailing newline stripped).
pub trait InputReader {
    fn read_line(&mut self) -> Result<String, RuntimeError>;
}
