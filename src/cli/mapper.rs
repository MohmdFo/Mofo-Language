use crate::compiler::domain::entities::ast::{
    ASTNode, BinaryOp, BuiltinFn, Expression, Program, UnaryOp,
};
use crate::runtime::domain::entities::instruction::{
    EvalExpr, Instruction, RuntimeBinaryOp, RuntimeBuiltin, RuntimeUnaryOp,
};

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
        ASTNode::ExpressionStatement(expr) => Instruction::Evaluate(map_expression(*expr)),
        ASTNode::Assignment {
            name,
            var_type,
            value,
        } => Instruction::Assign {
            name,
            var_type,
            value: map_expression(value),
        },
    }
}

fn map_expression(expr: Expression) -> EvalExpr {
    match expr {
        Expression::Variable(name) => EvalExpr::Variable(name),
        Expression::StringLiteral(value) => EvalExpr::StringLiteral(value),
        Expression::IntLiteral(value) => EvalExpr::IntLiteral(value),
        Expression::Unary { op, operand } => EvalExpr::Unary {
            op: map_unary_op(op),
            operand: Box::new(map_expression(*operand)),
        },
        Expression::Binary { op, left, right } => EvalExpr::Binary {
            op: map_binary_op(op),
            left: Box::new(map_expression(*left)),
            right: Box::new(map_expression(*right)),
        },
        Expression::BuiltinCall { func, args } => EvalExpr::BuiltinCall {
            func: map_builtin(func),
            args: args.into_iter().map(map_expression).collect(),
        },
    }
}

fn map_unary_op(op: UnaryOp) -> RuntimeUnaryOp {
    match op {
        UnaryOp::Plus => RuntimeUnaryOp::Plus,
        UnaryOp::Minus => RuntimeUnaryOp::Minus,
    }
}

fn map_binary_op(op: BinaryOp) -> RuntimeBinaryOp {
    match op {
        BinaryOp::Add => RuntimeBinaryOp::Add,
        BinaryOp::Sub => RuntimeBinaryOp::Sub,
        BinaryOp::Mul => RuntimeBinaryOp::Mul,
        BinaryOp::Div => RuntimeBinaryOp::Div,
        BinaryOp::FloorDiv => RuntimeBinaryOp::FloorDiv,
        BinaryOp::Mod => RuntimeBinaryOp::Mod,
        BinaryOp::Pow => RuntimeBinaryOp::Pow,
    }
}

fn map_builtin(func: BuiltinFn) -> RuntimeBuiltin {
    match func {
        BuiltinFn::Inputf => RuntimeBuiltin::Inputf,
        BuiltinFn::Typef => RuntimeBuiltin::Typef,
        BuiltinFn::Intf => RuntimeBuiltin::Intf,
        BuiltinFn::Strf => RuntimeBuiltin::Strf,
        BuiltinFn::Absf => RuntimeBuiltin::Absf,
        BuiltinFn::Powf => RuntimeBuiltin::Powf,
        BuiltinFn::Minf => RuntimeBuiltin::Minf,
        BuiltinFn::Maxf => RuntimeBuiltin::Maxf,
    }
}
