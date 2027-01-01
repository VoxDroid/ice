//! What the formatter wants to write, before it is known where the lines end.

use std::borrow::Cow;

/// A piece of the result.
pub(crate) enum Doc<'a> {
    /// A word, a name, a literal or a symbol.
    Text(Cow<'a, str>),
    /// One space.
    Space,
    /// A space, or a line break if the group around it is broken.
    Line,
    /// Nothing, or a line break if the group around it is broken.
    SoftLine,
    /// A line break.
    HardLine,
    /// A line break and an empty line.
    EmptyLine,
    /// A comment. One that is not on a line of its own stands at the end of a line.
    Comment { text: String, own_line: bool },
    /// Text that is only written if the group around it is broken.
    IfBroken(&'static str),
    /// Text that is only written if the group around it is on one line.
    IfFlat(&'static str),
    /// Indented one level if the group around it is broken.
    Nest(Vec<Doc<'a>>),
    /// The last entry of a list that may stay on the line of the call.
    LastEntry(Vec<Doc<'a>>),
    /// On one line if it fits. Otherwise all its own line breaks are made.
    Group {
        docs: Vec<Doc<'a>>,
        /// It does not stand on one line, whatever its width.
        forced: bool,
        /// Its line breaks can be left out even if its last entry has some.
        hugs: bool,
    },
}
