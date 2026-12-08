use std::collections::HashMap;

use crate::cli::mapper::program_to_instructions;
use crate::compiler::adapters::wiring::build_compile_service::{
    build_compile_service, build_in_memory_compile_service,
};
use crate::compiler::domain::exceptions::compile_error::CompileError;
use crate::compiler::helpers::dtos::{CompileFileRequest, CompileSourceRequest};
use crate::runtime::adapters::memory::output_writer::OutputBuffer;
use crate::runtime::adapters::wiring::build_execution_service::{
    build_buffered_execution_service_with_input, build_execution_service,
};
use crate::runtime::helpers::dtos::ExecuteProgramRequest;
use crate::shared::errors::MofoError;

pub const VERSION: &str = "Mofo Language 0.2.0";

/// Driving CLI adapter: parses arguments, wires bounded-context services, and runs a `.mofo` file.
pub fn run_cli(args: &[String]) -> Result<(), MofoError> {
    if args.len() == 2 && args[1] == "--version" {
        println!("{}", VERSION);
        return Ok(());
    }

    if args.len() != 2 {
        let program_name = args.first().map(String::as_str).unwrap_or("mofo");
        return Err(MofoError::CliUsage(format!(
            "Usage: {} <filename.mofo>",
            program_name
        )));
    }

    let filename = &args[1];
    if !filename.ends_with(".mofo") {
        return Err(MofoError::CliUsage(
            "Error: File must have a .mofo extension.".to_string(),
        ));
    }

    let compile_service = build_compile_service();
    let compiled = compile_service
        .compile_file(CompileFileRequest {
            path: filename.clone(),
        })
        .map_err(map_compile_error)?;

    let instructions = program_to_instructions(compiled.program);
    let mut execution_service = build_execution_service();
    execution_service
        .execute_program(ExecuteProgramRequest { instructions })
        .map_err(|err| MofoError::Runtime(err.to_string()))?;

    println!("Execution completed.");
    Ok(())
}

/// Compiles and executes raw source text using in-memory adapters, returning captured output lines.
pub fn run_source_captured(source: &str) -> Result<Vec<String>, MofoError> {
    Ok(run_source_with_input(source, Vec::new())?.lines())
}

/// Compiles and executes raw source text with pre-seeded input lines, returning full output buffer.
pub fn run_source_with_input(source: &str, inputs: Vec<String>) -> Result<OutputBuffer, MofoError> {
    let compile_service = build_in_memory_compile_service(HashMap::new());
    let compiled = compile_service
        .compile_source(CompileSourceRequest {
            source: source.to_string(),
        })
        .map_err(map_compile_error)?;

    let instructions = program_to_instructions(compiled.program);
    let (mut execution_service, output_buffer) =
        build_buffered_execution_service_with_input(inputs);
    execution_service
        .execute_program(ExecuteProgramRequest { instructions })
        .map_err(|err| MofoError::Runtime(err.to_string()))?;

    Ok(output_buffer)
}

fn map_compile_error(err: CompileError) -> MofoError {
    match err {
        CompileError::SourceRead(msg) => MofoError::Io(msg),
        other => MofoError::Compile(other.to_string()),
    }
}
