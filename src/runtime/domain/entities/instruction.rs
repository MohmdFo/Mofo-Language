/// Unary operators evaluated at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeUnaryOp {
    Plus,
    Minus,
}

/// Binary operators evaluated at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeBinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

/// Built-in value-returning functions evaluated at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeBuiltin {
    Inputf,
    Typef,
    Intf,
    Strf,
    Absf,
    Powf,
    Minf,
    Maxf,
}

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
    Unary {
        op: RuntimeUnaryOp,
        operand: Box<EvalExpr>,
    },
    Binary {
        op: RuntimeBinaryOp,
        left: Box<EvalExpr>,
        right: Box<EvalExpr>,
    },
    BuiltinCall {
        func: RuntimeBuiltin,
        args: Vec<EvalExpr>,
    },
}
