//! What all parts of the parser share: reading tokens, lists, and reporting what is wrong.
//!
//! There is one function for each rule of `docs/spec/grammar.lark`, with the same name. Three things differ: the
//! rules for operators are one function, `binary`. A rule for a list of alternatives in one place, such as
//! `literal` or `jump`, may be part of the function that needs it. `from_name` is called `name_or_self`.

use ice_base::{Code, Diagnostic, FileId, FileTable, Label, Sink, Span};

use crate::lexer::{BAD_PART, lex_part};
use crate::{List, Node, NodeId, Token, TokenKind, Tree, lex};

/// The most parameters, fields or parts of a tuple.
pub(crate) const MAX_PARTS: usize = 255;
/// The most cases of an enum.
pub(crate) const MAX_CASES: usize = 65_535;
const MAX_DEPTH: usize = 256;

/// The rest of the file cannot be understood. The reason has been reported.
#[derive(Debug)]
pub(crate) struct Failed;

/// Where entries stand that are read one by one, also after a mistake.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    File,
    /// In the braces of a `trait`, an `impl` or an `extern`.
    Members,
    /// In the braces of a block, a `struct` or an `enum`.
    Parts,
}

pub(crate) type Parsed<T = NodeId> = Result<T, Failed>;

/// Parses a file. What is wrong is reported, and the tree holds what came before it.
pub fn parse(files: &FileTable, file: FileId, sink: &mut Sink) -> Tree {
    let mut tokens = lex(files, file, sink);
    tokens.retain(|token| !token.kind.is_trivia());
    let text = files.get(file).text();
    let end = small(text.len());
    let end = Span { file, start: end, end };
    let mut parser = Parser {
        text,
        input: Input { tokens, at: 0, end, open: Vec::new(), in_text: false },
        depth: 0,
        deepest: 0,
        tree: Tree::default(),
        item_column: 0,
        line: Line { token: 0, start: 0, column: 0 },
        sink,
    };
    parser.start();
    parser.tree
}

/// What is read: a file, or what stands in a text inside `${...}`.
struct Input {
    tokens: Vec<Token>,
    at: usize,
    /// What comes after the last token: an empty place at the end of the file, or the `}` in a text.
    end: Span,
    /// The brackets that are open here.
    open: Vec<Span>,
    in_text: bool,
}

/// The line in which a token stands.
#[derive(Clone, Copy)]
struct Line {
    token: usize,
    /// Where its first token starts in the text, and in which column.
    start: u32,
    column: usize,
}

pub(crate) struct Parser<'a> {
    text: &'a str,
    input: Input,
    pub(crate) depth: usize,
    /// The depth of the deepest token since the last chain began. See [`Parser::in_chain`].
    pub(crate) deepest: usize,
    pub(crate) tree: Tree,
    /// The column of the innermost item that is being read.
    item_column: usize,
    line: Line,
    sink: &'a mut Sink,
}

impl Parser<'_> {
    fn start(&mut self) {
        let items = self.recovering_entries(Level::File, &[TokenKind::Semicolon], &Self::item);
        self.tree.items = self.tree.add_list(&items.unwrap_or_default());
    }

    /// The kind of the next token, or nothing at the end of the file.
    pub(crate) fn kind(&self) -> Option<TokenKind> {
        self.kind_after(0)
    }

    pub(crate) fn kind_after(&self, count: usize) -> Option<TokenKind> {
        self.input.tokens.get(self.input.at + count).map(|token| token.kind)
    }

    /// The place of the next token.
    pub(crate) fn here(&self) -> Span {
        self.input.tokens.get(self.input.at).map_or(self.input.end, |token| token.span)
    }

    /// The place from an earlier start up to the last token that was read.
    pub(crate) fn since(&self, start: Span) -> Span {
        let last = self.input.at.checked_sub(1).map_or(start, |last| self.input.tokens[last].span);
        Span { end: last.end, ..start }
    }

    /// Whether the last token is a `;` that stands in the source.
    pub(crate) fn is_after_written_semicolon(&self) -> bool {
        let last = self.input.at.checked_sub(1).map(|last| self.input.tokens[last]);
        last.is_some_and(|Token { kind, span }| {
            kind == TokenKind::Semicolon && span.start < span.end
        })
    }

    /// Reads the next token, whatever it is.
    pub(crate) fn skip(&mut self) -> Span {
        let span = self.here();
        self.input.at += 1;
        span
    }

    /// Reads the next token if it has this kind.
    pub(crate) fn eat(&mut self, kind: TokenKind) -> bool {
        let found = self.kind() == Some(kind);
        self.input.at += usize::from(found);
        found
    }

    pub(crate) fn expect(&mut self, kind: TokenKind) -> Parsed<Span> {
        if self.kind() == Some(kind) { Ok(self.skip()) } else { Err(self.fail(&describe(kind))) }
    }

    pub(crate) fn name(&mut self) -> Parsed<Span> {
        self.refuse_word()?;
        self.expect(TokenKind::Name)
    }

    /// Reports a reserved word where a name must stand.
    pub(crate) fn refuse_word(&mut self) -> Parsed<()> {
        let is_word = |kind| TokenKind::WORDS.iter().any(|&(word, _)| word == kind);
        if !self.kind().is_some_and(is_word) {
            return Ok(());
        }
        let span = self.here();
        let message = format!("`{}` is a reserved word", self.source(span));
        Err(self.report(Code::E0103, span, message))
    }

    /// Reads `name:` if both stand here, and returns the name.
    pub(crate) fn name_before_colon(&mut self) -> Parsed<Option<Span>> {
        let is_word = |kind| {
            kind == TokenKind::Name || TokenKind::WORDS.iter().any(|&(word, _)| word == kind)
        };
        if self.kind_after(1) != Some(TokenKind::Colon) || !self.kind().is_some_and(is_word) {
            return Ok(None);
        }
        let name = self.name()?;
        self.skip();
        Ok(Some(name))
    }

    /// A name as a node.
    pub(crate) fn name_node(&mut self) -> Parsed {
        let name = self.name()?;
        Ok(self.tree.add(Node::Name, name))
    }

    /// Reads the expression that stands in a text inside `${...}`. `close` is the place of the `}`.
    pub(crate) fn expression_in_text(&mut self, start: u32, close: Span) -> Parsed {
        let mut problems = Sink::default();
        let inside = Span { start, end: close.start, ..close };
        let mut tokens = lex_part(self.text, inside, &mut problems);
        if let Some(problem) = problems.finish().into_iter().next() {
            let span = problem.place.map_or(inside, |place| place.span);
            return Err(self.report_in_text(span, problem.message, None));
        }
        // Dropped without a word, `${price // tax}` would be only the price.
        let is_comment = |kind| matches!(kind, TokenKind::Comment | TokenKind::DocComment);
        if let Some(comment) = tokens.iter().find(|token| is_comment(token.kind)) {
            let detail = "a comment cannot stand inside `${...}`".to_string();
            return Err(self.report_in_text(comment.span, detail, None));
        }
        tokens.retain(|token| !token.kind.is_trivia());
        let input = Input { tokens, at: 0, end: close, open: Vec::new(), in_text: true };
        let outside = std::mem::replace(&mut self.input, input);
        let result = self.expr().and_then(|value| {
            if self.kind().is_none() { Ok(value) } else { Err(self.fail("`}`")) }
        });
        self.input = outside;
        result
    }

    pub(crate) fn source(&self, span: Span) -> &str {
        &self.text[span.start as usize..span.end as usize]
    }

    /// Adds a node that began at `start` and ends with the last token that was read.
    pub(crate) fn add(&mut self, node: Node, start: Span) -> NodeId {
        let span = self.since(start);
        self.tree.add(node, span)
    }

    pub(crate) fn report(&mut self, code: Code, span: Span, message: String) -> Failed {
        // A limit is no mistake in the text.
        if self.input.in_text && !matches!(code, Code::E0110 | Code::E0111) {
            return self.report_in_text(span, message, None);
        }
        let place = Some(Label { span, message: String::new() });
        self.sink.push(Diagnostic { place, code, message, labels: Vec::new(), help: None });
        Failed
    }

    /// Reports a mistake with `${...}`. They all have one code and message, so what is wrong stands at the place.
    pub(crate) fn report_in_text(
        &mut self,
        span: Span,
        detail: String,
        help: Option<&str>,
    ) -> Failed {
        self.sink.push(Diagnostic {
            place: Some(Label { span, message: detail }),
            code: Code::E0106,
            message: BAD_PART.to_string(),
            labels: Vec::new(),
            help: help.map(str::to_string),
        });
        Failed
    }

    /// Reports that something else was needed here.
    pub(crate) fn fail(&mut self, expected: &str) -> Failed {
        let span = self.here();
        let found = match self.kind() {
            // The lexer has reported it already.
            Some(TokenKind::Error) => return Failed,
            Some(TokenKind::Semicolon) if span.start == span.end => {
                "the end of the line".to_string()
            }
            Some(kind) => describe(kind),
            None => {
                if let Some(&bracket) = self.input.open.last() {
                    let message = format!("`{}` is not closed", self.source(bracket));
                    return self.report(Code::E0102, bracket, message);
                }
                if self.input.in_text { "`}`" } else { "the end of the file" }.to_string()
            }
        };
        self.report(Code::E0101, span, format!("expected {expected}, found {found}"))
    }

    /// Goes one level deeper, for a bracket or a prefix.
    pub(crate) fn deeper<T>(&mut self, inside: impl FnOnce(&mut Self) -> Parsed<T>) -> Parsed<T> {
        self.enter()?;
        let result = inside(self);
        self.depth -= 1;
        result
    }

    fn enter(&mut self) -> Parsed<()> {
        self.check_depth(self.depth + 1)?;
        self.depth += 1;
        self.deepest = self.deepest.max(self.depth);
        Ok(())
    }

    /// Reads a chain, such as `a + b + c` or `a.b.c`, whose steps call [`Parser::step`]. Each step puts everything
    /// that was read since the start of the chain one level deeper.
    pub(crate) fn in_chain<T>(&mut self, chain: impl FnOnce(&mut Self) -> Parsed<T>) -> Parsed<T> {
        let outside = std::mem::replace(&mut self.deepest, self.depth);
        let result = chain(self);
        self.deepest = self.deepest.max(outside);
        result
    }

    /// One more step in a chain.
    pub(crate) fn step(&mut self) -> Parsed<()> {
        self.check_depth(self.deepest + 1)?;
        self.deepest += 1;
        Ok(())
    }

    /// Reports a depth that is over the limit. In a chain such as `a.b.c`, each step counts as a level for
    /// what stands before it.
    fn check_depth(&mut self, depth: usize) -> Parsed<()> {
        if depth <= MAX_DEPTH {
            return Ok(());
        }
        let message = format!("nesting is deeper than {MAX_DEPTH}");
        Err(self.report(Code::E0110, self.here(), message))
    }

    /// Reads entries with a symbol between them, such as `a.b.c`.
    pub(crate) fn chain(
        &mut self,
        symbol: TokenKind,
        entry: &dyn Fn(&mut Self) -> Parsed,
    ) -> Parsed<Vec<NodeId>> {
        self.in_chain(|parser| {
            let mut entries = vec![entry(parser)?];
            while parser.kind() == Some(symbol) {
                parser.step()?;
                parser.skip();
                entries.push(entry(parser)?);
            }
            Ok(entries)
        })
    }

    /// Reads a pair of brackets with something inside.
    pub(crate) fn within<T>(
        &mut self,
        [left, right]: [TokenKind; 2],
        inside: impl FnOnce(&mut Self) -> Parsed<T>,
    ) -> Parsed<T> {
        let bracket = self.expect(left)?;
        self.deeper(|parser| {
            parser.input.open.push(bracket);
            let result = inside(parser)?;
            parser.expect(right)?;
            parser.input.open.pop();
            Ok(result)
        })
    }

    /// Reads entries up to a closing bracket, which is not read. Between two entries stands one of the
    /// separators. The last one may be followed by one if `trailing` is set.
    pub(crate) fn entries(
        &mut self,
        close: TokenKind,
        separators: &[TokenKind],
        trailing: bool,
        entry: &dyn Fn(&mut Self) -> Parsed,
    ) -> Parsed<Vec<NodeId>> {
        let mut entries = Vec::new();
        if self.kind() == Some(close) {
            return Ok(entries);
        }
        loop {
            entries.push(entry(self)?);
            if !self.kind().is_some_and(|kind| separators.contains(&kind)) {
                return Ok(entries);
            }
            self.skip();
            if trailing && self.kind() == Some(close) {
                return Ok(entries);
            }
        }
    }

    /// Reads entries up to the closing brace, which is not read, or up to the end of the file. After a mistake in an
    /// entry, an error node stands for it. Fails if only an outer level can go on.
    pub(crate) fn recovering_entries(
        &mut self,
        level: Level,
        separators: &[TokenKind],
        entry: &dyn Fn(&mut Self) -> Parsed,
    ) -> Parsed<Vec<NodeId>> {
        let close = if level == Level::File { None } else { Some(TokenKind::RightBrace) };
        let mut entries = Vec::new();
        let mut lowest = usize::MAX;
        let mut first_column = None;
        while self.kind() != close {
            let column = self.column();
            // Then the columns show that a `}` is missing before this item.
            let is_left = column.is_some_and(|column| column <= self.item_column);
            let is_item_outside = is_left && self.is_item(level);
            // So does a `)` if the brace stands in a `(`.
            let is_bracket =
                matches!(self.kind(), Some(TokenKind::RightParen | TokenKind::RightBracket));
            let around = self.input.open.len().checked_sub(2).map(|around| self.input.open[around]);
            let is_closed = is_bracket && around.is_some_and(|around| self.source(around) != "{");
            if level != Level::File && (is_item_outside || is_closed) {
                return Err(self.fail("`}`"));
            }
            let (start, first, open) = (self.here(), self.input.at, self.input.open.len());
            // An entry in the middle of a line begins where the line does, unless the braces around it do too.
            let line = self.line();
            let is_line_around =
                self.input.open.last().is_some_and(|brace| brace.start >= line.start);
            let entry_column = if is_line_around { None } else { Some(line.column) };
            let outer_column = self.item_column;
            if level != Level::Parts {
                self.item_column = column.unwrap_or(outer_column);
            }
            let result = entry(self).and_then(|node| {
                let is_separated = self.kind().is_some_and(|kind| separators.contains(&kind));
                self.input.at += usize::from(is_separated);
                if is_separated || self.kind() == close {
                    return Ok(node);
                }
                Err(self.fail(if level == Level::File { "`;`" } else { "`}`" }))
            });
            self.item_column = outer_column;
            first_column = first_column.or(column);
            // Between items, a line that is indented more than the items before belongs to the last of them.
            lowest = if level == Level::Parts {
                usize::MAX
            } else {
                lowest.min(column.unwrap_or(lowest))
            };
            entries.push(match result {
                Ok(node) => node,
                // Here a `}` is missing before the entry.
                Err(Failed)
                    if level == Level::Parts && column.is_some() && column < first_column =>
                {
                    return Err(Failed);
                }
                Err(Failed) => {
                    let entry_column = entry_column.map(|column| column.min(lowest));
                    self.recover(level, first, open, entry_column, line.column)?;
                    self.add(Node::Error, start)
                }
            });
        }
        Ok(entries)
    }

    /// Skips the rest of a bad entry, which began at the token `first`, when `open` brackets were open. Fails if only an
    /// outer level can go on.
    ///
    /// The indentation shows where an entry in `entry_column` ends, because after a mistake the brackets may not fit. An
    /// entry without a column began in the same line as the braces around it, and ends at its `;` or before their `}`.
    fn recover(
        &mut self,
        level: Level,
        first: usize,
        open: usize,
        entry_column: Option<usize>,
        line_column: usize,
    ) -> Parsed<()> {
        use TokenKind::{
            LeftBrace, LeftBracket, LeftParen, RightBrace, RightBracket, RightParen, Semicolon,
        };
        let kind_of = |bracket: &Span| match self.source(*bracket) {
            "{" => LeftBrace,
            "[" => LeftBracket,
            _ => LeftParen,
        };
        let mut unclosed: Vec<TokenKind> = self.input.open[open..].iter().map(kind_of).collect();
        self.input.open.truncate(open);
        let mut braces = unclosed.iter().filter(|&&kind| kind == LeftBrace).count();
        while let Some(kind) = self.kind() {
            let column = self.column().filter(|_| self.input.at > first);
            // An entry in the middle of a line belongs to braces that were opened in this line.
            let lowest = entry_column.unwrap_or(line_column + 1);
            let is_left = level != Level::File && column.is_some_and(|column| column < lowest);
            // In `} }`, the first one closes what the entry has opened in the same line.
            let is_inner =
                entry_column.is_none() && braces > 0 && self.kind_after(1) == Some(RightBrace);
            if is_left && kind != RightBrace {
                return Err(Failed);
            }
            if is_left && !is_inner {
                return Ok(());
            }
            if let (Some(column), Some(entry_column)) = (column, entry_column) {
                let is_close = matches!(kind, RightBrace | RightParen | RightBracket);
                if is_close && column <= entry_column && braces > 0 {
                    // It closes all that the entry has opened, also if a `}` is missing.
                    braces = 0;
                    unclosed.clear();
                    self.skip();
                    continue;
                }
                if kind == RightBrace && column > self.item_column && braces == 0 {
                    // Its `{` is missing.
                    self.skip();
                    continue;
                }
                let can_start = braces == 0
                    || match level {
                        Level::Parts => column > self.item_column && self.is_statement_word(),
                        _ => self.is_item(Level::Parts),
                    };
                let is_next = kind != RightBrace && !self.continues_line() && can_start;
                if column <= entry_column && is_next {
                    return Ok(());
                }
            }
            match kind {
                LeftBrace | LeftParen | LeftBracket => {
                    braces += usize::from(kind == LeftBrace);
                    unclosed.push(kind);
                }
                RightParen | RightBracket => _ = unclosed.pop_if(|kind| *kind != LeftBrace),
                RightBrace if braces > 0 => {
                    braces -= 1;
                    while unclosed.pop() != Some(LeftBrace) {}
                }
                RightBrace if level != Level::File => return Ok(()),
                Semicolon if unclosed.is_empty() => {
                    self.skip();
                    let is_decided_by_column = entry_column.is_some() && self.column().is_some();
                    if !is_decided_by_column && !self.continues_line() {
                        return Ok(());
                    }
                    continue;
                }
                _ => {}
            }
            self.skip();
        }
        if level == Level::File { Ok(()) } else { Err(Failed) }
    }

    /// The column of the next token if it is the first in its line.
    fn column(&self) -> Option<usize> {
        self.column_of(self.input.at, self.here())
    }

    /// The column of a token if it is the first in its line. The first token of a file is in column 0.
    fn column_of(&self, at: usize, token: Span) -> Option<usize> {
        let Some(before) = at.checked_sub(1) else { return Some(0) };
        let before = self.input.tokens[before].span.end;
        let gap = &self.text[before as usize..token.start as usize];
        gap.rfind('\n').map(|line_break| gap.len() - line_break - 1)
    }

    /// The line of the next token. Goes on from the last call, so that a long line is read once.
    fn line(&mut self) -> Line {
        for token in self.line.token..=self.input.at {
            let Some(span) = self.input.tokens.get(token).map(|token| token.span) else { break };
            let (start, column) = (self.line.start, self.line.column);
            let (start, column) =
                self.column_of(token, span).map_or((start, column), |column| (span.start, column));
            self.line = Line { token, start, column };
        }
        self.line
    }

    /// Whether an item starts here that cannot stand in these braces. In blocks and in the braces of a `struct` or an
    /// `enum`, that is every item.
    fn is_item(&self, level: Level) -> bool {
        use TokenKind::{
            At, Const, Copy, Enum, Extern, Fn, Impl, LeftBrace, LeftParen, Pub, RightParen,
            Semicolon, Static, Struct, Test, Trait, Type, Unsafe, Use,
        };
        // Enough for attributes that people write. Without a limit, many bad ones would take long.
        const MOST_TOKENS: usize = 200;
        let mut word = 0;
        while word < MOST_TOKENS && self.kind_after(word) == Some(At) {
            word += 2;
            if self.kind_after(word) == Some(LeftParen) {
                let close = (word..MOST_TOKENS).find(|&at| self.kind_after(at) == Some(RightParen));
                word = close.map_or(MOST_TOKENS, |close| close + 1);
            }
            word += usize::from(self.kind_after(word) == Some(Semicolon));
        }
        word += usize::from(self.kind_after(word) == Some(Pub));
        let is_function = matches!(self.kind_after(word + 1), Some(Fn | Unsafe));
        let is_member = level == Level::Members;
        match self.kind_after(word) {
            Some(Fn | Type) => !is_member,
            Some(Unsafe) => !is_member && is_function,
            Some(Const) => !is_member || !is_function,
            // `extern "c" {`, and not `extern "c" fn`.
            Some(Extern) => !is_member || self.kind_after(word + 2) == Some(LeftBrace),
            Some(kind) => {
                matches!(kind, Copy | Enum | Impl | Static | Struct | Test | Trait | Use)
            }
            None => false,
        }
    }

    /// Whether the next token can only start a statement.
    pub(crate) fn is_statement_word(&self) -> bool {
        use TokenKind::{Defer, For, Let, Return, Var, While};
        matches!(self.kind(), Some(Defer | For | Let | Return | Var | While))
    }

    /// Whether the next token cannot start an entry, such as `=` or `else`. Then it belongs to the line before.
    fn continues_line(&self) -> bool {
        use TokenKind::{
            At, Bar, Else, LeftBracket, LeftParen, Minus, Otherwise, RightBrace, Tilde,
        };
        self.kind().is_some_and(|next| {
            let is_symbol = TokenKind::SYMBOLS.iter().any(|&(symbol, _)| symbol == next);
            let can_start =
                matches!(next, At | Bar | LeftBracket | LeftParen | Minus | RightBrace | Tilde);
            matches!(next, Else | Otherwise) || is_symbol && !can_start
        })
    }

    /// Checks a limit and stores a list.
    pub(crate) fn limited(&mut self, entries: &[NodeId], most: usize, what: &str) -> Parsed<List> {
        if let Some(&first_too_many) = entries.get(most) {
            let span = self.tree.span(first_too_many);
            return Err(self.report(Code::E0111, span, format!("too many {what}")));
        }
        Ok(self.tree.add_list(entries))
    }
}

pub(crate) fn small(length: usize) -> u32 {
    u32::try_from(length).expect("files are smaller than 4 GiB")
}

/// How messages call a token.
fn describe(kind: TokenKind) -> String {
    let known =
        TokenKind::WORDS.iter().chain(TokenKind::SYMBOLS).find(|&&(known, _)| known == kind);
    match kind {
        _ if let Some((_, text)) = known => format!("`{text}`"),
        TokenKind::Underscore => "`_`".to_string(),
        TokenKind::Int | TokenKind::Float => "a number".to_string(),
        TokenKind::Text => "a text".to_string(),
        TokenKind::Char => "a character".to_string(),
        _ => "a name".to_string(),
    }
}

#[cfg(test)]
mod tests;
