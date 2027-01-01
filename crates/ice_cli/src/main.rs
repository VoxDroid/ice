//! Entry point of the `ice` command.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ice_cli::run(&args, &mut std::io::stdin(), &mut std::io::stdout(), &mut std::io::stderr())
}
