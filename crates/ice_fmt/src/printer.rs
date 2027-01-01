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
    /// The same, but the closure or list at the end may have line breaks of its own.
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
    /// A comment ends the line. If nothing else breaks it, what follows is indented this far, and is marked if it
    /// is the rest of a statement that the comment breaks.
    after_comment: Option<(usize, bool)>,
    /// The indentation of the line that is being written.
    indent: usize,
    /// The indentation of the lines on which the open heads start.
    heads: Vec<usize>,
    space: bool,
}

impl Output {
    fn write(&mut self, text: &str) {
        let comment = self.after_comment.take().map(|(indent, _)| (indent, false));
        if let Some((indent, empty)) = self.line_break.take().or(comment) {
            self.text.push_str(if empty { "\n\n" } else { "\n" });
            self.text.extend(std::iter::repeat_n(' ', indent));
            self.column = indent;
            self.indent = indent;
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
            // Without a line break of its own here, a comment on its own line stands inside a statement.
            let inside = own_line && self.line_break.is_none() && !self.text.is_empty();
            let indent = match self.after_comment {
                Some((continued, true)) if inside => continued,
                _ => indent + if inside { INDENT } else { 0 },
            };
            self.break_line(indent, false);
            self.write(text);
            self.after_comment = Some((indent, inside));
        } else {
            self.space = false;
            self.write("  ");
            self.write(text);
            self.after_comment = Some((indent + INDENT, true));
        }
    }

    /// The indentation of what starts here. It is deeper if this is the rest of a statement that a comment breaks.
    fn continued(&self, indent: usize) -> usize {
        match self.after_comment {
            Some((continued, true)) if self.line_break.is_none() => indent.max(continued),
            _ => indent,
        }
    }

    /// The indentation of the line on which the next text would stand.
    fn next_indent(&self) -> usize {
        let comment = self.after_comment.map(|(indent, _)| (indent, false));
        self.line_break.or(comment).map_or(self.indent, |(indent, _)| indent)
    }

    /// Where the next text would start.
    fn next_column(&self) -> usize {
        let comment = self.after_comment.map(|(indent, _)| (indent, false));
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
            Doc::Blank if broken => output.break_line(indent, true),
            Doc::IfBroken(_) | Doc::IfFlat(_) | Doc::Blank => {}
            Doc::Bracket(docs) | Doc::Aligned(docs) => {
                push(&mut stack, docs, output.next_indent(), mode);
            }
            Doc::Head => output.heads.push(output.next_indent()),
            Doc::HeadEnd => {
                output.heads.pop();
            }
            Doc::Headed(docs) => {
                let head = output.heads.last().copied().unwrap_or(indent);
                push(&mut stack, docs, head, mode);
            }
            Doc::Condition(docs) => push(&mut stack, docs, indent, mode),
            Doc::Nest(docs) => {
                push(&mut stack, docs, indent + if broken { INDENT } else { 0 }, mode);
            }
            Doc::Body(_, docs) => push(&mut stack, docs, indent, mode),
            Doc::Assigned(docs) => {
                let indent = output.continued(indent);
                // A space stands before the value.
                let column = output.next_column() + 1;
                let helps = indent + INDENT < column;
                let first_line = Measure {
                    docs,
                    mode,
                    tail: None,
                    rest: [&stack, &[]],
                    indent: output.next_indent(),
                    as_printed: true,
                };
                if helps && !first_line.fits(column) {
                    output.break_line(indent + INDENT, false);
                    push(&mut stack, docs, indent + INDENT, mode);
                } else {
                    output.space = true;
                    push(&mut stack, docs, indent, mode);
                }
            }
            Doc::Group { docs, forced, tail } => {
                let indent = output.continued(indent);
                let at = (output.next_column(), output.next_indent());
                let mode = group_mode(docs, *forced, *tail, [&stack, &[]], at);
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

/// How a group is laid out that starts in this column of a line with this indentation, with `rest` after it: the last of the second part comes first,
/// and after the second part the first one.
fn group_mode(
    docs: &[Doc],
    forced: bool,
    tail: Option<usize>,
    rest: [&[Command]; 2],
    (column, indent): (usize, usize),
) -> Mode {
    let fits = |tail| {
        let mode = Mode::Flat;
        let group = Measure { docs, mode, tail, rest, indent, as_printed: false };
        !forced && group.fits(column)
    };
    if fits(None) {
        Mode::Flat
    } else if tail.is_some() && fits(tail) {
        Mode::Hug
    } else {
        Mode::Broken
    }
}

/// A question about the rest of a line.
struct Measure<'d, 'a, 'r> {
    docs: &'d [Doc<'a>],
    mode: Mode,
    /// In the content that this number names, every group counts as broken.
    tail: Option<usize>,
    rest: [&'r [Command<'d, 'a>]; 2],
    /// The indentation of the line on which the documents start.
    indent: usize,
    /// Whether each group is laid out as it would be, and not as short as it can be. Only with an empty second part of
    /// `rest`.
    as_printed: bool,
}

impl Measure<'_, '_, '_> {
    /// Whether the documents and what follows them fit into the line from this column on, up to the first place where
    /// the line can end. The content of braces or a list in them that has to be broken does not count, but the line
    /// that starts with their closing bracket does.
    fn fits(mut self, column: usize) -> bool {
        let mut room = WIDTH.saturating_sub(column);
        if column > WIDTH {
            return false;
        }
        let mut inside = Vec::new();
        push(&mut inside, self.docs, 0, self.mode);
        let mut in_rest = false;
        loop {
            let next = inside.pop().or_else(|| {
                in_rest = true;
                let part = usize::from(!self.rest[1].is_empty());
                let (last, before) = self.rest[part].split_last()?;
                self.rest[part] = before;
                Some(*last)
            });
            let Some(Command { mode, doc, .. }) = next else { return true };
            let broken = mode == Mode::Broken;
            let width = match doc {
                Doc::Text(text) => text.chars().count(),
                Doc::Space => 1,
                // An empty line of a broken list stands after one of these, so it never ends the line itself.
                Doc::Line | Doc::SoftLine if broken => return true,
                Doc::Line => 1,
                Doc::SoftLine => 0,
                // A comment can be longer than a line, so it does not count.
                Doc::HardLine | Doc::EmptyLine | Doc::Comment { .. } => return true,
                Doc::IfBroken(text) if broken => text.len(),
                Doc::IfFlat(text) if !broken => text.len(),
                Doc::IfBroken(_) | Doc::IfFlat(_) | Doc::Blank => 0,
                Doc::Head | Doc::HeadEnd => 0,
                Doc::Condition(docs) => {
                    let mode = if in_rest || self.as_printed { mode } else { Mode::Flat };
                    push(&mut inside, docs, 0, mode);
                    0
                }
                Doc::Bracket(docs) | Doc::Headed(docs)
                    if broken && !in_rest && !self.as_printed =>
                {
                    room = WIDTH.saturating_sub(self.indent);
                    // Its last document is the closing bracket, after the line break before it.
                    push(&mut inside, &docs[docs.len() - 1..], 0, mode);
                    0
                }
                Doc::Bracket(docs) | Doc::Headed(docs) | Doc::Aligned(docs) => {
                    push(&mut inside, docs, 0, mode);
                    0
                }
                Doc::Nest(docs) => {
                    push(&mut inside, docs, 0, mode);
                    0
                }
                Doc::Body(number, docs) => {
                    let mode = if self.tail == Some(*number) { Mode::Broken } else { mode };
                    push(&mut inside, docs, 0, mode);
                    0
                }
                Doc::Assigned(docs) => {
                    push(&mut inside, docs, 0, mode);
                    1
                }
                Doc::Group { docs, forced, tail } => {
                    let mode = if self.as_printed {
                        let at = (WIDTH - room, self.indent);
                        group_mode(docs, *forced, *tail, [self.rest[0], &inside], at)
                    } else if *forced || in_rest || broken {
                        Mode::Broken
                    } else {
                        Mode::Flat
                    };
                    push(&mut inside, docs, 0, mode);
                    0
                }
            };
            let Some(left) = room.checked_sub(width) else { return false };
            room = left;
        }
    }
}
