//! The `ice` command: reads arguments and prints. It holds no compiler logic.

mod fmt;

use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use ice_base::{Diagnostic, FileTable, Format, Sink};
use ice_driver::{Disk, Start};

const HELP: &str = "\
Ice, a memory-safe systems language

Usage: ice <command>

Commands:
  check [FILE]            Find errors in a project, or in one file
  fmt [--check] [PATHS]   Lay out source files in the one style
  help                    Show this text
  version                 Show the version
";

/// Exit code for wrong usage.
const USAGE: u8 = 2;
/// Exit code when the output cannot be written.
const OUTPUT_FAILED: u8 = 1;

/// Exit code for errors in the user's code.
const ERRORS: u8 = 1;

/// What `ice` knows about where it runs.
#[derive(Clone, Debug, Default)]
pub struct Surroundings {
    /// The current folder.
    pub folder: PathBuf,
    /// Whether the error output is a terminal.
    pub terminal: bool,
    /// Whether `NO_COLOR` is set.
    pub no_color: bool,
    /// How many threads may work at the same time.
    pub threads: usize,
}

/// Runs one command and returns the exit code of the process.
pub fn run(
    args: &[OsString],
    surroundings: &Surroundings,
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> ExitCode {
    match dispatch(args, surroundings, input, out, err) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(OUTPUT_FAILED),
    }
}

fn dispatch(
    args: &[OsString],
    surroundings: &Surroundings,
    input: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let command = args.first().map(|command| command.to_string_lossy());
    match command.as_deref() {
        Some("check") => check(&args[1..], surroundings, out, err),
        None | Some("help" | "--help" | "-h") => {
            out.write_all(HELP.as_bytes())?;
            Ok(0)
        }
        Some("version" | "--version" | "-V") => {
            writeln!(out, "ice {}", env!("CARGO_PKG_VERSION"))?;
            Ok(0)
        }
        // Not in the help: only for tools/compare_parsers.py.
        Some("dump-tree") => for_programs(input, out, dump_tree),
        // Not in the help: only for tools/compare_format.py.
        Some("fmt-programs") => for_programs(input, out, fmt::program),
        Some("fmt") => fmt::run(&args[1..], surroundings, out, err),
        Some(other) => usage(&format!("unknown command `{other}`"), err),
    }
}

fn usage(problem: &str, err: &mut dyn Write) -> io::Result<u8> {
    writeln!(err, "error: {problem}\nhelp: run `ice help`")?;
    Ok(USAGE)
}

/// What stands after `ice check` or `ice fmt`.
#[derive(Default)]
struct Options<'a> {
    /// The files and folders. `ice check` takes at most one file.
    paths: Vec<&'a OsStr>,
    /// `--check`, which only `ice fmt` takes.
    check: bool,
    json: bool,
    quiet: bool,
}

/// Reads the options of `ice check`, or of `ice fmt` if `formats` is set, or says what is wrong with them.
fn options(args: &[OsString], formats: bool) -> Result<Options<'_>, String> {
    let mut options = Options::default();
    for arg in args {
        match arg.to_string_lossy().as_ref() {
            "--json" => options.json = true,
            "--quiet" => options.quiet = true,
            // `check` and `fmt` run no other commands, so there is nothing more to show.
            "--verbose" => {}
            "--check" if formats => options.check = true,
            option if option.starts_with('-') => return Err(format!("unknown option `{option}`")),
            _ if formats || options.paths.is_empty() => options.paths.push(arg),
            _ => return Err("`ice check` takes at most one file".to_string()),
        }
    }
    Ok(options)
}

fn check(
    args: &[OsString],
    surroundings: &Surroundings,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let options = match options(args, false) {
        Ok(options) => options,
        Err(problem) => return usage(&problem, err),
    };
    let folder = || Start::Folder(surroundings.folder.clone());
    let start = options.paths.first().map_or_else(folder, |file| Start::File(file.into()));
    let checked = ice_driver::check(&Disk, &start, surroundings.threads);
    let format = format(options.json, surroundings);
    ice_base::render(&checked.diagnostics, &checked.files, format, err)?;
    if !checked.diagnostics.is_empty() {
        return Ok(ERRORS);
    }
    if !options.json && !options.quiet {
        writeln!(out, "ok")?;
    }
    Ok(0)
}

/// Colour is used only when the output is a terminal and `NO_COLOR` is not set.
fn format(json: bool, surroundings: &Surroundings) -> Format {
    if json {
        Format::Json
    } else if surroundings.terminal && !surroundings.no_color {
        Format::Coloured
    } else {
        Format::Plain
    }
}

/// Reads programs with a NUL byte between them, and writes what `one` says about each, again with NUL bytes between
/// them.
fn for_programs(
    input: &mut dyn Read,
    out: &mut dyn Write,
    one: fn(&[u8]) -> String,
) -> io::Result<u8> {
    let mut programs = Vec::new();
    input.read_to_end(&mut programs)?;
    let results = on_big_stack(move || {
        programs.split(|&byte| byte == 0).map(one).collect::<Vec<_>>().join("\0")
    });
    out.write_all(results.as_bytes())?;
    Ok(0)
}

/// Runs on a thread whose stack is large enough for the deepest program. See docs/as-built.md.
fn on_big_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(work);
    thread.expect("a thread can start").join().expect("the compiler does not panic")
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
        dispatched_in(&Surroundings::default(), args)
    }

    fn dispatched_in(surroundings: &Surroundings, args: &[&str]) -> (u8, String, String) {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = dispatch(&args, surroundings, &mut io::empty(), &mut out, &mut err)
            .expect("writing to memory works");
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
        assert_eq!(
            run(&[], &Surroundings::default(), &mut io::empty(), &mut out, &mut Closed),
            ExitCode::SUCCESS
        );
        assert_eq!(out, HELP.as_bytes());
    }

    #[test]
    fn a_closed_output_is_reported_as_failure() {
        assert!(Closed.flush().is_ok());
        for command in ["help", "version", "melt", "dump-tree", "fmt-programs", "fmt"] {
            let args = [command.into()];
            let nowhere = Surroundings::default();
            assert_eq!(
                run(&args, &nowhere, &mut Closed, &mut Closed, &mut Closed),
                ExitCode::from(OUTPUT_FAILED)
            );
        }
    }

    #[test]
    fn trees_are_dumped_with_their_errors() {
        let args = ["dump-tree".into()];
        let nowhere = Surroundings::default();
        let mut out = Vec::new();
        let mut input = &b"use a\0use\0\xFF\0"[..];
        assert_eq!(run(&args, &nowhere, &mut input, &mut out, &mut Closed), ExitCode::SUCCESS);
        assert_eq!(
            String::from_utf8(out).expect("output is UTF-8"),
            "\n(use a)\n\0E0101\n(error)\n\0E0007\n\0\n"
        );
        assert_eq!(
            run(&args, &nowhere, &mut &b""[..], &mut Closed, &mut Closed),
            ExitCode::from(OUTPUT_FAILED)
        );
    }

    /// A folder with one file, deleted at the end.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str, text: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("ice-cli-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&folder).expect("the folder can be made");
            std::fs::write(folder.join("a.icy"), text).expect("the file can be written");
            Self(folder)
        }

        fn file(&self) -> String {
            self.0.join("a.icy").display().to_string()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_good_file_is_ok() {
        let good = Scratch::new("good", "fn f() { }\n");
        let file = good.file();
        let ok = (0, "ok\n".to_string(), String::new());
        assert_eq!(dispatched(&["check", &file]), ok);
        assert_eq!(dispatched(&["check", "--verbose", &file]), ok);
        let silent = (0, String::new(), String::new());
        assert_eq!(dispatched(&["check", &file, "--quiet"]), silent);
        assert_eq!(dispatched(&["check", &file, "--json"]), silent);
    }

    #[test]
    fn errors_are_written_in_the_chosen_form() {
        let bad = Scratch::new("bad", "fn f() { a b }\n");
        let file = bad.file();
        let shown = |terminal, no_color, json: &[&str]| {
            let surroundings = Surroundings { terminal, no_color, ..Surroundings::default() };
            let mut args = vec!["check", &file, "--quiet"];
            args.extend(json);
            let (code, out, err) = dispatched_in(&surroundings, &args);
            assert_eq!((code, out.as_str()), (ERRORS, ""));
            err
        };
        let plain = shown(false, false, &[]);
        assert!(plain.starts_with("error[E0101]: "), "{plain}");
        assert!(shown(true, false, &[]).starts_with("\x1b[1;31merror"));
        assert_eq!(shown(true, true, &[]), plain);
        assert_eq!(shown(false, true, &[]), plain);
        assert!(shown(true, false, &["--json"]).starts_with(r#"{"code":"E0101","#));
    }

    #[test]
    fn wrong_options_are_a_usage_error() {
        for (args, problem) in [
            (&["check", "--fast"][..], "unknown option `--fast`"),
            (&["check", "--check"], "unknown option `--check`"),
            (&["check", "-"], "unknown option `-`"),
            (&["check", "a.icy", "b.icy"], "`ice check` takes at most one file"),
        ] {
            let message = format!("error: {problem}\nhelp: run `ice help`\n");
            assert_eq!(dispatched(args), (USAGE, String::new(), message));
        }
    }

    #[test]
    fn output_that_cannot_be_written_is_a_failure() {
        let good = Scratch::new("closed-good", "");
        let bad = Scratch::new("closed-bad", "x");
        for file in [good.file(), bad.file(), "--x".to_string()] {
            let args = ["check".into(), file.into()];
            let nowhere = Surroundings::default();
            assert_eq!(
                run(&args, &nowhere, &mut Closed, &mut Closed, &mut Closed),
                ExitCode::from(OUTPUT_FAILED)
            );
        }
    }
}
