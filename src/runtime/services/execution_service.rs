use std::str::FromStr;

use crate::runtime::domain::entities::instruction::{EvalExpr, Instruction};
use crate::runtime::domain::entities::variable::VariableRecord;
use crate::runtime::domain::enums::ExecutionStatus;
use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::helpers::dtos::{ExecuteProgramRequest, ExecutionReport};
use crate::runtime::ports::output_writer::OutputWriter;
use crate::runtime::ports::symbol_repository::SymbolRepository;
use crate::shared::enums::DataType;

/// Application service executing runtime instructions against injected ports.
pub struct ExecutionService {
    symbols: Box<dyn SymbolRepository>,
    output: Box<dyn OutputWriter>,
}

impl ExecutionService {
    pub fn new(symbols: Box<dyn SymbolRepository>, output: Box<dyn OutputWriter>) -> Self {
        Self { symbols, output }
    }

    /// Executes all instructions sequentially, stopping on the first runtime error.
    pub fn execute_program(
        &mut self,
        request: ExecuteProgramRequest,
    ) -> Result<ExecutionReport, RuntimeError> {
        let mut executed = 0;

        for instruction in request.instructions {
            self.execute_instruction(instruction)?;
            executed += 1;
        }

        Ok(ExecutionReport {
            status: ExecutionStatus::Completed,
            executed_instructions: executed,
        })
    }

    /// Executes a single instruction.
    pub fn execute_instruction(&mut self, instruction: Instruction) -> Result<(), RuntimeError> {
        match instruction {
            Instruction::Print(expr) => {
                let value = self.evaluate(&expr)?;
                self.output.write_line(&value)
            }
            Instruction::Assign {
                name,
                var_type,
                value,
            } => {
                let data_type = DataType::from_str(&var_type).map_err(|_| {
                    RuntimeError::UnsupportedType {
                        name: name.clone(),
                        var_type,
                    }
                })?;

                self.symbols.save(VariableRecord {
                    name,
                    data_type,
                    value,
                });
                Ok(())
            }
        }
    }

    fn evaluate(&self, expr: &EvalExpr) -> Result<String, RuntimeError> {
        match expr {
            EvalExpr::Variable(name) => self
                .symbols
                .get(name)
                .map(|record| record.value.clone())
                .ok_or_else(|| RuntimeError::UndefinedVariable(name.clone())),
            EvalExpr::StringLiteral(value) => Ok(value.clone()),
        }
    }
}
