//! The `ice` command: reads arguments and prints. It holds no compiler logic.

use std::io::{self, Read, Write};
use std::process::ExitCode;

use ice_base::{Diagnostic, FileTable, Sink};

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
pub fn run(
    args: &[String],
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> ExitCode {
    match dispatch(args, input, out, err) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(OUTPUT_FAILED),
    }
}

fn dispatch(
    args: &[String],
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            out.write_all(HELP.as_bytes())?;
            Ok(0)
        }
        Some("version" | "--version" | "-V") => {
            writeln!(out, "ice {}", env!("CARGO_PKG_VERSION"))?;
            Ok(0)
        }
        // Not in the help: only for tools/compare_parsers.py.
        Some("dump-tree") => {
            let mut programs = Vec::new();
            input.read_to_end(&mut programs)?;
            out.write_all(dump_trees(programs).as_bytes())?;
            Ok(0)
        }
        Some(other) => {
            writeln!(err, "error: unknown command `{other}`\nhelp: run `ice help`")?;
            Ok(USAGE)
        }
    }
}

/// Parses programs with a NUL byte between them. Gives, for each, a line with its error codes and then its
/// tree, again with NUL bytes between them.
fn dump_trees(programs: Vec<u8>) -> String {
    let dump =
        move || programs.split(|&byte| byte == 0).map(dump_tree).collect::<Vec<_>>().join("\0");
    // See docs/as-built.md for the size of the stack.
    let thread = std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(dump);
    thread.expect("a thread can start").join().expect("the parser does not panic")
}

fn dump_tree(program: &[u8]) -> String {
    let mut files = FileTable::default();
    let file = match files.add("program", program.to_vec()) {
        Ok(file) => file,
        Err(error) => {
            return Diagnostic::bad_file("program", error).code.number().to_string() + "\n";
        }
    };
    let mut sink = Sink::default();
    let tree = ice_syntax::parse(&files, file, &mut sink);
    let codes: Vec<&str> =
        sink.finish().iter().map(|diagnostic| diagnostic.code.number()).collect();
    format!("{}\n{}", codes.join(" "), ice_syntax::dump(&tree, &files))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that always fails, like a closed pipe.
    struct Closed;

    impl Read for Closed {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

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
        let code =
            dispatch(&args, &mut io::empty(), &mut out, &mut err).expect("writing to memory works");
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
        assert_eq!(run(&[], &mut io::empty(), &mut out, &mut Closed), ExitCode::SUCCESS);
        assert_eq!(out, HELP.as_bytes());
    }

    #[test]
    fn a_closed_output_is_reported_as_failure() {
        assert!(Closed.flush().is_ok());
        for command in ["help", "version", "melt", "dump-tree"] {
            let args = [command.to_string()];
            assert_eq!(
                run(&args, &mut Closed, &mut Closed, &mut Closed),
                ExitCode::from(OUTPUT_FAILED)
            );
        }
    }

    #[test]
    fn trees_are_dumped_with_their_errors() {
        let args = ["dump-tree".to_string()];
        let mut out = Vec::new();
        let mut input = &b"use a\0use\0\xFF\0"[..];
        assert_eq!(run(&args, &mut input, &mut out, &mut Closed), ExitCode::SUCCESS);
        assert_eq!(
            String::from_utf8(out).expect("output is UTF-8"),
            "\n(use a)\n\0E0101\n(error)\n\0E0007\n\0\n"
        );
        assert_eq!(
            run(&args, &mut &b""[..], &mut Closed, &mut Closed),
            ExitCode::from(OUTPUT_FAILED)
        );
    }
}
