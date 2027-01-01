//! Texts with `${...}` inside. The rules are in `docs/spec/language.md` section 2.2.

use ice_base::Span;

use crate::parser::{Parsed, Parser, small};
use crate::{Expression, Node, NodeId, TokenKind};

impl Parser<'_> {
    /// Reads a text. Without `${...}` it is a literal. Otherwise it has parts.
    pub(crate) fn text_in_code(&mut self) -> Parsed<Expression> {
        let token = self.skip();
        let mut rest = Span { start: token.start + 1, end: token.end - 1, ..token };
        let mut parts = Vec::new();
        while let Some(found) = find_dollar_brace(self.source(rest)) {
            let hole = Span { start: rest.start + found, ..rest };
            self.add_text_part(&mut parts, Span { end: hole.start, ..rest });
            let (value, end) = self.hole(hole)?;
            parts.push(value);
            rest.start = end;
        }
        if parts.is_empty() {
            return Ok(Expression::Literal);
        }
        self.add_text_part(&mut parts, rest);
        Ok(Expression::Text(self.tree.add_list(&parts)))
    }

    /// Reads the name of a test, or the text after `extern`.
    pub(crate) fn plain_text(&mut self) -> Parsed<Span> {
        let text = self.expect(TokenKind::Text)?;
        self.refuse_parts(text);
        Ok(text)
    }

    /// Reports `${...}` in a text where no code can run.
    pub(crate) fn refuse_parts(&mut self, text: Span) {
        if let Some(found) = find_dollar_brace(self.source(text)) {
            let start = text.start + found;
            let detail = "`${...}` cannot stand here";
            let help = "write `\\${` for the plain characters";
            let place = Span { start, end: start + 2, ..text };
            self.report_in_text(place, detail.to_string(), Some(help));
        }
    }

    fn add_text_part(&mut self, parts: &mut Vec<NodeId>, part: Span) {
        if part.start < part.end {
            parts.push(self.tree.add(Node::TextPart, part));
        }
    }

    /// Reads the `${...}` at the start of the rest of a text. Returns its expression and where it ends.
    fn hole(&mut self, rest: Span) -> Parsed<(NodeId, u32)> {
        let start = rest.start + 2;
        let length = self.source(Span { start, ..rest }).find('}');
        let close = start + length.map(small).expect("the lexer reports other texts");
        let end = Span { start: close, end: close + 1, ..rest };
        Ok((self.expression_in_text(start, end)?, end.end))
    }
}

/// Finds the first `${` that is not written as `\${`.
pub(crate) fn find_dollar_brace(text: &str) -> Option<u32> {
    let mut at = 0;
    while let Some(found) = text[at..].find(['\\', '$']) {
        at += found;
        if text[at..].starts_with("${") {
            return Some(small(at));
        }
        // A bad escape can have any character after the `\`.
        let next = if text[at..].starts_with('\\') { text[at + 1..].chars().next() } else { None };
        at += 1 + next.map_or(0, char::len_utf8);
    }
    None
}
