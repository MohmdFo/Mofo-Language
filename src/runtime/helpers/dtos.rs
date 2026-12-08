use crate::runtime::domain::entities::instruction::Instruction;
use crate::runtime::domain::enums::ExecutionStatus;

/// Boundary input passed to `ExecutionService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecuteProgramRequest {
    pub instructions: Vec<Instruction>,
}

/// Boundary summary returned by `ExecutionService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionReport {
    pub status: ExecutionStatus,
    pub executed_instructions: usize,
}
