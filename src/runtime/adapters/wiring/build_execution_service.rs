use crate::runtime::adapters::memory::input_reader::InMemoryInputReader;
use crate::runtime::adapters::memory::output_writer::{BufferOutputWriter, OutputBuffer};
use crate::runtime::adapters::memory::symbol_repository::InMemorySymbolRepository;
use crate::runtime::adapters::stdio::input_reader::StdinInputReader;
use crate::runtime::adapters::stdio::output_writer::StdoutOutputWriter;
use crate::runtime::services::execution_service::ExecutionService;

/// Builds an `ExecutionService` wired to an in-memory symbol table, stdout, and stdin.
pub fn build_execution_service() -> ExecutionService {
    ExecutionService::new(
        Box::new(InMemorySymbolRepository::new()),
        Box::new(StdoutOutputWriter::new()),
        Box::new(StdinInputReader::new()),
    )
}

/// Builds an `ExecutionService` wired to an in-memory symbol table and captured output buffer.
pub fn build_buffered_execution_service() -> (ExecutionService, OutputBuffer) {
    build_buffered_execution_service_with_input(Vec::new())
}

/// Builds an `ExecutionService` with captured output and pre-seeded input lines (for tests).
pub fn build_buffered_execution_service_with_input(
    inputs: Vec<String>,
) -> (ExecutionService, OutputBuffer) {
    let buffer = OutputBuffer::new();
    let service = ExecutionService::new(
        Box::new(InMemorySymbolRepository::new()),
        Box::new(BufferOutputWriter::new(buffer.clone())),
        Box::new(InMemoryInputReader::new(inputs)),
    );
    (service, buffer)
}
