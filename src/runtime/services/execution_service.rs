use std::str::FromStr;

use crate::runtime::domain::entities::instruction::{
    EvalExpr, Instruction, RuntimeBinaryOp, RuntimeBuiltin, RuntimeUnaryOp,
};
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
            EvalExpr::Unary { op, operand } => {
                let val = self.evaluate(operand)?;
                evaluate_unary(*op, val)
            }
            EvalExpr::Binary { op, left, right } => {
                let lhs = self.evaluate(left)?;
                let rhs = self.evaluate(right)?;
                evaluate_binary(*op, lhs, rhs)
            }
            EvalExpr::BuiltinCall { func, args } => self.evaluate_builtin(*func, args),
        }
    }

    fn evaluate_builtin(
        &mut self,
        func: RuntimeBuiltin,
        arg_exprs: &[EvalExpr],
    ) -> Result<Value, RuntimeError> {
        let mut args = Vec::with_capacity(arg_exprs.len());
        for expr in arg_exprs {
            args.push(self.evaluate(expr)?);
        }

        match func {
            RuntimeBuiltin::Inputf => {
                if let Some(prompt) = args.first() {
                    self.output.write(&prompt.to_string())?;
                }
                Ok(Value::Str(self.input.read_line()?))
            }
            RuntimeBuiltin::Typef => Ok(Value::Type(args[0].data_type())),
            RuntimeBuiltin::Intf => match args.first() {
                None => Ok(Value::Int(0)),
                Some(Value::Int(n)) => Ok(Value::Int(*n)),
                Some(Value::Str(s)) => s.trim().parse::<i64>().map(Value::Int).map_err(|_| {
                    RuntimeError::ValueError(format!("invalid literal for intf(): '{}'", s))
                }),
                Some(other) => Err(RuntimeError::InvalidArgumentType {
                    func: "intf",
                    expected: "str or int",
                    actual: other.data_type(),
                }),
            },
            RuntimeBuiltin::Strf => Ok(Value::Str(
                args.first().map(ToString::to_string).unwrap_or_default(),
            )),
            RuntimeBuiltin::Absf => {
                let n = expect_int("absf", &args[0])?;
                n.checked_abs()
                    .map(Value::Int)
                    .ok_or_else(|| RuntimeError::ArithmeticOverflow("absf() overflow".to_string()))
            }
            RuntimeBuiltin::Powf => {
                let base = expect_int("powf", &args[0])?;
                let exp = expect_int("powf", &args[1])?;
                if let Some(mod_val) = args.get(2) {
                    let modulus = expect_int("powf", mod_val)?;
                    mod_pow(base, exp, modulus).map(Value::Int)
                } else {
                    int_pow(base, exp).map(Value::Int)
                }
            }
            RuntimeBuiltin::Minf => select_extremum("minf", &args, i64::min),
            RuntimeBuiltin::Maxf => select_extremum("maxf", &args, i64::max),
        }
    }
}

fn evaluate_unary(op: RuntimeUnaryOp, value: Value) -> Result<Value, RuntimeError> {
    let op_symbol = match op {
        RuntimeUnaryOp::Plus => "+",
        RuntimeUnaryOp::Minus => "-",
    };

    let Value::Int(n) = value else {
        return Err(RuntimeError::InvalidUnaryOperatorType {
            op: op_symbol,
            actual: value.data_type(),
        });
    };

    match op {
        RuntimeUnaryOp::Plus => Ok(Value::Int(n)),
        RuntimeUnaryOp::Minus => n
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| RuntimeError::ArithmeticOverflow("integer negation overflow".to_string())),
    }
}

fn evaluate_binary(op: RuntimeBinaryOp, lhs: Value, rhs: Value) -> Result<Value, RuntimeError> {
    match (op, lhs, rhs) {
        (RuntimeBinaryOp::Add, Value::Str(a), Value::Str(b)) => {
            Ok(Value::Str(format!("{}{}", a, b)))
        }
        (op, Value::Int(a), Value::Int(b)) => match op {
            RuntimeBinaryOp::Add => a
                .checked_add(b)
                .map(Value::Int)
                .ok_or_else(|| RuntimeError::ArithmeticOverflow("integer addition overflow".to_string())),
            RuntimeBinaryOp::Sub => a
                .checked_sub(b)
                .map(Value::Int)
                .ok_or_else(|| RuntimeError::ArithmeticOverflow("integer subtraction overflow".to_string())),
            RuntimeBinaryOp::Mul => a
                .checked_mul(b)
                .map(Value::Int)
                .ok_or_else(|| RuntimeError::ArithmeticOverflow("integer multiplication overflow".to_string())),
            RuntimeBinaryOp::Div | RuntimeBinaryOp::FloorDiv => floor_div(a, b).map(Value::Int),
            RuntimeBinaryOp::Mod => floor_mod(a, b).map(Value::Int),
            RuntimeBinaryOp::Pow => int_pow(a, b).map(Value::Int),
        },
        (op, l, r) => Err(RuntimeError::InvalidOperatorTypes {
            op: binary_op_symbol(op),
            left: l.data_type(),
            right: r.data_type(),
        }),
    }
}

fn binary_op_symbol(op: RuntimeBinaryOp) -> &'static str {
    match op {
        RuntimeBinaryOp::Add => "+",
        RuntimeBinaryOp::Sub => "-",
        RuntimeBinaryOp::Mul => "*",
        RuntimeBinaryOp::Div => "/",
        RuntimeBinaryOp::FloorDiv => "//",
        RuntimeBinaryOp::Mod => "%",
        RuntimeBinaryOp::Pow => "**",
    }
}

fn expect_int(func: &'static str, value: &Value) -> Result<i64, RuntimeError> {
    match value {
        Value::Int(n) => Ok(*n),
        other => Err(RuntimeError::InvalidArgumentType {
            func,
            expected: "int",
            actual: other.data_type(),
        }),
    }
}

fn select_extremum(
    func: &'static str,
    args: &[Value],
    choose: fn(i64, i64) -> i64,
) -> Result<Value, RuntimeError> {
    let mut best = expect_int(func, &args[0])?;
    for arg in &args[1..] {
        best = choose(best, expect_int(func, arg)?);
    }
    Ok(Value::Int(best))
}

fn floor_div(a: i64, b: i64) -> Result<i64, RuntimeError> {
    if b == 0 {
        return Err(RuntimeError::DivisionByZero);
    }
    if a == i64::MIN && b == -1 {
        return Err(RuntimeError::ArithmeticOverflow(
            "integer division overflow".to_string(),
        ));
    }
    let q = a / b;
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        Ok(q - 1)
    } else {
        Ok(q)
    }
}

fn floor_mod(a: i64, b: i64) -> Result<i64, RuntimeError> {
    if b == 0 {
        return Err(RuntimeError::DivisionByZero);
    }
    if a == i64::MIN && b == -1 {
        return Ok(0);
    }
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        Ok(r + b)
    } else {
        Ok(r)
    }
}

fn floor_mod_i128(a: i128, b: i128) -> i128 {
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        r + b
    } else {
        r
    }
}

fn int_pow(base: i64, exp: i64) -> Result<i64, RuntimeError> {
    if exp < 0 {
        return match base {
            0 => Err(RuntimeError::DivisionByZero),
            1 => Ok(1),
            -1 => Ok(if exp % 2 == 0 { 1 } else { -1 }),
            _ => Err(RuntimeError::ValueError(
                "negative exponent is not supported for integer power".to_string(),
            )),
        };
    }

    if exp == 0 || base == 1 {
        return Ok(1);
    }
    if base == 0 {
        return Ok(0);
    }
    if base == -1 {
        return Ok(if exp % 2 == 0 { 1 } else { -1 });
    }

    let exp_u32 = u32::try_from(exp)
        .map_err(|_| RuntimeError::ArithmeticOverflow("integer power overflow".to_string()))?;

    base.checked_pow(exp_u32)
        .ok_or_else(|| RuntimeError::ArithmeticOverflow("integer power overflow".to_string()))
}

fn mod_pow(base: i64, exp: i64, modulus: i64) -> Result<i64, RuntimeError> {
    if modulus == 0 {
        return Err(RuntimeError::ValueError(
            "powf() 3rd argument cannot be 0".to_string(),
        ));
    }
    if exp < 0 {
        return Err(RuntimeError::ValueError(
            "negative exponent with modulus is not supported in powf()".to_string(),
        ));
    }

    let m = i128::from(modulus);
    let mut result = floor_mod_i128(1, m);
    let mut b = floor_mod_i128(i128::from(base), m);
    let mut e = exp as u64;

    while e > 0 {
        if e & 1 == 1 {
            result = floor_mod_i128(result * b, m);
        }
        e >>= 1;
        if e > 0 {
            b = floor_mod_i128(b * b, m);
        }
    }

    Ok(result as i64)
}
