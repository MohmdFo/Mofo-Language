/// Unary operators supported in expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Minus,
}

/// Binary operators supported in expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

/// Built-in value-returning functions in Mofo Language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinFn {
    Inputf,
    Typef,
    Intf,
    Strf,
    Absf,
    Powf,
    Minf,
    Maxf,
}

impl BuiltinFn {
    /// Resolves a built-in function name, if recognized.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "inputf" => Some(Self::Inputf),
            "typef" => Some(Self::Typef),
            "intf" => Some(Self::Intf),
            "strf" => Some(Self::Strf),
            "absf" => Some(Self::Absf),
            "powf" => Some(Self::Powf),
            "minf" => Some(Self::Minf),
            "maxf" => Some(Self::Maxf),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inputf => "inputf",
            Self::Typef => "typef",
            Self::Intf => "intf",
            Self::Strf => "strf",
            Self::Absf => "absf",
            Self::Powf => "powf",
            Self::Minf => "minf",
            Self::Maxf => "maxf",
        }
    }
}

/// Top-level AST statements produced by the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ASTNode {
    PrintStatement(Box<Expression>),
    ExpressionStatement(Box<Expression>),
    Assignment {
        name: String,
        var_type: String,
        value: Expression,
    },
}

/// Expressions evaluated within statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Variable(String),
    StringLiteral(String),
    IntLiteral(i64),
    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    BuiltinCall {
        func: BuiltinFn,
        args: Vec<Expression>,
    },
}

/// Parsed program unit containing ordered statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub statements: Vec<ASTNode>,
}
