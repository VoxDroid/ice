//! What all parts of the parser share: reading tokens, lists, and reporting what is wrong.
//!
//! There is one function for each rule of `docs/spec/grammar.lark`, with the same name. Three things differ: the
//! rules for operators are one function, `binary`. A rule for a list of alternatives in one place, such as
//! `literal` or `jump`, may be part of the function that needs it. `from_name` is called `name_or_self`.

use ice_base::{Code, Diagnostic, FileId, FileTable, Label, Sink, Span};

use crate::lexer::lex_part;
use crate::{List, Node, NodeId, Token, TokenKind, Tree, lex};

/// The most parameters, fields or parts of a tuple.
pub(crate) const MAX_PARTS: usize = 255;
/// The most cases of an enum.
pub(crate) const MAX_CASES: usize = 65_535;
const MAX_DEPTH: usize = 256;

/// The rest of the file cannot be understood. The reason has been reported.
#[derive(Debug)]
pub(crate) struct Failed;

pub(crate) type Parsed<T = NodeId> = Result<T, Failed>;

/// Parses a file. What is wrong is reported, and the tree holds what came before it.
pub fn parse(files: &FileTable, file: FileId, sink: &mut Sink) -> Tree {
    let mut problems = Sink::default();
    let mut tokens = lex(files, file, &mut problems);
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
        broken: Vec::new(),
        sink,
    };
    parser.start();
    let Parser { tree, broken, .. } = parser;
    for problem in problems.finish() {
        if !is_result_of(&broken, &problem) {
            sink.push(problem);
        }
    }
    tree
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

pub(crate) struct Parser<'a> {
    text: &'a str,
    input: Input,
    pub(crate) depth: usize,
    /// The depth of the deepest token since the last chain began. See [`Parser::in_chain`].
    pub(crate) deepest: usize,
    pub(crate) tree: Tree,
    /// Parts of lines that the lexer took for code, although they belong to a text with quotes inside `${...}`.
    /// The text has been reported. In order.
    broken: Vec<Span>,
    sink: &'a mut Sink,
}

impl Parser<'_> {
    fn start(&mut self) {
        let mut items = Vec::new();
        while self.kind().is_some() {
            let item = self.item();
            let Ok(item) = item else { break };
            items.push(item);
            if self.kind().is_some() && self.expect(TokenKind::Semicolon).is_err() {
                break;
            }
        }
        self.tree.items = self.tree.add_list(&items);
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

    /// Notes that the rest of the line after this text belongs to the text, which is broken.
    pub(crate) fn line_is_broken(&mut self, text: Span) -> Failed {
        let rest = Span { start: text.end, ..self.input.end };
        let length = self.source(rest).find('\n').map_or(rest.end - rest.start, small);
        self.broken.push(Span { end: rest.start + length, ..rest });
        Failed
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

    /// Reports a mistake inside `${...}`. They all have one code and message, so what is wrong stands at the place.
    pub(crate) fn report_in_text(
        &mut self,
        span: Span,
        detail: String,
        help: Option<&str>,
    ) -> Failed {
        self.sink.push(Diagnostic {
            place: Some(Label { span, message: detail }),
            code: Code::E0106,
            message: "bad `${}` in text".to_string(),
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

    /// Checks a limit and stores a list.
    pub(crate) fn limited(&mut self, entries: &[NodeId], most: usize, what: &str) -> Parsed<List> {
        if let Some(&first_too_many) = entries.get(most) {
            let span = self.tree.span(first_too_many);
            return Err(self.report(Code::E0111, span, format!("too many {what}")));
        }
        Ok(self.tree.add_list(entries))
    }
}

/// Whether the lexer found this only because a broken text made it read text as code. Hidden characters are always
/// reported.
fn is_result_of(broken: &[Span], problem: &Diagnostic) -> bool {
    let at = problem.place.as_ref().map(|place| place.span.start);
    let next = broken.partition_point(|part| Some(part.end) <= at);
    problem.code != Code::E0008 && broken.get(next).is_some_and(|part| Some(part.start) <= at)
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
