/// High-level statement constructs recognized by the Mofo grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementKind {
    Print,
    Expression,
    Assignment,
}
