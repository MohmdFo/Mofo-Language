/// Executable runtime instructions decoupled from compiler AST types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Print(EvalExpr),
    Evaluate(EvalExpr),
    Assign {
        name: String,
        var_type: String,
        value: EvalExpr,
    },
}

/// Expressions evaluated at runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalExpr {
    Variable(String),
    StringLiteral(String),
    IntLiteral(i64),
    InputCall(Option<Box<EvalExpr>>),
    TypeCall(Box<EvalExpr>),
}
