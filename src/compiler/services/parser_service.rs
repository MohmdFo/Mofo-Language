use crate::compiler::domain::entities::ast::{ASTNode, Expression, Program};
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
            Some(Token::KeywordInputf | Token::KeywordTypef) => {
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
        let expression = self.parse_single_arg_call("printf")?;
        Ok(ASTNode::PrintStatement(Box::new(expression)))
    }

    fn parse_single_arg_call(&mut self, fn_name: &str) -> Result<Expression, CompileError> {
        self.consume(); // keyword
        self.expect(
            &Token::ParenOpen,
            &format!("Expected '(' after '{}'.", fn_name),
        )?;
        let argument = self.parse_expression()?;
        self.expect(
            &Token::ParenClose,
            &format!("Expected ')' after {} argument.", fn_name),
        )?;
        Ok(argument)
    }

    fn parse_type_call(&mut self) -> Result<Expression, CompileError> {
        let argument = self.parse_single_arg_call("typef")?;
        Ok(Expression::TypeCall(Box::new(argument)))
    }

    fn parse_input_call(&mut self) -> Result<Expression, CompileError> {
        self.consume(); // 'inputf'
        self.expect(&Token::ParenOpen, "Expected '(' after 'inputf'.")?;

        let prompt = if self.current_token() == Some(&Token::ParenClose) {
            None
        } else {
            Some(Box::new(self.parse_expression()?))
        };

        self.expect(&Token::ParenClose, "Expected ')' after inputf argument.")?;
        Ok(Expression::InputCall(prompt))
    }

    fn parse_expression(&mut self) -> Result<Expression, CompileError> {
        match self.current_token() {
            Some(Token::StringLiteral(value)) => {
                let expr = Expression::StringLiteral(value.clone());
                self.consume();
                Ok(expr)
            }
            Some(Token::IntLiteral(raw)) => {
                let raw_digits = raw.clone();
                self.consume();
                Self::parse_int_literal(&raw_digits, false)
            }
            Some(Token::Minus) => {
                self.consume();
                let Some(Token::IntLiteral(raw)) = self.current_token() else {
                    return Err(CompileError::ParseError(
                        "Expected an integer literal after '-'.".to_string(),
                    ));
                };
                let raw_digits = raw.clone();
                self.consume();
                Self::parse_int_literal(&raw_digits, true)
            }
            Some(Token::Identifier(name)) => {
                let expr = Expression::Variable(name.clone());
                self.consume();
                Ok(expr)
            }
            Some(Token::KeywordInputf) => self.parse_input_call(),
            Some(Token::KeywordTypef) => self.parse_type_call(),
            _ => Err(CompileError::ParseError(
                "Expected a literal, variable name, or 'inputf(...)'/'typef(...)' expression."
                    .to_string(),
            )),
        }
    }

    fn parse_int_literal(digits: &str, negative: bool) -> Result<Expression, CompileError> {
        let text = if negative {
            format!("-{}", digits)
        } else {
            digits.to_string()
        };

        text.parse::<i64>()
            .map(Expression::IntLiteral)
            .map_err(|_| CompileError::ParseError(format!("Invalid integer literal '{}'.", text)))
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
}
