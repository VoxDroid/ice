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
    Comment {
        text: String,
        own_line: bool,
    },
    /// Text that is only written if the group around it is broken.
    IfBroken(&'static str),
    /// Text that is only written if the group around it is on one line.
    IfFlat(&'static str),
    /// Indented one level if the group around it is broken.
    Nest(Vec<Doc<'a>>),
    /// An empty line, but only if the group around it is broken.
    Blank,
    /// What follows the opening bracket of braces or a list, up to the closing one. A line that starts inside has the
    /// indentation of the line of the opening bracket, plus the levels inside.
    Bracket(Vec<Doc<'a>>),
    /// The same for brackets around one thing, which have no line breaks of their own.
    Aligned(Vec<Doc<'a>>),
    /// Where an `if`, `while`, `for` or `match` starts. The line on which it stands gives the indentation of its
    /// blocks, until [`Doc::HeadEnd`].
    Head,
    HeadEnd,
    /// [`Doc::Bracket`] for the braces of such a block.
    Headed(Vec<Doc<'a>>),
    /// What stands before the `{` of such a block. It has to fit for a closure around it to stay on the line of its
    /// call.
    Condition(Vec<Doc<'a>>),
    /// Where the content starts of a closure, or of a list that is the last argument. The number names it.
    Body(usize, Vec<Doc<'a>>),
    /// A value after `=`, `+=` and the like. It starts on the next line if nothing else makes its first line fit.
    Assigned(Vec<Doc<'a>>),
    /// On one line if it fits. Otherwise all its own line breaks are made.
    Group {
        docs: Vec<Doc<'a>>,
        /// It does not stand on one line, whatever its width.
        forced: bool,
        /// It ends with the closure or list of this number on the line of a call. It fits if everything before the
        /// content of that fits, and its own line breaks are then left out.
        tail: Option<usize>,
    },
}
