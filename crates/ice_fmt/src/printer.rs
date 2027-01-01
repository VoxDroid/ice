//! Turns a [`Doc`] into lines. It needs time in proportion to the length of the result, because a group is only
//! measured up to the end of its line.

use crate::doc::Doc;

/// The longest line.
const WIDTH: usize = 100;
const INDENT: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The line breaks of the group are left out.
    Flat,
    /// The same, but the last entry may have line breaks of its own.
    Hug,
    Broken,
}

#[derive(Clone, Copy)]
struct Command<'d, 'a> {
    indent: usize,
    mode: Mode,
    doc: &'d Doc<'a>,
}

#[derive(Default)]
struct Output {
    text: String,
    column: usize,
    /// The line break that is still to be written: the indentation, and whether an empty line comes first.
    line_break: Option<(usize, bool)>,
    /// A comment ends the line. If nothing else breaks it, what follows is indented this far.
    after_comment: Option<usize>,
    space: bool,
}

impl Output {
    fn write(&mut self, text: &str) {
        let comment = self.after_comment.take().map(|indent| (indent, false));
        if let Some((indent, empty)) = self.line_break.take().or(comment) {
            self.text.push_str(if empty { "\n\n" } else { "\n" });
            self.text.extend(std::iter::repeat_n(' ', indent));
            self.column = indent;
        } else if self.space {
            self.text.push(' ');
            self.column += 1;
        }
        self.space = false;
        self.text.push_str(text);
        self.column += text.chars().count();
    }

    fn break_line(&mut self, indent: usize, empty: bool) {
        if !self.text.is_empty() {
            let empty = empty || self.line_break.is_some_and(|(_, empty)| empty);
            self.line_break = Some((indent, empty));
            self.space = false;
        }
    }

    fn comment(&mut self, text: &str, own_line: bool, indent: usize) {
        // A second comment cannot stand at the end of the same line.
        if own_line || self.after_comment.is_some() {
            self.break_line(indent, false);
            self.write(text);
            self.after_comment = Some(indent);
        } else {
            self.space = false;
            self.write("  ");
            self.write(text);
            self.after_comment = Some(indent + INDENT);
        }
    }

    /// Where the next text would start.
    fn next_column(&self) -> usize {
        let comment = self.after_comment.map(|indent| (indent, false));
        let next = self.line_break.or(comment);
        next.map_or(self.column + usize::from(self.space), |(indent, _)| indent)
    }
}

/// Writes a document. A result that is not empty ends with a line break.
pub(crate) fn print(docs: &[Doc]) -> String {
    let mut output = Output::default();
    let mut stack = Vec::new();
    push(&mut stack, docs, 0, Mode::Broken);
    while let Some(Command { indent, mode, doc }) = stack.pop() {
        let broken = mode == Mode::Broken;
        match doc {
            Doc::Text(text) => output.write(text),
            Doc::Space => output.space = true,
            Doc::Line if broken => output.break_line(indent, false),
            Doc::Line => output.space = true,
            Doc::SoftLine if broken => output.break_line(indent, false),
            Doc::SoftLine => {}
            Doc::HardLine => output.break_line(indent, false),
            Doc::EmptyLine => output.break_line(indent, true),
            Doc::Comment { text, own_line } => output.comment(text, *own_line, indent),
            Doc::IfBroken(text) if broken => output.write(text),
            Doc::IfFlat(text) if !broken => output.write(text),
            Doc::IfBroken(_) | Doc::IfFlat(_) => {}
            Doc::Nest(docs) => {
                push(&mut stack, docs, indent + if broken { INDENT } else { 0 }, mode);
            }
            Doc::LastEntry(docs) => push(&mut stack, docs, indent, mode),
            Doc::Group { docs, forced, hugs } => {
                let room = WIDTH.saturating_sub(output.next_column());
                let fits = |mode| !forced && fits(docs, mode, &stack, room);
                let mode = if fits(Mode::Flat) {
                    Mode::Flat
                } else if *hugs && fits(Mode::Hug) {
                    Mode::Hug
                } else {
                    Mode::Broken
                };
                push(&mut stack, docs, indent, mode);
            }
        }
    }
    if !output.text.is_empty() {
        output.text.push('\n');
    }
    output.text
}

fn push<'d, 'a>(stack: &mut Vec<Command<'d, 'a>>, docs: &'d [Doc<'a>], indent: usize, mode: Mode) {
    stack.extend(docs.iter().rev().map(|doc| Command { indent, mode, doc }));
}

/// Whether a group and what follows it fit into the rest of the line, up to the first place where the line can end.
fn fits(docs: &[Doc], mode: Mode, rest: &[Command], mut room: usize) -> bool {
    let mut inside = Vec::new();
    push(&mut inside, docs, 0, mode);
    let mut rest = rest.iter().rev();
    let mut in_rest = false;
    loop {
        let next = inside.pop().or_else(|| {
            in_rest = true;
            rest.next().copied()
        });
        let Some(Command { mode, doc, .. }) = next else { return true };
        let broken = mode == Mode::Broken;
        let width = match doc {
            Doc::Text(text) => text.chars().count(),
            Doc::Space => 1,
            Doc::Line | Doc::SoftLine if broken => return true,
            Doc::Line => 1,
            Doc::SoftLine => 0,
            // A comment can be longer than a line, so it does not count.
            Doc::HardLine | Doc::EmptyLine | Doc::Comment { .. } => return true,
            Doc::IfBroken(text) if broken => text.len(),
            Doc::IfFlat(text) if !broken => text.len(),
            Doc::IfBroken(_) | Doc::IfFlat(_) => 0,
            Doc::Nest(docs) => {
                push(&mut inside, docs, 0, mode);
                0
            }
            // If the list stays on the line of the call, the first line ends inside the last entry.
            Doc::LastEntry(docs) => {
                let mode = if mode == Mode::Hug { Mode::Broken } else { mode };
                push(&mut inside, docs, 0, mode);
                0
            }
            Doc::Group { docs, forced, .. } => {
                let mode = if *forced || in_rest || broken { Mode::Broken } else { Mode::Flat };
                push(&mut inside, docs, 0, mode);
                0
            }
        };
        let Some(left) = room.checked_sub(width) else { return false };
        room = left;
    }
}
