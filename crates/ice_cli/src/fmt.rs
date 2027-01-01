//! `ice fmt`: reads the files, and writes those that change. The layout is made by `ice_fmt`.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use ice_base::{Code, Diagnostic, FileTable, Format, render};
use ice_fmt::Failure;

use crate::{USAGE, on_big_stack};

/// Exit code if a file has an error, or would change with `--check`.
const FAILED: u8 = 1;
/// Exit code for a mistake in the compiler.
const BUG: u8 = 70;
const BYTE_ORDER_MARK: &[u8] = "\u{FEFF}".as_bytes();

/// What happened to one file.
struct Report {
    name: String,
    files: FileTable,
    /// Whether the file is, or would be, laid out differently.
    changed: Result<bool, Failure>,
}

pub(crate) fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    let (options, paths): (Vec<&String>, Vec<&String>) =
        args.iter().partition(|arg| arg.starts_with('-'));
    if let Some(unknown) = options.iter().find(|&&option| option != "--check") {
        writeln!(err, "error: unknown option `{unknown}`\nhelp: run `ice help`")?;
        return Ok(USAGE);
    }
    if paths.is_empty() {
        writeln!(err, "error: no file is named\nhelp: run `ice fmt PATHS`")?;
        return Ok(USAGE);
    }
    let check = !options.is_empty();
    let mut code = 0;
    for path in paths {
        let path = path.clone();
        let report = on_big_stack(move || format_file(&path, check));
        code = code.max(tell(report, check, out, err)?);
    }
    Ok(code)
}

/// Prints what happened to a file, and returns its exit code.
fn tell(report: Report, check: bool, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<u8> {
    match report.changed {
        Ok(true) if check => writeln!(out, "{}", report.name).map(|()| FAILED),
        Ok(_) => Ok(0),
        Err(Failure::Errors(errors)) => {
            render(&errors, &report.files, Format::Plain, err).map(|()| FAILED)
        }
        Err(Failure::Bug(message)) => {
            let request = "help: please report it, with the file that shows it";
            writeln!(err, "compiler bug: {message}\n{request}").map(|()| BUG)
        }
    }
}

fn format_file(path: &str, check: bool) -> Report {
    let name = path.replace('\\', "/");
    let mut files = FileTable::default();
    let changed = lay_out(Path::new(path), &name, check, &mut files);
    Report { name, files, changed }
}

fn lay_out(path: &Path, name: &str, check: bool, files: &mut FileTable) -> Result<bool, Failure> {
    let bytes = fs::read(path).map_err(|error| system(Code::E0701, "read", name, &error))?;
    let marked = bytes.starts_with(BYTE_ORDER_MARK);
    let file = files.add(name, bytes.clone());
    let file = file.map_err(|error| Failure::Errors(vec![Diagnostic::bad_file(name, error)]))?;
    // The formatter changes only the layout, so a byte order mark stays.
    let mark = if marked { BYTE_ORDER_MARK } else { &[] };
    let result = [mark, ice_fmt::format(files, file)?.as_bytes()].concat();
    let changed = result != bytes;
    if changed && !check {
        replace(path, &result).map_err(|error| system(Code::E0702, "write", name, &error))?;
    }
    Ok(changed)
}

fn system(code: Code, action: &str, name: &str, error: &io::Error) -> Failure {
    let message = format!("cannot {action} `{name}`: {error}");
    let diagnostic = Diagnostic { place: None, code, message, labels: Vec::new(), help: None };
    Failure::Errors(vec![diagnostic])
}

/// Writes a file so that a crash cannot destroy it: to another file in the same folder, which then takes its name.
/// A link stays a link, and the new file has the permissions of the old one.
fn replace(path: &Path, content: &[u8]) -> io::Result<()> {
    let target = fs::canonicalize(path)?;
    let temporary = temporary_name(&target);
    let mut file = fs::File::options().write(true).create_new(true).open(&temporary)?;
    let written = file
        .write_all(content)
        .and_then(|()| fs::metadata(&target))
        .and_then(|old| file.set_permissions(old.permissions()))
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            drop(file);
            fs::rename(&temporary, &target)
        });
    written.inspect_err(|_| {
        // The first error is the one to report.
        _ = fs::remove_file(&temporary);
    })
}

fn temporary_name(target: &Path) -> std::path::PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    target.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

/// What `ice fmt` makes of one program, for `tools/compare_format.py`: `ok` and the text, or `error` and why.
pub(crate) fn program(program: &[u8]) -> String {
    let mut files = FileTable::default();
    let file = files.add("program.icy", program.to_vec()).expect("the programs are small text");
    match ice_fmt::format(&files, file) {
        Ok(text) => format!("ok\n{text}"),
        Err(failure) => format!("error\n{failure:?}"),
    }
}

#[cfg(test)]
mod tests;
