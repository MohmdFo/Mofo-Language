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
    InputCall(Option<Box<Expression>>),
    TypeCall(Box<Expression>),
}

/// Parsed program unit containing ordered statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub statements: Vec<ASTNode>,
}
