//! Messages about the user's program, and putting them in order.

use crate::file::MAX_FILE_SIZE;
use crate::{Code, FileError, Span};

/// A place that helps to understand a message.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label {
    /// The place.
    pub span: Span,
    /// What is there, such as `moved here`.
    pub message: String,
}

/// One error or warning.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    /// The main place, if there is one. Its message may be empty.
    pub place: Option<Label>,
    /// Which error or warning this is.
    pub code: Code,
    /// What is wrong.
    pub message: String,
    /// Other places.
    pub labels: Vec<Label>,
    /// What to do about it.
    pub help: Option<String>,
}

/// Collects messages in any order.
#[derive(Debug, Default)]
pub struct Sink {
    diagnostics: Vec<Diagnostic>,
}

impl Diagnostic {
    /// The message for a file that cannot be used.
    #[must_use]
    pub fn bad_file(path: &str, error: FileError) -> Self {
        let (code, problem) = match error {
            FileError::NotUtf8 => (Code::E0007, "is not valid UTF-8".to_string()),
            FileError::TooLarge => {
                (Code::E0009, format!("is larger than {} MiB", MAX_FILE_SIZE / 1024 / 1024))
            }
        };
        let message = format!("`{path}` {problem}");
        Self { place: None, code, message, labels: Vec::new(), help: None }
    }
}

impl Sink {
    /// Adds a message.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Sorts the messages by file and position and removes exact duplicates. So the result does not
    /// depend on the order in which they were added. Messages without a place come first.
    #[must_use]
    pub fn finish(self) -> Vec<Diagnostic> {
        let mut diagnostics = self.diagnostics;
        diagnostics.sort();
        diagnostics.dedup();
        diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FileTable;

    fn at(start: u32, code: Code, message: &str) -> Diagnostic {
        let mut files = FileTable::default();
        let file = files.add("a.icy", Vec::new()).expect("a good file");
        let span = Span { file, start, end: start };
        Diagnostic {
            place: Some(Label { span, message: String::new() }),
            code,
            message: message.to_string(),
            labels: Vec::new(),
            help: None,
        }
    }

    #[test]
    fn the_order_of_adding_does_not_matter() {
        let nowhere = Diagnostic { place: None, ..at(0, Code::E0703, "no linker") };
        let sorted = [
            nowhere,
            at(1, Code::E0201, "a"),
            at(1, Code::E0201, "b"),
            at(1, Code::W0001, "a"),
            at(2, Code::E0001, "a"),
        ];
        for turn in 0..sorted.len() {
            let mut sink = Sink::default();
            for index in 0..sorted.len() {
                sink.push(sorted[(index + turn) % sorted.len()].clone());
                sink.push(sorted[index].clone());
            }
            assert_eq!(sink.finish(), sorted);
        }
    }

    #[test]
    fn bad_files_have_a_message() {
        let text = |error| {
            let diagnostic = Diagnostic::bad_file("src/a.icy", error);
            (diagnostic.code, diagnostic.message)
        };
        let not_utf8 = "`src/a.icy` is not valid UTF-8".to_string();
        assert_eq!(text(FileError::NotUtf8), (Code::E0007, not_utf8));
        let too_large = "`src/a.icy` is larger than 16 MiB".to_string();
        assert_eq!(text(FileError::TooLarge), (Code::E0009, too_large));
    }
}
