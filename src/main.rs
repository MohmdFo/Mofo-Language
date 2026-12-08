use std::env;
use std::process;

use mofo_language::cli::runner::run_cli;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Err(err) = run_cli(&args) {
        eprintln!("{}", err);
        process::exit(err.exit_code());
    }
}
