use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};

use mofo_language::cli::mapper::program_to_instructions;
use mofo_language::cli::runner::{run_source_captured, run_source_with_input};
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
        lexer.tokenize("x: str = @"),
        Err(CompileError::UnexpectedCharacter { ch: '@', .. })
    ));

    assert!(matches!(
        lexer.tokenize("x: int = 123abc"),
        Err(CompileError::UnexpectedCharacter { ch: 'a', .. })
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
        "Mofo Language 0.2.0"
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

#[test]
fn test_inputf_with_prompt_and_assignment() {
    let source = "name: str = inputf(\"Name: \")\nprintf(name)";
    let output = run_source_with_input(source, vec!["Alice\n".to_string()])
        .expect("inputf with prompt should succeed");

    assert_eq!(output.lines(), vec!["Alice"]);
    assert_eq!(output.raw(), "Name: Alice\n");
}

#[test]
fn test_inputf_without_prompt_variable_prompt_and_standalone() {
    let source = "\
prompt: str = \"Age: \"
age: str = inputf(prompt)
printf(inputf())
inputf(\"Press enter...\")
printf(age)";

    let output = run_source_with_input(
        source,
        vec![
            "25\r\n".to_string(),
            "inline-input\n".to_string(),
            "".to_string(),
        ],
    )
    .expect("all inputf forms should succeed");

    assert_eq!(output.lines(), vec!["inline-input", "25"]);
    assert_eq!(output.raw(), "Age: inline-input\nPress enter...25\n");
}

#[test]
fn test_inputf_eof_returns_runtime_error() {
    let err = run_source_with_input("x: str = inputf()", Vec::new())
        .expect_err("EOF on empty input must fail");

    assert_eq!(
        err.to_string(),
        "Execution Error: Input error: EOF when reading a line"
    );
}

#[test]
fn test_cli_binary_inputf_stdin_piping() {
    let bin = env!("CARGO_BIN_EXE_mofo");
    let mut child = Command::new(bin)
        .arg("examples/input_test.mofo")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn mofo");

    {
        let stdin = child.stdin.as_mut().expect("failed to open stdin");
        stdin
            .write_all(b"Mohmd\r\n")
            .expect("failed to write stdin");
    }

    let output = child.wait_with_output().expect("failed waiting on mofo");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Enter your name: Mohmd\nExecution completed.\n"
    );
}

#[test]
fn test_int_type_declarations_and_printing() {
    let source = "\
count: int = 42
negative: int = -7
copied: int = count
printf(count)
printf(negative)
printf(copied)
printf(100)
printf(-1)";

    let output = run_source_captured(source).expect("int program should execute");
    assert_eq!(output, vec!["42", "-7", "42", "100", "-1"]);
}

#[test]
fn test_int_type_mismatch_errors() {
    let err_str_to_int = run_source_captured("age: int = \"25\"")
        .expect_err("assigning str to int must fail");
    assert_eq!(
        err_str_to_int.to_string(),
        "Execution Error: Type mismatch for variable 'age': expected 'int', got 'str'."
    );

    let err_int_to_str = run_source_captured("name: str = 25")
        .expect_err("assigning int to str must fail");
    assert_eq!(
        err_int_to_str.to_string(),
        "Execution Error: Type mismatch for variable 'name': expected 'str', got 'int'."
    );

    let err_inputf_to_int = run_source_with_input("age: int = inputf()", vec!["25".to_string()])
        .expect_err("assigning inputf() str result to int must fail");
    assert_eq!(
        err_inputf_to_int.to_string(),
        "Execution Error: Type mismatch for variable 'age': expected 'int', got 'str'."
    );
}

#[test]
fn test_int_literal_overflow_returns_parse_error() {
    let err = run_source_captured("big: int = 99999999999999999999999")
        .expect_err("overflowing i64 literal must fail");
    assert!(err.to_string().contains("Invalid integer literal"));
}

#[test]
fn test_typef_for_literals_variables_and_nested_calls() {
    let source = "\
name: str = \"Mofo\"
age: int = -42
t: type = typef(age)
printf(typef(\"hello\"))
printf(typef(100))
printf(typef(name))
printf(t)
printf(typef(t))
printf(typef(typef(100)))";

    let output = run_source_captured(source).expect("typef program should execute");
    assert_eq!(
        output,
        vec![
            "<class 'str'>",
            "<class 'int'>",
            "<class 'str'>",
            "<class 'int'>",
            "<class 'type'>",
            "<class 'type'>",
        ]
    );
}

#[test]
fn test_typef_with_inputf_and_standalone() {
    let source = "\
typef(42)
printf(typef(inputf(\"Enter: \")))";

    let output = run_source_with_input(source, vec!["hello\n".to_string()])
        .expect("typef(inputf(...)) should succeed");

    assert_eq!(output.lines(), vec!["<class 'str'>"]);
    assert_eq!(output.raw(), "Enter: <class 'str'>\n");
}

#[test]
fn test_typef_errors() {
    let missing_arg = run_source_captured("printf(typef())")
        .expect_err("typef() without argument must fail to parse");
    assert!(missing_arg.to_string().contains("Parsing Error:"));

    let type_mismatch = run_source_captured("s: str = typef(42)")
        .expect_err("assigning typef(42) to str must fail");
    assert_eq!(
        type_mismatch.to_string(),
        "Execution Error: Type mismatch for variable 's': expected 'str', got 'type'."
    );

    let undef = run_source_captured("printf(typef(missing))")
        .expect_err("typef(missing) must fail");
    assert_eq!(undef.to_string(), "Execution Error: Undefined variable: missing");
}

#[test]
fn test_int_arithmetic_operators_and_precedence() {
    let source = "\
a: int = 2 + 3 * 4
b: int = (2 + 3) * 4
c: int = -2 ** 2
d: int = (-2) ** 2
e: int = 2 ** 3 ** 2
f: int = +(-5) + --3
printf(a)
printf(b)
printf(c)
printf(d)
printf(e)
printf(f)
printf(10 - 3 - 2)
printf(2 ** 3 * 2)";

    let output = run_source_captured(source).expect("arithmetic should succeed");
    assert_eq!(output, vec!["14", "20", "-4", "4", "512", "-2", "5", "16"]);
}

#[test]
fn test_python_floor_division_and_modulo_semantics() {
    let source = "\
printf(7 / 2)
printf(7 // 2)
printf(-7 // 2)
printf(-7 % 2)
printf(7 // -2)
printf(7 % -2)
printf(-7 // -2)
printf(-7 % -2)";

    let output = run_source_captured(source).expect("floor div/mod should succeed");
    assert_eq!(output, vec!["3", "3", "-4", "1", "-4", "-1", "3", "-1"]);
}

#[test]
fn test_int_builtin_functions() {
    let source = "\
age: int = intf(inputf(\"Age: \"))
next_age: int = age + 1
label: str = \"Next: \" + strf(next_age)
printf(label)
printf(intf())
printf(intf(\"  -42  \"))
printf(strf())
printf(absf(-99))
printf(powf(2, 10))
printf(powf(-2, 3, 5))
printf(minf(9, -3, 4, 0))
printf(maxf(9, -3, 4, 0))";

    let output = run_source_with_input(source, vec!["24\n".to_string()])
        .expect("int builtins should succeed");

    assert_eq!(
        output.lines(),
        vec!["Next: 25", "0", "-42", "", "99", "1024", "2", "-3", "9"]
    );
    assert!(output.raw().starts_with("Age: Next: 25\n"));
}

#[test]
fn test_int_operations_errors_and_edge_cases() {
    let div_zero = run_source_captured("x: int = 10 / 0").expect_err("div by zero must fail");
    assert!(div_zero.to_string().contains("ZeroDivisionError"));

    let mod_zero = run_source_captured("x: int = 10 % 0").expect_err("mod by zero must fail");
    assert!(mod_zero.to_string().contains("ZeroDivisionError"));

    let bad_op = run_source_captured("x: int = 1 + \"a\"").expect_err("int + str must fail");
    assert!(bad_op.to_string().contains("Unsupported operand type(s)"));

    let bad_unary = run_source_captured("x: int = -\"a\"").expect_err("unary - on str must fail");
    assert!(bad_unary.to_string().contains("Bad operand type for unary '-'"));

    let bad_intf = run_source_captured("x: int = intf(\"abc\")").expect_err("intf(\"abc\") must fail");
    assert!(bad_intf.to_string().contains("ValueError"));

    let bad_absf = run_source_captured("x: int = absf(\"abc\")").expect_err("absf(\"abc\") must fail");
    assert!(bad_absf.to_string().contains("Invalid argument type for absf()"));

    let bad_arity = run_source_captured("x: int = powf(2)").expect_err("powf(2) must fail");
    assert!(bad_arity.to_string().contains("powf() expected 2 or 3 argument(s), got 1."));

    let unknown_fn = run_source_captured("x: int = foo(1)").expect_err("unknown fn must fail");
    assert!(unknown_fn.to_string().contains("Unknown function 'foo'"));

    let min_i64 = run_source_captured("m: int = -9223372036854775808\nprintf(m % -1)")
        .expect("i64::MIN % -1 should return 0 without panic");
    assert_eq!(min_i64, vec!["0"]);

    let abs_overflow = run_source_captured("m: int = -9223372036854775808\nprintf(absf(m))")
        .expect_err("absf(i64::MIN) must overflow cleanly");
    assert!(abs_overflow.to_string().contains("OverflowError"));
}
