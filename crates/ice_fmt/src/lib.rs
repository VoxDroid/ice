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
    let text = printer::print(&builder::build(files, file, &tree));
    check::same_program(files, file, &tree, &text).map(|()| text)
}

#[cfg(test)]
mod tests;
