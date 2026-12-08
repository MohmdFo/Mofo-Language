use crate::runtime::adapters::memory::output_writer::{BufferOutputWriter, OutputBuffer};
use crate::runtime::adapters::memory::symbol_repository::InMemorySymbolRepository;
use crate::runtime::adapters::stdio::output_writer::StdoutOutputWriter;
use crate::runtime::services::execution_service::ExecutionService;

/// Builds an `ExecutionService` wired to an in-memory symbol table and stdout.
pub fn build_execution_service() -> ExecutionService {
    ExecutionService::new(
        Box::new(InMemorySymbolRepository::new()),
        Box::new(StdoutOutputWriter::new()),
    )
}

/// Builds an `ExecutionService` wired to an in-memory symbol table and captured buffer.
pub fn build_buffered_execution_service() -> (ExecutionService, OutputBuffer) {
    let buffer = OutputBuffer::new();
    let service = ExecutionService::new(
        Box::new(InMemorySymbolRepository::new()),
        Box::new(BufferOutputWriter::new(buffer.clone())),
    );
    (service, buffer)
}
