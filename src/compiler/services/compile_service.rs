use crate::compiler::domain::exceptions::compile_error::CompileError;
use crate::compiler::helpers::dtos::{CompileFileRequest, CompileResult, CompileSourceRequest};
use crate::compiler::ports::source_reader::SourceReader;
use crate::compiler::services::lexer_service::LexerService;
use crate::compiler::services::parser_service::ParserService;

/// Application service orchestrating source loading, lexing, and parsing.
pub struct CompileService {
    source_reader: Box<dyn SourceReader>,
    lexer: LexerService,
    parser: ParserService,
}

impl CompileService {
    pub fn new(source_reader: Box<dyn SourceReader>) -> Self {
        Self {
            source_reader,
            lexer: LexerService::new(),
            parser: ParserService::new(),
        }
    }

    /// Reads source code via the `SourceReader` port and compiles it into an AST `Program`.
    pub fn compile_file(&self, request: CompileFileRequest) -> Result<CompileResult, CompileError> {
        let source = self.source_reader.read_source(&request.path)?;
        self.compile_source(CompileSourceRequest { source })
    }

    /// Compiles raw Mofo source text directly into an AST `Program`.
    pub fn compile_source(
        &self,
        request: CompileSourceRequest,
    ) -> Result<CompileResult, CompileError> {
        let tokens = self.lexer.tokenize(&request.source)?;
        let program = self.parser.parse_program(&tokens)?;
        Ok(CompileResult { program })
    }
}
