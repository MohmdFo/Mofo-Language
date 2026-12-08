use std::str::FromStr;

use crate::compiler::domain::entities::token::Token;
use crate::compiler::domain::exceptions::compile_error::CompileError;
use crate::shared::enums::DataType;

/// Pure lexical analysis service converting source text into tokens.
#[derive(Debug, Default, Clone, Copy)]
pub struct LexerService;

impl LexerService {
    pub fn new() -> Self {
        Self
    }

    /// Tokenizes the entire source string, ending with `Token::Eof`.
    pub fn tokenize(&self, input: &str) -> Result<Vec<Token>, CompileError> {
        let mut cursor = LexCursor::new(input);
        let mut tokens = Vec::new();

        loop {
            let token = cursor.next_token()?;
            let is_eof = token == Token::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        Ok(tokens)
    }
}

struct LexCursor<'a> {
    input: &'a str,
    position: usize, // Always a valid UTF-8 byte boundary
}

impl<'a> LexCursor<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, position: 0 }
    }

    fn peek_char(&self) -> Option<char> {
        self.input[self.position..].chars().next()
    }

    fn advance(&mut self, ch: char) {
        self.position += ch.len_utf8();
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek_char() {
            if ch.is_whitespace() {
                self.advance(ch);
            } else {
                break;
            }
        }
    }

    fn next_token(&mut self) -> Result<Token, CompileError> {
        self.skip_whitespace();

        let Some(ch) = self.peek_char() else {
            return Ok(Token::Eof);
        };

        let token = match ch {
            ':' => {
                self.advance(ch);
                Token::Colon
            }
            ',' => {
                self.advance(ch);
                Token::Comma
            }
            '(' => {
                self.advance(ch);
                Token::ParenOpen
            }
            ')' => {
                self.advance(ch);
                Token::ParenClose
            }
            '=' => {
                self.advance(ch);
                Token::Assign
            }
            '+' => {
                self.advance(ch);
                Token::Plus
            }
            '-' => {
                self.advance(ch);
                Token::Minus
            }
            '%' => {
                self.advance(ch);
                Token::Percent
            }
            '*' => {
                self.advance(ch);
                if self.peek_char() == Some('*') {
                    self.advance('*');
                    Token::DoubleStar
                } else {
                    Token::Star
                }
            }
            '/' => {
                self.advance(ch);
                if self.peek_char() == Some('/') {
                    self.advance('/');
                    Token::DoubleSlash
                } else {
                    Token::Slash
                }
            }
            '"' => return self.read_string(),
            '0'..='9' => return self.read_number(),
            'a'..='z' | 'A'..='Z' | '_' => return Ok(self.read_identifier_or_type()),
            other => {
                return Err(CompileError::UnexpectedCharacter {
                    ch: other,
                    byte_offset: self.position,
                });
            }
        };

        Ok(token)
    }

    fn read_string(&mut self) -> Result<Token, CompileError> {
        let quote_offset = self.position;
        self.advance('"');
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch == '"' {
                let literal = self.input[start..self.position].to_string();
                self.advance(ch);
                return Ok(Token::StringLiteral(literal));
            }
            self.advance(ch);
        }

        Err(CompileError::UnterminatedString {
            start_offset: quote_offset,
        })
    }

    fn read_number(&mut self) -> Result<Token, CompileError> {
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch.is_ascii_digit() {
                self.advance(ch);
            } else {
                break;
            }
        }

        if let Some(ch) = self.peek_char() {
            if ch.is_alphabetic() || ch == '_' {
                return Err(CompileError::UnexpectedCharacter {
                    ch,
                    byte_offset: self.position,
                });
            }
        }

        Ok(Token::IntLiteral(
            self.input[start..self.position].to_string(),
        ))
    }

    fn read_identifier_or_type(&mut self) -> Token {
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch.is_alphanumeric() || ch == '_' {
                self.advance(ch);
            } else {
                break;
            }
        }

        let word = &self.input[start..self.position];
        match word {
            "printf" => Token::KeywordPrintf,
            _ if DataType::from_str(word).is_ok() => Token::Type(word.to_string()),
            _ => Token::Identifier(word.to_string()),
        }
    }
}
