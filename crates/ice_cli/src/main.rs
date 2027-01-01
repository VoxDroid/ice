//! Entry point of the `ice` command.

use std::io::IsTerminal;
use std::num::NonZero;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let surroundings = ice_cli::Surroundings {
        // If it cannot be known, the empty path makes `ice check` say what cannot be read.
        folder: std::env::current_dir().unwrap_or_default(),
        terminal: std::io::stderr().is_terminal(),
        no_color: std::env::var_os("NO_COLOR").is_some(),
        threads: std::thread::available_parallelism().map_or(1, NonZero::get),
    };
    let (mut input, mut out, mut err) = (std::io::stdin(), std::io::stdout(), std::io::stderr());
    ice_cli::run(&args, &surroundings, &mut input, &mut out, &mut err)
}
