//! Runs the stages of the compiler. It prints nothing and does not end the process.

mod files;
mod project;

use std::path::{MAIN_SEPARATOR, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ice_base::{Diagnostic, FileId, FileTable, Sink};

pub use files::{Disk, Entry, FileSystem, Memory};
use project::{Source, cannot_read, sources};

/// The stack of a thread that parses. See `docs/as-built.md`.
const STACK: usize = 8 * 1024 * 1024;

/// What to check.
#[derive(Clone, Debug)]
pub enum Start {
    /// The project that holds this folder. The path must be absolute, so that its parents are known.
    Folder(PathBuf),
    /// One file, without a project.
    File(PathBuf),
}

/// The result of a check.
#[derive(Debug)]
pub struct Checked {
    /// The files that were read.
    pub files: FileTable,
    /// What is wrong, in order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Checks the syntax of a project or of one file, with at most `threads` threads. The result does not
/// depend on that number.
#[must_use]
pub fn check(system: &dyn FileSystem, start: &Start, threads: usize) -> Checked {
    let mut files = FileTable::default();
    let mut sink = Sink::default();
    let sources = match start {
        Start::Folder(folder) => sources(system, folder, &mut sink),
        Start::File(path) => {
            let name = path.to_string_lossy().replace(MAIN_SEPARATOR, "/");
            vec![Source { name, path: path.clone() }]
        }
    };
    let ids: Vec<FileId> =
        sources.iter().filter_map(|source| load(system, source, &mut files, &mut sink)).collect();
    for diagnostic in parse_all(&files, &ids, threads) {
        sink.push(diagnostic);
    }
    Checked { files, diagnostics: sink.finish() }
}

/// Reads one file into the table, or reports why that cannot be done.
fn load(
    system: &dyn FileSystem,
    source: &Source,
    files: &mut FileTable,
    sink: &mut Sink,
) -> Option<FileId> {
    let added = match system.read(&source.path) {
        Ok(bytes) => files
            .add(&source.name, bytes)
            .map_err(|error| Diagnostic::bad_file(&source.name, error)),
        Err(error) => Err(cannot_read(&source.name, &error)),
    };
    added.map_err(|diagnostic| sink.push(diagnostic)).ok()
}

/// How many threads to start: at least one for files, and never more than files.
fn workers(threads: usize, files: usize) -> usize {
    threads.max(1).min(files)
}

/// Parses files in parallel.
fn parse_all(files: &FileTable, ids: &[FileId], threads: usize) -> Vec<Diagnostic> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut sink = Sink::default();
        while let Some(&id) = ids.get(next.fetch_add(1, Ordering::Relaxed)) {
            ice_syntax::parse(files, id, &mut sink);
        }
        sink.finish()
    };
    thread::scope(|scope| {
        let start = |_| {
            let thread = thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work);
            thread.expect("a thread can start")
        };
        let started: Vec<_> = (0..workers(threads, ids.len())).map(start).collect();
        let results = started.into_iter().map(|thread| thread.join());
        results.flat_map(|found| found.expect("the parser does not panic")).collect()
    })
}

#[cfg(test)]
mod tests;
