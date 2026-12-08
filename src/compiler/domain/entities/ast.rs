/// Top-level AST statements produced by the parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ASTNode {
    PrintStatement(Box<Expression>),
    Assignment {
        name: String,
        var_type: String,
        value: String,
    },
}

/// Expressions evaluated within statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Variable(String),
    StringLiteral(String),
}

/// Parsed program unit containing ordered statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub statements: Vec<ASTNode>,
}
