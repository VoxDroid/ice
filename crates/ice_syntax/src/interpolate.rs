//! Texts with `${...}` inside. The rules are in `docs/spec/language.md` section 2.2.

use ice_base::Span;

use crate::parser::{Failed, Parsed, Parser};
use crate::{Expression, Node, NodeId};

const NO_QUOTES: &str = "quotes and braces cannot stand inside `${...}`: give the value a name with `let`, and use the name here";

impl Parser<'_> {
    /// Reads a text. Without `${...}` it is a literal. Otherwise it has parts.
    pub(crate) fn text_in_code(&mut self) -> Parsed<Expression> {
        let token = self.skip();
        let mut rest = Span { start: token.start + 1, end: token.end - 1, ..token };
        let mut parts = Vec::new();
        while let Some(found) = find_dollar_brace(self.source(rest)) {
            let hole = Span { start: rest.start + found, ..rest };
            self.add_text_part(&mut parts, Span { end: hole.start, ..rest });
            let Ok((value, end)) = self.hole(hole) else {
                // Without a `}`, a quote inside `${...}` has probably ended the text too early, as in `"${a["b"]}"`.
                // Then what comes next is a piece of the text and no code.
                let is_whole = self.source(hole).contains('}');
                return if is_whole { Ok(Expression::Literal) } else { Err(Failed) };
            };
            parts.push(value);
            rest.start = end;
        }
        if parts.is_empty() {
            return Ok(Expression::Literal);
        }
        self.add_text_part(&mut parts, rest);
        Ok(Expression::Text(self.tree.add_list(&parts)))
    }

    fn add_text_part(&mut self, parts: &mut Vec<NodeId>, part: Span) {
        if part.start < part.end {
            parts.push(self.tree.add(Node::TextPart, part));
        }
    }

    /// Reads the `${...}` at the start of the rest of a text. Returns its expression and where it ends.
    fn hole(&mut self, rest: Span) -> Parsed<(NodeId, u32)> {
        let start = rest.start + 2;
        let inside = self.source(Span { start, ..rest });
        let Some(length) = inside.find(['}', '{', '"', '\'']) else {
            let place = Span { end: start, ..rest };
            let message = "`${` is not closed".to_string();
            return Err(self.report_in_text(place, message, Some(NO_QUOTES)));
        };
        let start_of_end = start + small(length);
        let end = Span { start: start_of_end, end: start_of_end + 1, ..rest };
        let symbol = self.source(end);
        if symbol != "}" {
            let message = format!("`{symbol}` cannot stand inside `${{...}}`");
            return Err(self.report_in_text(end, message, Some(NO_QUOTES)));
        }
        Ok((self.expression_in_text(start, end)?, end.end))
    }
}

/// Finds the first `${` that is not written as `\${`.
fn find_dollar_brace(text: &str) -> Option<u32> {
    let mut at = 0;
    while let Some(found) = text[at..].find(['\\', '$']) {
        at += found;
        if text[at..].starts_with("${") {
            return Some(small(at));
        }
        at += if text[at..].starts_with('\\') { 2 } else { 1 };
    }
    None
}

fn small(length: usize) -> u32 {
    u32::try_from(length).expect("files are smaller than 4 GiB")
}
