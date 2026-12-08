use crate::compiler::domain::entities::ast::Program;

/// Boundary input for compiling a `.mofo` file by path or identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileFileRequest {
    pub path: String,
}

/// Boundary input for compiling raw `.mofo` source text directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileSourceRequest {
    pub source: String,
}

/// Boundary output returned by `CompileService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileResult {
    pub program: Program,
}
