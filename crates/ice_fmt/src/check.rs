//! The safety net: the formatted text must be the same program, with the same comments.

use ice_base::{Code, Diagnostic, FileId, FileTable, MAX_FILE_SIZE, Sink};
use ice_syntax::{Token, TokenKind, Tree, dump, lex, parse};

use crate::Failure;

/// Fails if `text` is not the program of `file` in another layout.
pub(crate) fn same_program(
    files: &FileTable,
    file: FileId,
    tree: &Tree,
    text: &str,
) -> Result<(), Failure> {
    let mut results = FileTable::default();
    let path = files.get(file).path();
    let result = results.add(path, text.into());
    // Only a file that grew past the limit can be refused.
    let result = result.map_err(|_| Failure::Errors(vec![too_large(path)]))?;
    let mut sink = Sink::default();
    let parsed = parse(&results, result, &mut sink);
    let wrong = |what: &str| Failure::Bug(format!("formatting `{path}` would {what}"));
    if !sink.finish().is_empty() {
        return Err(wrong("make it wrong"));
    }
    if normalised(&dump(tree, files)) != normalised(&dump(&parsed, &results)) {
        return Err(wrong("change what it means"));
    }
    if comments(files, file) != comments(&results, result) {
        return Err(wrong("lose a comment"));
    }
    Ok(())
}

/// The result would be a file that `ice` cannot read again, so it is not written.
fn too_large(path: &str) -> Diagnostic {
    let limit = MAX_FILE_SIZE / 1024 / 1024;
    let message = format!("cannot write `{path}`: the result would be larger than {limit} MiB");
    Diagnostic { place: None, code: Code::E0702, message, labels: Vec::new(), help: None }
}

fn comments(files: &FileTable, file: FileId) -> usize {
    let is_comment =
        |token: &Token| matches!(token.kind, TokenKind::Comment | TokenKind::DocComment);
    lex(files, file, &mut Sink::default()).into_iter().filter(is_comment).count()
}

/// A dumped tree without what the formatter may change: the order of neighbouring `use` lines and of the names in
/// their braces, and braces around one name.
fn normalised(dump: &str) -> Vec<String> {
    let mut lines: Vec<String> = dump.lines().map(normalised_line).collect();
    let is_use = |line: &String| line.starts_with("(use ");
    for run in lines.chunk_by_mut(|first, second| is_use(first) && is_use(second)) {
        run.sort_unstable();
    }
    lines
}

fn normalised_line(line: &str) -> String {
    let braces = line.strip_prefix("(use ").and_then(|_| line.strip_suffix("))"));
    let Some((head, names)) = braces.and_then(|line| line.rsplit_once(" (names ")) else {
        return line.to_string();
    };
    let mut names: Vec<&str> = names.split(' ').collect();
    names.sort_unstable();
    match names[..] {
        [only] => format!("{head}.{only})"),
        _ => format!("{head} (names {}))", names.join(" ")),
    }
}
