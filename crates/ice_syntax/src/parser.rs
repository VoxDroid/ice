//! What all parts of the parser share: reading tokens, lists, and reporting what is wrong.
//!
//! There is one function for each rule of `docs/spec/grammar.lark`, with the same name. Three things differ: the
//! rules for operators are one function, `binary`. A rule for a list of alternatives in one place, such as
//! `literal` or `jump`, may be part of the function that needs it. `from_name` is called `name_or_self`.

use ice_base::{Code, Diagnostic, FileId, FileTable, Label, Sink, Span};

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
    let mut tokens = lex(files, file, sink);
    tokens.retain(|token| !token.kind.is_trivia());
    let text = files.get(file).text();
    let end = u32::try_from(text.len()).expect("files are smaller than 4 GiB");
    let end = Span { file, start: end, end };
    let mut parser = Parser {
        text,
        tokens,
        at: 0,
        end,
        open: Vec::new(),
        depth: 0,
        deepest: 0,
        tree: Tree::default(),
        sink,
    };
    parser.start();
    parser.tree
}

pub(crate) struct Parser<'a> {
    text: &'a str,
    tokens: Vec<Token>,
    at: usize,
    /// An empty place at the end of the file.
    end: Span,
    /// The brackets that are open here.
    open: Vec<Span>,
    pub(crate) depth: usize,
    /// The depth of the deepest token since the last chain began. See [`Parser::in_chain`].
    pub(crate) deepest: usize,
    pub(crate) tree: Tree,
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
        self.tokens.get(self.at + count).map(|token| token.kind)
    }

    /// The place of the next token.
    pub(crate) fn here(&self) -> Span {
        self.tokens.get(self.at).map_or(self.end, |token| token.span)
    }

    /// The place from an earlier start up to the last token that was read.
    pub(crate) fn since(&self, start: Span) -> Span {
        let last = self.at.checked_sub(1).map_or(start, |last| self.tokens[last].span);
        Span { end: last.end, ..start }
    }

    /// Reads the next token, whatever it is.
    pub(crate) fn skip(&mut self) -> Span {
        let span = self.here();
        self.at += 1;
        span
    }

    /// Reads the next token if it has this kind.
    pub(crate) fn eat(&mut self, kind: TokenKind) -> bool {
        let found = self.kind() == Some(kind);
        self.at += usize::from(found);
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

    fn source(&self, span: Span) -> &str {
        &self.text[span.start as usize..span.end as usize]
    }

    /// Adds a node that began at `start` and ends with the last token that was read.
    pub(crate) fn add(&mut self, node: Node, start: Span) -> NodeId {
        let span = self.since(start);
        self.tree.add(node, span)
    }

    pub(crate) fn report(&mut self, code: Code, span: Span, message: String) -> Failed {
        let place = Some(Label { span, message: String::new() });
        self.sink.push(Diagnostic { place, code, message, labels: Vec::new(), help: None });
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
                if let Some(&bracket) = self.open.last() {
                    let message = format!("`{}` is not closed", self.source(bracket));
                    return self.report(Code::E0102, bracket, message);
                }
                "the end of the file".to_string()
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

    /// Reports a depth that is over the limit. In a chain such as `a.b.c`, each step counts as a level for
    /// what stands before it.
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
            parser.open.push(bracket);
            let result = inside(parser)?;
            parser.expect(right)?;
            parser.open.pop();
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
