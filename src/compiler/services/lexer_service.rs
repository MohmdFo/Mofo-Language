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

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek_char() {
            if ch.is_whitespace() {
                self.position += ch.len_utf8();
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

        match ch {
            ':' => {
                self.position += ch.len_utf8();
                Ok(Token::Colon)
            }
            '(' => {
                self.position += ch.len_utf8();
                Ok(Token::ParenOpen)
            }
            ')' => {
                self.position += ch.len_utf8();
                Ok(Token::ParenClose)
            }
            '=' => {
                self.position += ch.len_utf8();
                Ok(Token::Assign)
            }
            '"' => self.read_string(),
            'a'..='z' | 'A'..='Z' | '_' => Ok(self.read_identifier_or_type()),
            other => Err(CompileError::UnexpectedCharacter {
                ch: other,
                byte_offset: self.position,
            }),
        }
    }

    fn read_string(&mut self) -> Result<Token, CompileError> {
        let quote_offset = self.position;
        self.position += '"'.len_utf8();
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch == '"' {
                let literal = self.input[start..self.position].to_string();
                self.position += ch.len_utf8();
                return Ok(Token::StringLiteral(literal));
            }
            self.position += ch.len_utf8();
        }

        Err(CompileError::UnterminatedString {
            start_offset: quote_offset,
        })
    }

    fn read_identifier_or_type(&mut self) -> Token {
        let start = self.position;

        while let Some(ch) = self.peek_char() {
            if ch.is_alphanumeric() || ch == '_' {
                self.position += ch.len_utf8();
            } else {
                break;
            }
        }

        let word = &self.input[start..self.position];
        match word {
            "printf" => Token::KeywordPrintf,
            "inputf" => Token::KeywordInputf,
            t if t == DataType::Str.as_str() => Token::Type(word.to_string()),
            _ => Token::Identifier(word.to_string()),
        }
    }
}
