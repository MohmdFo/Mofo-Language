use crate::compiler::domain::entities::ast::{ASTNode, Expression, Program};
use crate::runtime::domain::entities::instruction::{EvalExpr, Instruction};

/// Maps compiled AST statements into runtime instructions across context boundaries.
pub fn program_to_instructions(program: Program) -> Vec<Instruction> {
    program
        .statements
        .into_iter()
        .map(map_statement)
        .collect()
}

fn map_statement(node: ASTNode) -> Instruction {
    match node {
        ASTNode::PrintStatement(expr) => Instruction::Print(map_expression(*expr)),
        ASTNode::Assignment {
            name,
            var_type,
            value,
        } => Instruction::Assign {
            name,
            var_type,
            value,
        },
    }
}

fn map_expression(expr: Expression) -> EvalExpr {
    match expr {
        Expression::Variable(name) => EvalExpr::Variable(name),
        Expression::StringLiteral(value) => EvalExpr::StringLiteral(value),
    }
}
