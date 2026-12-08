use crate::compiler::domain::entities::ast::{
    ASTNode, BinaryOp, BuiltinFn, Expression, Program, UnaryOp,
};
use crate::compiler::domain::entities::token::Token;
use crate::compiler::domain::exceptions::compile_error::CompileError;

/// Pure syntax analysis service converting tokens into a `Program` AST.
#[derive(Debug, Default, Clone, Copy)]
pub struct ParserService;

impl ParserService {
    pub fn new() -> Self {
        Self
    }

    /// Parses a slice of tokens into a `Program`.
    pub fn parse_program(&self, tokens: &[Token]) -> Result<Program, CompileError> {
        let mut cursor = ParseCursor::new(tokens);
        let mut statements = Vec::new();

        while let Some(token) = cursor.current_token() {
            if *token == Token::Eof {
                break;
            }
            statements.push(cursor.parse_statement()?);
        }

        Ok(Program { statements })
    }
}

struct ParseCursor<'a> {
    tokens: &'a [Token],
    position: usize,
}

impl<'a> ParseCursor<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, position: 0 }
    }

    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn peek_token(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.position + offset)
    }

    fn consume(&mut self) {
        self.position += 1;
    }

    fn expect(&mut self, expected: &Token, message: &str) -> Result<(), CompileError> {
        if self.current_token() != Some(expected) {
            return Err(CompileError::ParseError(message.to_string()));
        }
        self.consume();
        Ok(())
    }

    fn parse_statement(&mut self) -> Result<ASTNode, CompileError> {
        match self.current_token() {
            Some(Token::KeywordPrintf) => self.parse_print_statement(),
            Some(Token::Identifier(_)) if self.peek_token(1) == Some(&Token::ParenOpen) => {
                let expr = self.parse_expression()?;
                Ok(ASTNode::ExpressionStatement(Box::new(expr)))
            }
            Some(Token::Identifier(_)) => self.parse_assignment(),
            _ => Err(CompileError::ParseError(
                "Unexpected token at the start of the statement.".to_string(),
            )),
        }
    }

    fn parse_print_statement(&mut self) -> Result<ASTNode, CompileError> {
        self.consume(); // 'printf'
        self.expect(&Token::ParenOpen, "Expected '(' after 'printf'.")?;
        let expression = self.parse_expression()?;
        self.expect(&Token::ParenClose, "Expected ')' after printf argument.")?;
        Ok(ASTNode::PrintStatement(Box::new(expression)))
    }

    fn parse_assignment(&mut self) -> Result<ASTNode, CompileError> {
        let Some(Token::Identifier(name)) = self.current_token() else {
            return Err(CompileError::ParseError(
                "Expected a variable name.".to_string(),
            ));
        };
        let variable_name = name.clone();
        self.consume();

        self.expect(
            &Token::Colon,
            &format!("Expected ':' after variable name '{}'.", variable_name),
        )?;

        let Some(Token::Type(var_type)) = self.current_token() else {
            return Err(CompileError::ParseError(
                "Expected a type after ':'.".to_string(),
            ));
        };
        let variable_type = var_type.clone();
        self.consume();

        self.expect(
            &Token::Assign,
            &format!(
                "Expected '=' after variable type '{}' for '{}'.",
                variable_type, variable_name
            ),
        )?;

        let value = self.parse_expression()?;

        Ok(ASTNode::Assignment {
            name: variable_name,
            var_type: variable_type,
            value,
        })
    }

    fn parse_expression(&mut self) -> Result<Expression, CompileError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_multiplicative()?;

        loop {
            let op = match self.current_token() {
                Some(Token::Plus) => BinaryOp::Add,
                Some(Token::Minus) => BinaryOp::Sub,
                _ => break,
            };
            self.consume();
            let right = self.parse_multiplicative()?;
            expr = Expression::Binary {
                op,
                left: Box::new(expr),
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_multiplicative(&mut self) -> Result<Expression, CompileError> {
        let mut expr = self.parse_unary()?;

        loop {
            let op = match self.current_token() {
                Some(Token::Star) => BinaryOp::Mul,
                Some(Token::Slash) => BinaryOp::Div,
                Some(Token::DoubleSlash) => BinaryOp::FloorDiv,
                Some(Token::Percent) => BinaryOp::Mod,
                _ => break,
            };
            self.consume();
            let right = self.parse_unary()?;
            expr = Expression::Binary {
                op,
                left: Box::new(expr),
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expression, CompileError> {
        match self.current_token() {
            Some(Token::Plus) => {
                self.consume();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Plus,
                    operand: Box::new(operand),
                })
            }
            Some(Token::Minus) => {
                // Fold i64::MIN literal directly unless followed by '**' (Python: -x**y == -(x**y)).
                if let Some(Token::IntLiteral(raw)) = self.peek_token(1) {
                    if raw == "9223372036854775808"
                        && self.peek_token(2) != Some(&Token::DoubleStar)
                    {
                        self.consume();
                        self.consume();
                        return Ok(Expression::IntLiteral(i64::MIN));
                    }
                }
                self.consume();
                let operand = self.parse_unary()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Minus,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expression, CompileError> {
        let base = self.parse_primary()?;

        if self.current_token() == Some(&Token::DoubleStar) {
            self.consume();
            let exponent = self.parse_unary()?;
            return Ok(Expression::Binary {
                op: BinaryOp::Pow,
                left: Box::new(base),
                right: Box::new(exponent),
            });
        }

        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<Expression, CompileError> {
        match self.current_token() {
            Some(Token::StringLiteral(value)) => {
                let expr = Expression::StringLiteral(value.clone());
                self.consume();
                Ok(expr)
            }
            Some(Token::IntLiteral(raw)) => {
                let raw_digits = raw.clone();
                self.consume();
                raw_digits
                    .parse::<i64>()
                    .map(Expression::IntLiteral)
                    .map_err(|_| {
                        CompileError::ParseError(format!(
                            "Invalid integer literal '{}'.",
                            raw_digits
                        ))
                    })
            }
            Some(Token::ParenOpen) => {
                self.consume();
                let expr = self.parse_expression()?;
                self.expect(&Token::ParenClose, "Expected ')' after expression.")?;
                Ok(expr)
            }
            Some(Token::Identifier(name)) => {
                let ident = name.clone();
                self.consume();
                if self.current_token() == Some(&Token::ParenOpen) {
                    self.parse_builtin_call(&ident)
                } else {
                    Ok(Expression::Variable(ident))
                }
            }
            _ => Err(CompileError::ParseError(
                "Expected a literal, variable name, parenthesized expression, or function call."
                    .to_string(),
            )),
        }
    }

    fn parse_builtin_call(&mut self, name: &str) -> Result<Expression, CompileError> {
        let Some(func) = BuiltinFn::from_name(name) else {
            return Err(CompileError::ParseError(format!(
                "Unknown function '{}'.",
                name
            )));
        };

        self.consume(); // '('
        let mut args = Vec::new();

        if self.current_token() != Some(&Token::ParenClose) {
            loop {
                args.push(self.parse_expression()?);
                if self.current_token() == Some(&Token::Comma) {
                    self.consume();
                } else {
                    break;
                }
            }
        }

        self.expect(
            &Token::ParenClose,
            &format!("Expected ')' after {} argument.", func.as_str()),
        )?;

        Self::validate_arity(func, args.len())?;

        Ok(Expression::BuiltinCall { func, args })
    }

    fn validate_arity(func: BuiltinFn, count: usize) -> Result<(), CompileError> {
        let valid = match func {
            BuiltinFn::Inputf | BuiltinFn::Intf | BuiltinFn::Strf => count <= 1,
            BuiltinFn::Typef | BuiltinFn::Absf => count == 1,
            BuiltinFn::Powf => count == 2 || count == 3,
            BuiltinFn::Minf | BuiltinFn::Maxf => count >= 1,
        };

        if valid {
            return Ok(());
        }

        let expected = match func {
            BuiltinFn::Inputf | BuiltinFn::Intf | BuiltinFn::Strf => "0 or 1",
            BuiltinFn::Typef | BuiltinFn::Absf => "1",
            BuiltinFn::Powf => "2 or 3",
            BuiltinFn::Minf | BuiltinFn::Maxf => "at least 1",
        };

        Err(CompileError::ParseError(format!(
            "{}() expected {} argument(s), got {}.",
            func.as_str(),
            expected,
            count
        )))
    }
}
