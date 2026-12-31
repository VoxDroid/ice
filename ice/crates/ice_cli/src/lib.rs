//! The `ice` command: reads arguments and prints. It holds no compiler logic.

use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "\
Ice, a memory-safe systems language

Usage: ice <command>

Commands:
  help      Show this text
  version   Show the version
";

/// Exit code for wrong usage.
const USAGE: u8 = 2;
/// Exit code when the output cannot be written.
const OUTPUT_FAILED: u8 = 1;

/// Runs one command and returns the exit code of the process.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> ExitCode {
    match dispatch(args, out, err) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(OUTPUT_FAILED),
    }
}

fn dispatch(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            out.write_all(HELP.as_bytes())?;
            Ok(0)
        }
        Some("version" | "--version" | "-V") => {
            writeln!(out, "ice {}", env!("CARGO_PKG_VERSION"))?;
            Ok(0)
        }
        Some(other) => {
            writeln!(err, "error: unknown command `{other}`\nhelp: run `ice help`")?;
            Ok(USAGE)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that always fails, like a closed pipe.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn dispatched(args: &[&str]) -> (u8, String, String) {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = dispatch(&args, &mut out, &mut err).expect("writing to memory works");
        let text = |bytes| String::from_utf8(bytes).expect("output is UTF-8");
        (code, text(out), text(err))
    }

    #[test]
    fn help_is_shown_with_and_without_a_command() {
        for args in [&[][..], &["help"], &["--help"], &["-h"]] {
            assert_eq!(dispatched(args), (0, HELP.to_string(), String::new()));
        }
    }

    #[test]
    fn version_matches_the_package() {
        let expected = format!("ice {}\n", env!("CARGO_PKG_VERSION"));
        for flag in ["version", "--version", "-V"] {
            assert_eq!(dispatched(&[flag]), (0, expected.clone(), String::new()));
        }
    }

    #[test]
    fn unknown_command_is_a_usage_error() {
        let (code, out, err) = dispatched(&["melt"]);
        assert_eq!((code, out.as_str()), (USAGE, ""));
        assert_eq!(err, "error: unknown command `melt`\nhelp: run `ice help`\n");
    }

    #[test]
    fn success_becomes_the_exit_code() {
        let mut out = Vec::new();
        assert_eq!(run(&[], &mut out, &mut Closed), ExitCode::SUCCESS);
        assert_eq!(out, HELP.as_bytes());
    }

    #[test]
    fn a_closed_output_is_reported_as_failure() {
        assert!(Closed.flush().is_ok());
        for command in ["help", "version", "melt"] {
            let args = [command.to_string()];
            assert_eq!(run(&args, &mut Closed, &mut Closed), ExitCode::from(OUTPUT_FAILED));
        }
    }
}
