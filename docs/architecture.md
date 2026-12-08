# Mofo Language Architecture

Mofo Language follows a **Hexagonal (Ports & Adapters)** architecture organized into bounded contexts inside a single Rust crate.

## Directory Layout

```text
src/
├── lib.rs                           # Crate root exposing contexts & shared
├── main.rs                          # Thin binary entrypoint
├── shared/                          # Cross-cutting primitives (no business use-cases)
│   ├── enums.rs                     # DataType (str, int, type)
│   └── errors.rs                    # MofoError & CLI exit codes
├── cli/                             # Driving CLI adapter & composition root
│   ├── mapper.rs                    # Maps compiler AST -> runtime instructions
│   └── runner.rs                    # Arg parsing, wiring calls, error handling
├── compiler/                        # Bounded context: source -> AST
│   ├── domain/
│   │   ├── entities/                # Token, ASTNode, Expression, Program
│   │   ├── enums.rs                 # StatementKind
│   │   └── exceptions/              # CompileError
│   ├── ports/                       # SourceReader trait
│   ├── services/                    # LexerService, ParserService, CompileService
│   ├── helpers/                     # CompileFileRequest, CompileSourceRequest, CompileResult
│   └── adapters/
│       ├── fs/                      # FsSourceReader
│       ├── memory/                  # InMemorySourceReader
│       └── wiring/                  # build_compile_service(), build_in_memory_compile_service()
└── runtime/                         # Bounded context: AST instructions -> execution
    ├── domain/
    │   ├── entities/                # Value, VariableRecord, Instruction, EvalExpr
    │   ├── enums.rs                 # ExecutionStatus
    │   └── exceptions/              # RuntimeError
    ├── ports/                       # SymbolRepository, OutputWriter, InputReader traits
    ├── services/                    # ExecutionService
    ├── helpers/                     # ExecuteProgramRequest, ExecutionReport
    └── adapters/
        ├── memory/                  # InMemorySymbolRepository, BufferOutputWriter, InMemoryInputReader
        ├── stdio/                   # StdoutOutputWriter, StdinInputReader
        └── wiring/                  # build_execution_service(), build_buffered_execution_service()
```

## Dependency Rule (Strict)

```text
cli::runner  →  adapters::wiring::build_*_service()  →  services  →  ports (traits)
                                                            ↑
                                               adapters implement ports
```

- `domain/` and `ports/` never import `adapters/`, filesystem I/O, or stdio.
- `services/` depend only on `ports/`, `domain/`, `helpers/`, and `shared/`.
- `compiler` and `runtime` bounded contexts do not import each other; `cli::mapper` translates `compiler` AST into `runtime` instructions at the composition boundary.
- `adapters/` implement ports and provide `build_*_service()` wiring factories.

## Execution Flow

```text
mofo <file.mofo>
  → cli::runner::run_cli()
  → compiler::adapters::wiring::build_compile_service()
  → CompileService::compile_file()
  → SourceReader (FsSourceReader) → LexerService → ParserService → Program
  → cli::mapper::program_to_instructions()
  → runtime::adapters::wiring::build_execution_service()
  → ExecutionService::execute_program()
  → SymbolRepository (InMemorySymbolRepository) + OutputWriter (StdoutOutputWriter)
```
