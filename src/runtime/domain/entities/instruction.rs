/// Executable runtime instructions decoupled from compiler AST types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Print(EvalExpr),
    Assign {
        name: String,
        var_type: String,
        value: String,
    },
}

/// Expressions evaluated at runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalExpr {
    Variable(String),
    StringLiteral(String),
}
