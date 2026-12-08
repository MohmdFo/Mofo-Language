use std::collections::HashMap;
use std::process::Command;

use mofo_language::cli::mapper::program_to_instructions;
use mofo_language::cli::runner::run_source_captured;
use mofo_language::compiler::adapters::wiring::build_compile_service::build_in_memory_compile_service;
use mofo_language::compiler::domain::entities::token::Token;
use mofo_language::compiler::domain::exceptions::compile_error::CompileError;
use mofo_language::compiler::helpers::dtos::CompileFileRequest;
use mofo_language::compiler::services::lexer_service::LexerService;
use mofo_language::compiler::services::parser_service::ParserService;
use mofo_language::runtime::adapters::wiring::build_execution_service::build_buffered_execution_service;
use mofo_language::runtime::domain::enums::ExecutionStatus;
use mofo_language::runtime::domain::exceptions::runtime_error::RuntimeError;
use mofo_language::runtime::helpers::dtos::ExecuteProgramRequest;

#[test]
fn test_lexer_with_underscored_variables() {
    let input = "_my_var: str = \"Hello, Variable!\"";
    let lexer = LexerService::new();

    let tokens = lexer.tokenize(input).expect("lexing should succeed");

    assert_eq!(
        tokens,
        vec![
            Token::Identifier("_my_var".to_string()),
            Token::Colon,
            Token::Type("str".to_string()),
            Token::Assign,
            Token::StringLiteral("Hello, Variable!".to_string()),
            Token::Eof,
        ]
    );
}

#[test]
fn test_lexer_utf8_strings_and_errors() {
    let lexer = LexerService::new();

    let tokens = lexer
        .tokenize("greeting: str = \"سلام 🚀\"")
        .expect("UTF-8 string literal should lex cleanly");
    assert_eq!(
        tokens,
        vec![
            Token::Identifier("greeting".to_string()),
            Token::Colon,
            Token::Type("str".to_string()),
            Token::Assign,
            Token::StringLiteral("سلام 🚀".to_string()),
            Token::Eof,
        ]
    );

    assert!(matches!(
        lexer.tokenize("x: str = \"unterminated"),
        Err(CompileError::UnterminatedString { .. })
    ));

    assert!(matches!(
        lexer.tokenize("x: str = 123"),
        Err(CompileError::UnexpectedCharacter { ch: '1', .. })
    ));
}

#[test]
fn test_interpreter_with_underscored_variables() {
    let source = "_my_var: str = \"Hello, Variable!\"\nprintf(_my_var)";
    let output = run_source_captured(source).expect("program should execute");

    assert_eq!(output, vec!["Hello, Variable!".to_string()]);
}

#[test]
fn test_in_memory_compile_and_execute_pipeline() {
    let mut files = HashMap::new();
    files.insert(
        "virtual.mofo".to_string(),
        "msg: str = \"Hexagonal Mofo\"\nprintf(msg)\nprintf(\"Done\")".to_string(),
    );

    let compile_service = build_in_memory_compile_service(files);
    let compiled = compile_service
        .compile_file(CompileFileRequest {
            path: "virtual.mofo".to_string(),
        })
        .expect("in-memory compile should succeed");

    let instructions = program_to_instructions(compiled.program);
    let (mut execution_service, buffer) = build_buffered_execution_service();
    let report = execution_service
        .execute_program(ExecuteProgramRequest { instructions })
        .expect("execution should succeed");

    assert_eq!(report.status, ExecutionStatus::Completed);
    assert_eq!(report.executed_instructions, 3);
    assert_eq!(buffer.lines(), vec!["Hexagonal Mofo", "Done"]);
}

#[test]
fn test_parse_error_on_missing_type_annotation() {
    let lexer = LexerService::new();
    let parser = ParserService::new();

    let tokens = lexer
        .tokenize("_my_var = \"Hello\"")
        .expect("tokens should lex");
    let err = parser
        .parse_program(&tokens)
        .expect_err("assignment without ': type' must fail to parse");

    assert_eq!(
        err,
        CompileError::ParseError("Expected ':' after variable name '_my_var'.".to_string())
    );
}

#[test]
fn test_runtime_error_on_undefined_variable() {
    let lexer = LexerService::new();
    let parser = ParserService::new();

    let tokens = lexer.tokenize("printf(missing)").unwrap();
    let program = parser.parse_program(&tokens).unwrap();
    let instructions = program_to_instructions(program);

    let (mut execution_service, _) = build_buffered_execution_service();
    let err = execution_service
        .execute_program(ExecuteProgramRequest { instructions })
        .expect_err("printing undefined variable must fail");

    assert_eq!(err, RuntimeError::UndefinedVariable("missing".to_string()));
}

#[test]
fn test_cli_binary_exit_codes_and_examples() {
    let bin = env!("CARGO_BIN_EXE_mofo");

    let version = Command::new(bin).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim(),
        "Mofo Language 0.1.0"
    );

    let valid = Command::new(bin)
        .arg("examples/variable_test.mofo")
        .output()
        .unwrap();
    assert!(valid.status.success());
    assert_eq!(
        String::from_utf8_lossy(&valid.stdout),
        "Hello, Variable!\nExecution completed.\n"
    );

    let bad_ext = Command::new(bin).arg("README.md").output().unwrap();
    assert!(!bad_ext.status.success());
    assert!(String::from_utf8_lossy(&bad_ext.stderr).contains(".mofo extension"));

    let missing_file = Command::new(bin).arg("does_not_exist.mofo").output().unwrap();
    assert!(!missing_file.status.success());
    assert!(String::from_utf8_lossy(&missing_file.stderr).contains("Error reading file"));
}
