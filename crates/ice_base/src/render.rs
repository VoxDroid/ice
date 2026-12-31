//! Writes messages for people and for tools. The format is in `docs/implementation/reference.md` section 3.

use std::fmt::Write as _;
use std::io::{self, Write};

use crate::{Diagnostic, File, FileTable, Label, Level, Position, Span};

/// How many messages people see in one run.
const MAX_SHOWN: usize = 50;

const RED: &str = "\x1b[1;31m";
const YELLOW: &str = "\x1b[1;33m";
const CYAN: &str = "\x1b[1;36m";
const BLUE: &str = "\x1b[34m";
const RESET: &str = "\x1b[0m";

/// Who the messages are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// People, without colours.
    Plain,
    /// People, in a terminal.
    Coloured,
    /// Tools: one JSON object on each line.
    Json,
}

/// Writes messages in the order given.
///
/// # Errors
///
/// If `out` cannot be written.
pub fn render(
    diagnostics: &[Diagnostic],
    files: &FileTable,
    format: Format,
    out: &mut dyn Write,
) -> io::Result<()> {
    let text = if format == Format::Json {
        diagnostics.iter().map(|diagnostic| json(diagnostic, files) + "\n").collect()
    } else {
        for_people(diagnostics, files, format == Format::Coloured)
    };
    out.write_all(text.as_bytes())
}

fn for_people(diagnostics: &[Diagnostic], files: &FileTable, coloured: bool) -> String {
    let shown = diagnostics.iter().take(MAX_SHOWN);
    let mut parts: Vec<String> = shown
        .map(|diagnostic| Painter { files, coloured, out: String::new() }.message(diagnostic))
        .collect();
    let hidden = diagnostics.len().saturating_sub(MAX_SHOWN);
    if hidden > 0 {
        parts.push(format!("and {hidden} more\n"));
    }
    parts.join("\n")
}

/// Marks under one line of code.
struct Mark<'a> {
    line: u32,
    /// The first and last column that is marked, not including `end`.
    start: usize,
    end: usize,
    main: bool,
    message: &'a str,
}

struct Painter<'a> {
    files: &'a FileTable,
    coloured: bool,
    out: String,
}

impl Painter<'_> {
    fn message(mut self, diagnostic: &Diagnostic) -> String {
        let (word, colour) = match diagnostic.code.level() {
            Level::Error => ("error", RED),
            Level::Warning => ("warning", YELLOW),
        };
        self.paint(colour, word);
        let _ =
            writeln!(self.out, "[{}]: {}", diagnostic.code.number(), visible(&diagnostic.message));
        if let Some(place) = &diagnostic.place {
            let labels = diagnostic.labels.iter().map(|label| (label, false));
            let mut rest: Vec<(&Label, bool)> =
                std::iter::once((place, true)).chain(labels).collect();
            while let Some(&(first, _)) = rest.first() {
                let (here, elsewhere) =
                    rest.into_iter().partition(|(label, _)| label.span.file == first.span.file);
                self.block(first.span, here, colour);
                rest = elsewhere;
            }
        }
        if let Some(help) = &diagnostic.help {
            self.paint(CYAN, "help");
            let _ = writeln!(self.out, ": {}", visible(help));
        }
        self.out
    }

    /// Shows the lines of one file. `first` is the place that `-->` names.
    fn block(&mut self, first: Span, labels: Vec<(&Label, bool)>, colour: &str) {
        let file = self.files.get(first.file);
        let mut marks: Vec<Mark> =
            labels.into_iter().flat_map(|(label, main)| marks(file, label, main)).collect();
        marks.sort_by_key(|mark| (mark.line, mark.start, mark.end));
        let widest = marks.iter().map(|mark| mark.line).max().unwrap_or(1).to_string().len();
        let Position { line, column } = file.position(first.start);

        self.out.push_str(&" ".repeat(widest + 1));
        self.paint(BLUE, "-->");
        let _ = writeln!(self.out, " {}:{line}:{column}", visible(file.path()));
        self.gutter(widest, "", "");
        let mut last = None;
        for mark in marks {
            if last.is_some_and(|last| last + 1 < mark.line) {
                self.out.push_str("...\n");
            }
            if last != Some(mark.line) {
                self.gutter(widest, &mark.line.to_string(), &shown_code(file.line(mark.line)));
                last = Some(mark.line);
            }
            let code = file.line(mark.line);
            let before = shown_width(code, 0, mark.start);
            let width = shown_width(code, mark.start, mark.end).max(1);
            let (sign, sign_colour) = if mark.main { ("^", colour) } else { ("-", BLUE) };
            self.gutter_start(widest, "");
            self.out.push_str(&" ".repeat(before + 1));
            self.paint(sign_colour, &sign.repeat(width));
            if !mark.message.is_empty() {
                let _ = write!(self.out, " {}", visible(mark.message));
            }
            self.out.push('\n');
        }
        self.gutter(widest, "", "");
    }

    /// A whole line with a number and code. Either may be empty.
    fn gutter(&mut self, widest: usize, number: &str, code: &str) {
        self.gutter_start(widest, number);
        if !code.is_empty() {
            let _ = write!(self.out, " {code}");
        }
        self.out.push('\n');
    }

    fn gutter_start(&mut self, widest: usize, number: &str) {
        self.out.push_str(&" ".repeat(widest + 1 - number.len()));
        if !number.is_empty() {
            self.paint(BLUE, number);
        }
        self.out.push(' ');
        self.paint(BLUE, "|");
    }

    fn paint(&mut self, colour: &str, text: &str) {
        if self.coloured {
            let _ = write!(self.out, "{colour}{text}{RESET}");
        } else {
            self.out.push_str(text);
        }
    }
}

/// One mark for a place in one line, two for a place over several lines.
fn marks<'a>(file: &File, label: &'a Label, main: bool) -> Vec<Mark<'a>> {
    let Span { start, end, .. } = label.span;
    // A place that ends with a line break does not reach into the next line.
    let ends_line = end > start && file.text().as_bytes().get(end as usize - 1) == Some(&b'\n');
    let (start, end) = (file.position(start), file.position(end - u32::from(ends_line)));
    let mark = |line, start, end, message| Mark { line, start, end, main, message };
    let (from, to) = (start.column as usize - 1, end.column as usize - 1);
    if start.line == end.line {
        return vec![mark(start.line, from, to, label.message.as_str())];
    }
    let first_end = file.line(start.line).chars().count();
    vec![mark(start.line, from, first_end, ""), mark(end.line, 0, to, label.message.as_str())]
}

/// A line of code as it is shown: tabs become spaces, and nothing in it can control the terminal.
fn shown_code(line: &str) -> String {
    let show = |char: char| match char {
        '\t' => "    ".to_string(),
        _ if is_hidden(char) => char::REPLACEMENT_CHARACTER.to_string(),
        _ => char.to_string(),
    };
    line.chars().map(show).collect()
}

/// How many columns of [`shown_code`] the characters from `start` to `end` take.
fn shown_width(line: &str, start: usize, end: usize) -> usize {
    let characters = line.chars().take(end).skip(start);
    characters.map(|char| if char == '\t' { 4 } else { 1 }).sum()
}

/// Whether a character has no picture of its own and may change how the text around it is shown: control
/// characters, zero-width characters, and marks for the direction of text.
fn is_hidden(char: char) -> bool {
    const RANGES: &[(char, char)] = &[
        ('\u{AD}', '\u{AD}'),
        ('\u{34F}', '\u{34F}'),
        ('\u{61C}', '\u{61C}'),
        ('\u{115F}', '\u{1160}'),
        ('\u{17B4}', '\u{17B5}'),
        ('\u{180B}', '\u{180F}'),
        ('\u{200B}', '\u{200F}'),
        ('\u{2028}', '\u{202E}'),
        ('\u{2060}', '\u{206F}'),
        ('\u{3164}', '\u{3164}'),
        ('\u{FE00}', '\u{FE0F}'),
        ('\u{FEFF}', '\u{FEFF}'),
        ('\u{FFA0}', '\u{FFA0}'),
        ('\u{FFF9}', '\u{FFFB}'),
        ('\u{110BD}', '\u{110BD}'),
        ('\u{110CD}', '\u{110CD}'),
        ('\u{13430}', '\u{1343F}'),
        ('\u{1BCA0}', '\u{1BCA3}'),
        ('\u{1D173}', '\u{1D17A}'),
        ('\u{0E0000}', '\u{0E0FFF}'),
    ];
    char.is_control() || RANGES.iter().any(|&(first, last)| (first..=last).contains(&char))
}

/// Text of a message, with characters that cannot be seen written as `\u{...}`.
fn visible(text: &str) -> String {
    let show = |char: char| {
        // Spaces that look like the normal one are shown too, or nobody could find them.
        let unseen = is_hidden(char) || (char.is_whitespace() && char != ' ');
        if unseen { char.escape_unicode().to_string() } else { char.to_string() }
    };
    text.chars().map(show).collect()
}

fn json(diagnostic: &Diagnostic, files: &FileTable) -> String {
    let level = match diagnostic.code.level() {
        Level::Error => "error",
        Level::Warning => "warning",
    };
    let place = diagnostic.place.as_ref().map(|label| label.span);
    let (file, start) = json_place(place, files);
    let end = place.map(|span| files.get(span.file).position(span.end));
    let (end_line, end_column) = json_position(end);
    let labels: Vec<String> = diagnostic
        .labels
        .iter()
        .map(|label| {
            let (file, (line, column)) = json_place(Some(label.span), files);
            let message = json_text(&visible(&label.message));
            format!(r#"{{"message":{message},"file":{file},"line":{line},"column":{column}}}"#)
        })
        .collect();
    let help =
        diagnostic.help.as_deref().map_or("null".to_string(), |help| json_text(&visible(help)));
    format!(
        r#"{{"code":"{}","level":"{level}","message":{},"file":{file},"line":{},"column":{},"end_line":{end_line},"end_column":{end_column},"labels":[{}],"help":{help}}}"#,
        diagnostic.code.number(),
        json_text(&visible(&diagnostic.message)),
        start.0,
        start.1,
        labels.join(","),
    )
}

/// The file, and the line and column of the start.
fn json_place(place: Option<Span>, files: &FileTable) -> (String, (String, String)) {
    let file = place.map(|span| files.get(span.file));
    let name = file.map_or("null".to_string(), |file| json_text(file.path()));
    let start = place.map(|span| files.get(span.file).position(span.start));
    (name, json_position(start))
}

fn json_position(position: Option<Position>) -> (String, String) {
    position.map_or(("null".to_string(), "null".to_string()), |position| {
        (position.line.to_string(), position.column.to_string())
    })
}

fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for char in text.chars() {
        match char {
            '"' | '\\' => out.extend(['\\', char]),
            // The value stays the same, but it cannot control a terminal. Large characters take two units.
            _ if is_hidden(char) => {
                for unit in char.encode_utf16(&mut [0; 2]) {
                    let _ = write!(out, "\\u{unit:04x}");
                }
            }
            _ => out.push(char),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests;
