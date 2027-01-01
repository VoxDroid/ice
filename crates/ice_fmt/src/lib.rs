//! The formatter. What it produces is described in `docs/spec/style.md`.
//!
//! [`builder`] walks the tree and the tokens of a file and makes a [`doc::Doc`], and [`printer`] turns that into
//! lines. [`check`] makes sure that the result is still the same program.

mod builder;
mod check;
mod doc;
mod expressions;
mod items;
mod printer;

use ice_base::{Diagnostic, FileId, FileTable, Sink};
use ice_syntax::parse;

/// Why a file has no formatted text.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// The file has mistakes.
    Errors(Vec<Diagnostic>),
    /// The formatter would have changed the program, which is a mistake in the compiler.
    Bug(String),
}

/// The text of a file as `ice fmt` writes it.
///
/// It calls itself as deep as the program is nested, and the check of the result needs up to 16 MiB of stack in an
/// unoptimised build.
///
/// # Errors
///
/// If the file has mistakes, or the result would not be the same program.
pub fn format(files: &FileTable, file: FileId) -> Result<String, Failure> {
    let mut sink = Sink::default();
    let tree = parse(files, file, &mut sink);
    let errors = sink.finish();
    if !errors.is_empty() {
        return Err(Failure::Errors(errors));
    }
    let first = printer::print(&builder::build(files, file, &tree));
    let path = files.get(file).path();
    settle(path, first, &|text| again(path, text))
        .and_then(|text| check::same_program(files, file, &tree, &text).map(|()| text))
}

/// How often a text is laid out again at most.
const ROUNDS: usize = 32;

/// Lays a text out again until it stays as it is. A block that had to be broken for its width is then one that was
/// written on several lines, which may let the lines around it be joined. So the result does not change when it is
/// formatted once more.
fn settle(
    path: &str,
    mut text: String,
    step: &dyn Fn(&str) -> Option<String>,
) -> Result<String, Failure> {
    for _ in 0..ROUNDS {
        match step(&text) {
            Some(next) if next != text => text = next,
            _ => return Ok(text),
        }
    }
    Err(Failure::Bug(format!("formatting `{path}` would never end")))
}

/// The layout of a text that the formatter has written. `None` if it cannot be read, which the check of the result
/// reports.
fn again(path: &str, text: &str) -> Option<String> {
    let mut files = FileTable::default();
    let file = files.add(path, text.into()).ok()?;
    let mut sink = Sink::default();
    let tree = parse(&files, file, &mut sink);
    sink.finish().is_empty().then(|| printer::print(&builder::build(&files, file, &tree)))
}

#[cfg(test)]
mod tests;
