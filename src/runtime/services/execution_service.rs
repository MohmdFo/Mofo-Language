use std::str::FromStr;

use crate::runtime::domain::entities::instruction::{EvalExpr, Instruction};
use crate::runtime::domain::entities::variable::{Value, VariableRecord};
use crate::runtime::domain::enums::ExecutionStatus;
use crate::runtime::domain::exceptions::runtime_error::RuntimeError;
use crate::runtime::helpers::dtos::{ExecuteProgramRequest, ExecutionReport};
use crate::runtime::ports::input_reader::InputReader;
use crate::runtime::ports::output_writer::OutputWriter;
use crate::runtime::ports::symbol_repository::SymbolRepository;
use crate::shared::enums::DataType;

/// Application service executing runtime instructions against injected ports.
pub struct ExecutionService {
    symbols: Box<dyn SymbolRepository>,
    output: Box<dyn OutputWriter>,
    input: Box<dyn InputReader>,
}

impl ExecutionService {
    pub fn new(
        symbols: Box<dyn SymbolRepository>,
        output: Box<dyn OutputWriter>,
        input: Box<dyn InputReader>,
    ) -> Self {
        Self {
            symbols,
            output,
            input,
        }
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
                self.output.write_line(&value.to_string())
            }
            Instruction::Evaluate(expr) => {
                self.evaluate(&expr)?;
                Ok(())
            }
            Instruction::Assign {
                name,
                var_type,
                value,
            } => {
                let expected_type = DataType::from_str(&var_type).map_err(|_| {
                    RuntimeError::UnsupportedType {
                        name: name.clone(),
                        var_type,
                    }
                })?;
                let resolved_value = self.evaluate(&value)?;
                let actual_type = resolved_value.data_type();

                if actual_type != expected_type {
                    return Err(RuntimeError::TypeMismatch {
                        name,
                        expected: expected_type,
                        actual: actual_type,
                    });
                }

                self.symbols.save(VariableRecord {
                    name,
                    data_type: expected_type,
                    value: resolved_value,
                });
                Ok(())
            }
        }
    }

    fn evaluate(&mut self, expr: &EvalExpr) -> Result<Value, RuntimeError> {
        match expr {
            EvalExpr::Variable(name) => self
                .symbols
                .get(name)
                .map(|record| record.value.clone())
                .ok_or_else(|| RuntimeError::UndefinedVariable(name.clone())),
            EvalExpr::StringLiteral(value) => Ok(Value::Str(value.clone())),
            EvalExpr::IntLiteral(value) => Ok(Value::Int(*value)),
            EvalExpr::InputCall(maybe_prompt) => {
                if let Some(prompt_expr) = maybe_prompt {
                    let prompt = self.evaluate(prompt_expr)?;
                    self.output.write(&prompt.to_string())?;
                }
                Ok(Value::Str(self.input.read_line()?))
            }
            EvalExpr::TypeCall(inner) => {
                let value = self.evaluate(inner)?;
                Ok(Value::Type(value.data_type()))
            }
        }
    }
}
