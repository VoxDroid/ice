//! Makes the document of a file. The tree decides the layout, and the tokens give the text. The tokens are taken in
//! the order of the source, and before one is written, every comment before it is written. So none can get lost.

use std::borrow::Cow;

use ice_base::{FileId, FileTable, Sink, Span};
use ice_syntax::{NodeId, Token, TokenKind, Tree, lex};

use crate::doc::Doc;

pub(crate) struct Builder<'a> {
    pub(crate) tree: &'a Tree,
    pub(crate) text: &'a str,
    /// The tokens that mean something, without the `;` of line breaks.
    tokens: Vec<Token>,
    comments: Vec<Token>,
    /// The next token and the next comment.
    pub(crate) at: usize,
    comment_at: usize,
    pub(crate) docs: Vec<Doc<'a>>,
    /// How many comments have been written, without those inside braces, and how often a line had to end. The first
    /// breaks every group around it, the second only braces.
    pub(crate) written: usize,
    pub(crate) breaks: usize,
    /// How many closures and lists have been marked with [`Doc::Body`].
    bodies: usize,
    /// The one that ended last. Of nested ones this is the outer one.
    pub(crate) last_body: usize,
    /// The block that is written next after a head.
    pub(crate) headed_block: Option<NodeId>,
    /// A block of an `if` that has to be broken because another one is.
    pub(crate) broken_block: Option<NodeId>,
}

/// A group, or indented lines, that are being built.
pub(crate) struct Open<'a> {
    outer: Vec<Doc<'a>>,
    pub(crate) written: usize,
}

pub(crate) fn build<'a>(files: &'a FileTable, file: FileId, tree: &'a Tree) -> Vec<Doc<'a>> {
    // The parser has reported what is wrong with the tokens already.
    let (comments, tokens): (Vec<Token>, Vec<Token>) = lex(files, file, &mut Sink::default())
        .into_iter()
        .filter(|token| !matches!(token.kind, TokenKind::Space | TokenKind::Newline))
        .filter(|token| token.span.start < token.span.end)
        .partition(|token| matches!(token.kind, TokenKind::Comment | TokenKind::DocComment));
    let mut builder = Builder {
        tree,
        text: files.get(file).text(),
        tokens,
        comments,
        at: 0,
        comment_at: 0,
        docs: Vec::new(),
        written: 0,
        breaks: 0,
        bodies: 0,
        last_body: 0,
        headed_block: None,
        broken_block: None,
    };
    builder.file();
    builder.docs
}

impl<'a> Builder<'a> {
    pub(crate) fn push(&mut self, doc: Doc<'a>) {
        self.breaks += usize::from(matches!(doc, Doc::HardLine | Doc::EmptyLine));
        self.docs.push(doc);
    }

    pub(crate) fn space(&mut self) {
        self.push(Doc::Space);
    }

    pub(crate) fn add_text(&mut self, text: &'static str) {
        self.push(Doc::Text(Cow::Borrowed(text)));
    }

    /// The kind of the token that is some places after the next one.
    pub(crate) fn kind_after(&self, count: usize) -> Option<TokenKind> {
        self.tokens.get(self.at + count).map(|token| token.kind)
    }

    pub(crate) fn next_is(&self, kind: TokenKind) -> bool {
        self.kind_after(0) == Some(kind)
    }

    /// The kind of the token that was read last.
    pub(crate) fn last_kind(&self) -> Option<TokenKind> {
        self.at.checked_sub(1).map(|at| self.tokens[at].kind)
    }

    /// Where the next token starts.
    pub(crate) fn next_start(&self) -> usize {
        self.start_of(0)
    }

    /// Where the token that is some places after the next one starts.
    pub(crate) fn start_of(&self, count: usize) -> usize {
        let token = self.tokens.get(self.at + count);
        token.map_or(self.text.len(), |token| token.span.start as usize)
    }

    /// Writes the next token, after all comments before it.
    pub(crate) fn write(&mut self) {
        self.comments_before_next();
        let span = self.tokens[self.at].span;
        self.push(Doc::Text(Cow::Borrowed(self.slice(span))));
        self.at += 1;
    }

    /// Writes several tokens that stand together.
    pub(crate) fn write_all(&mut self, count: usize) {
        for _ in 0..count {
            self.write();
        }
    }

    /// Writes a word and a space.
    pub(crate) fn word(&mut self) {
        self.write();
        self.space();
    }

    /// Leaves out the next token. The comments before it are written later.
    pub(crate) fn skip(&mut self) {
        self.at += 1;
    }

    /// Leaves out what separates entries.
    pub(crate) fn skip_separators(&mut self) {
        while self.next_is(TokenKind::Comma) || self.next_is(TokenKind::Semicolon) {
            self.skip();
        }
    }

    pub(crate) fn slice(&self, span: Span) -> &'a str {
        &self.text[span.start as usize..span.end as usize]
    }

    /// Whether there is an empty line before this place.
    pub(crate) fn is_after_empty_line(&self, at: usize) -> bool {
        let before = &self.text[..at];
        before[before.trim_end().len()..].matches('\n').count() > 1
    }

    /// Whether something in the source stands on a line of its own.
    fn is_alone(&self, at: usize) -> bool {
        let before = self.text[..at].trim_end_matches([' ', '\t', '\r']);
        before.is_empty() || before.ends_with('\n')
    }

    /// The next comment, if it stands before the next token.
    fn comment_before_next(&self) -> Option<Span> {
        let span = self.comments.get(self.comment_at)?.span;
        ((span.start as usize) < self.next_start()).then_some(span)
    }

    fn comment(&mut self, span: Span) {
        let own_line = self.is_alone(span.start as usize);
        let text = comment_text(self.slice(span));
        self.push(Doc::Comment { text, own_line });
        self.comment_at += 1;
        self.written += 1;
    }

    pub(crate) fn comments_before_next(&mut self) {
        while let Some(span) = self.comment_before_next() {
            self.comment(span);
        }
    }

    /// Writes the comment that stands at the end of the line of what was written last.
    pub(crate) fn trailing_comment(&mut self) {
        while let Some(span) = self.comment_before_next() {
            if self.is_alone(span.start as usize) {
                break;
            }
            self.comment(span);
        }
    }

    /// A place where the line may or must end.
    pub(crate) fn line(&mut self, line: Doc<'a>) {
        self.trailing_comment();
        self.push(line);
    }

    /// Ends one entry of a sequence and starts the next. Empty lines are kept as they are written, and one is made
    /// if `wanted` is set. Nothing stands empty at the start.
    pub(crate) fn separate(&mut self, line: Doc<'a>, is_first: bool, wanted: bool) {
        self.line(line);
        let mut is_start = is_first;
        let mut wanted = wanted && !self.has_empty_line_before_next();
        while let Some(span) = self.comment_before_next() {
            self.empty_line(span.start as usize, is_start, &mut wanted);
            self.comment(span);
            self.push(Doc::HardLine);
            is_start = false;
        }
        self.empty_line(self.next_start(), is_start, &mut wanted);
    }

    fn empty_line(&mut self, at: usize, is_start: bool, wanted: &mut bool) {
        if !is_start && (*wanted || self.is_after_empty_line(at)) {
            self.push(Doc::EmptyLine);
            *wanted = false;
        }
    }

    /// Whether an empty line stands anywhere between the last token and the next.
    fn has_empty_line_before_next(&self) -> bool {
        let comments = self.comments[self.comment_at..].iter().map(|token| token.span.start);
        let mut places =
            comments.map(|start| start as usize).take_while(|&at| at < self.next_start());
        places.any(|at| self.is_after_empty_line(at)) || self.is_after_empty_line(self.next_start())
    }

    /// Writes what stands between two entries of a list: the comments on lines of their own, and the empty lines, which
    /// are only kept if each entry has its own line.
    pub(crate) fn gap(&mut self) {
        while let Some(span) = self.comment_before_next() {
            self.blank(span.start as usize);
            self.comment(span);
            self.push(Doc::HardLine);
        }
        self.blank(self.next_start());
    }

    fn blank(&mut self, at: usize) {
        if self.is_after_empty_line(at) {
            self.push(Doc::Blank);
        }
    }

    /// Writes the comments that stand before a closing bracket or at the end of the file.
    pub(crate) fn last_comments(&mut self, is_empty: bool) {
        self.trailing_comment();
        let mut is_start = is_empty;
        while let Some(span) = self.comment_before_next() {
            self.push(Doc::HardLine);
            self.empty_line(span.start as usize, is_start, &mut false);
            self.comment(span);
            is_start = false;
        }
    }

    pub(crate) fn has_comment_before_next(&self) -> bool {
        self.comment_before_next().is_some()
    }

    /// Whether a comment stands before this place and has not been written.
    pub(crate) fn has_comment_before(&self, end: usize) -> bool {
        self.comments.get(self.comment_at).is_some_and(|token| (token.span.start as usize) < end)
    }

    /// Whether a comment on a line of its own stands between two places.
    pub(crate) fn has_own_comment(&self, start: usize, end: usize) -> bool {
        let first = self.comments.partition_point(|token| (token.span.start as usize) < start);
        let between = self.comments[first..].iter().map(|token| token.span.start as usize);
        between.take_while(|&at| at < end).any(|at| self.is_alone(at))
    }

    /// Whether a comment stands between two places.
    pub(crate) fn has_comment_between(&self, start: usize, end: usize) -> bool {
        let first = self.comments.partition_point(|token| (token.span.start as usize) < start);
        self.comments.get(first).is_some_and(|token| (token.span.start as usize) < end)
    }

    /// Goes back or forward to a node, to write entries in another order.
    pub(crate) fn seek(&mut self, node: NodeId) {
        let start = self.tree.span(node).start;
        self.at = self.tokens.partition_point(|token| token.span.start < start);
        self.comment_at = self.comments.partition_point(|token| token.span.start < start);
    }

    pub(crate) fn position(&self) -> (usize, usize) {
        (self.at, self.comment_at)
    }

    pub(crate) fn set_position(&mut self, (at, comment_at): (usize, usize)) {
        (self.at, self.comment_at) = (at, comment_at);
    }

    pub(crate) fn open(&mut self) -> Open<'a> {
        Open { outer: std::mem::take(&mut self.docs), written: self.written }
    }

    /// Returns what was built since [`Builder::open`].
    pub(crate) fn close(&mut self, open: Open<'a>) -> Vec<Doc<'a>> {
        std::mem::replace(&mut self.docs, open.outer)
    }

    /// Writes a closure, or a list, whose content starts here. A group that ends with it can stay on one line
    /// however long the content is.
    pub(crate) fn body(&mut self, content: impl FnOnce(&mut Self)) {
        self.bodies += 1;
        let mark = self.bodies;
        let open = self.open();
        content(self);
        let docs = self.close(open);
        self.push(Doc::Body(mark, docs));
        self.last_body = mark;
    }

    /// Writes the value after `=` and the like.
    pub(crate) fn assigned(&mut self, value: impl FnOnce(&mut Self)) {
        self.comments_before_next();
        let open = self.open();
        value(self);
        let docs = self.close(open);
        self.push(Doc::Assigned(docs));
    }

    /// Ends a group. It is broken if `forced` is set or a comment stands inside and not in braces. If `ends_open` is
    /// set, it ends with what [`Builder::body`] wrote last.
    pub(crate) fn close_group(&mut self, open: Open<'a>, forced: bool, ends_open: bool) {
        let tail = ends_open.then_some(self.last_body);
        let forced = forced || self.written > open.written;
        self.breaks += usize::from(forced);
        let docs = self.close(open);
        self.push(Doc::Group { docs, forced, tail });
    }

    /// Writes what stands before the `{` of a block of an `if`, `while`, `for` or `match`.
    pub(crate) fn condition(&mut self, inside: impl FnOnce(&mut Self)) {
        self.bracket(Doc::Condition, inside);
    }

    /// Puts what `inside` writes after an opening bracket, with the closing one.
    pub(crate) fn bracket(
        &mut self,
        wrap: fn(Vec<Doc<'a>>) -> Doc<'a>,
        inside: impl FnOnce(&mut Self),
    ) {
        let open = self.open();
        inside(self);
        let docs = self.close(open);
        self.push(wrap(docs));
    }

    pub(crate) fn nest(&mut self, inside: impl FnOnce(&mut Self)) {
        let open = self.open();
        inside(self);
        let docs = self.close(open);
        self.push(Doc::Nest(docs));
    }
}

/// A comment with one space after `//`, and without tabs or spaces at its end.
fn comment_text(comment: &str) -> String {
    let text = comment.replace('\t', "    ");
    let text = text.trim_end();
    let rest = &text[2..];
    if rest.is_empty() || rest.starts_with([' ', '/']) {
        text.to_string()
    } else {
        format!("// {rest}")
    }
}
