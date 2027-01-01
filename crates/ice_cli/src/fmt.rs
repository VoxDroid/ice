//! `ice fmt`: reads the files, and writes those that change. The layout is made by `ice_fmt`, and the files are found
//! by `ice_driver`.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use ice_base::{Code, Diagnostic, FileTable, Sink};
use ice_driver::{Disk, FileSystem, Source, cannot_read, named, project_sources};
use ice_fmt::Failure;

use crate::{ERRORS, Surroundings, format, on_big_stack, options, usage};

/// Exit code for a mistake in the compiler.
const BUG: u8 = 70;
const BYTE_ORDER_MARK: &[u8] = "\u{FEFF}".as_bytes();

/// What happened to all files.
#[derive(Default)]
struct Outcome {
    files: FileTable,
    diagnostics: Sink,
    /// The names of the files that are, or would be, laid out differently.
    changed: Vec<String>,
    /// Mistakes of the formatter.
    bugs: Vec<String>,
}

impl Outcome {
    fn fail(&mut self, failure: Failure) {
        match failure {
            Failure::Errors(errors) => {
                errors.into_iter().for_each(|error| self.diagnostics.push(error));
            }
            Failure::Bug(message) => self.bugs.push(message),
        }
    }
}

pub(crate) fn run(
    args: &[OsString],
    surroundings: &Surroundings,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let options = match options(args, true) {
        Ok(options) => options,
        Err(problem) => return usage(&problem, err),
    };
    let paths: Vec<PathBuf> = options.paths.iter().map(PathBuf::from).collect();
    let folder = surroundings.folder.clone();
    let check = options.check;
    let outcome = on_big_stack(move || format_all(&paths, &folder, check));
    // Only errors with `--quiet`, and only messages with `--json`.
    let names = check && !options.json && !options.quiet;
    tell(outcome, check, names, format(options.json, surroundings), out, err)
}

/// Prints what happened, and returns the exit code.
fn tell(
    outcome: Outcome,
    check: bool,
    names: bool,
    format: ice_base::Format,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<u8> {
    let diagnostics = outcome.diagnostics.finish();
    ice_base::render(&diagnostics, &outcome.files, format, err)?;
    for bug in &outcome.bugs {
        writeln!(err, "compiler bug: {bug}\nhelp: please report it, with the file that shows it")?;
    }
    if names {
        for name in &outcome.changed {
            writeln!(out, "{name}")?;
        }
    }
    Ok(if !outcome.bugs.is_empty() {
        BUG
    } else if !diagnostics.is_empty() || (check && !outcome.changed.is_empty()) {
        ERRORS
    } else {
        0
    })
}

/// Lays out the named files and folders, or the project of `folder` if nothing is named.
fn format_all(paths: &[PathBuf], folder: &Path, check: bool) -> Outcome {
    let mut outcome = Outcome::default();
    let sources: Vec<Source> = if paths.is_empty() {
        project_sources(&Disk, folder, "fmt", &mut outcome.diagnostics)
    } else {
        paths.iter().flat_map(|path| named(&Disk, path, &mut outcome.diagnostics)).collect()
    };
    for source in sources {
        match lay_out(&source, check, &mut outcome.files) {
            Ok(true) => outcome.changed.push(source.name),
            Ok(false) => {}
            Err(failure) => outcome.fail(failure),
        }
    }
    outcome
}

/// Lays out one file. Says whether it is, or would be, different.
fn lay_out(source: &Source, check: bool, files: &mut FileTable) -> Result<bool, Failure> {
    let Source { name, path } = source;
    let one = |diagnostic| Failure::Errors(vec![diagnostic]);
    let bytes = Disk.read(path).map_err(|error| one(cannot_read(name, &error)))?;
    let marked = bytes.starts_with(BYTE_ORDER_MARK);
    let file = files.add(name, bytes.clone());
    let file = file.map_err(|error| one(Diagnostic::bad_file(name, error)))?;
    // The formatter changes only the layout, so a byte order mark stays.
    let mark = if marked { BYTE_ORDER_MARK } else { &[] };
    let result = [mark, ice_fmt::format(files, file)?.as_bytes()].concat();
    let changed = result != bytes;
    if changed && !check {
        replace(path, &result).map_err(|error| one(cannot_write(name, &error)))?;
    }
    Ok(changed)
}

fn cannot_write(name: &str, error: &io::Error) -> Diagnostic {
    let message = format!("cannot write `{name}`: {error}");
    Diagnostic { place: None, code: Code::E0702, message, labels: Vec::new(), help: None }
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

fn temporary_name(target: &Path) -> PathBuf {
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
