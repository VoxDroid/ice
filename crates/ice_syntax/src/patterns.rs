//! Patterns.

use crate::parser::{MAX_PARTS, Parsed, Parser};
use crate::{Node, Pattern, TokenKind};

use TokenKind::{
    Bar, Char, Comma, False, Float, Int, LeftParen, Minus, Name, RightParen, Text, True, Underscore,
};

impl Parser<'_> {
    pub(crate) fn pattern(&mut self) -> Parsed {
        let start = self.here();
        let choices = self.chain(Bar, &Self::single_pattern)?;
        if let [only] = choices[..] {
            return Ok(only);
        }
        let choices = self.tree.add_list(&choices);
        Ok(self.add(Node::Pattern(Pattern::Or(choices)), start))
    }

    fn single_pattern(&mut self) -> Parsed {
        let start = self.here();
        let node = match self.kind() {
            Some(Underscore) => {
                self.skip();
                Pattern::Any
            }
            Some(Text) => {
                let text = self.skip();
                self.refuse_parts(text);
                Pattern::Literal
            }
            Some(Int | Float | Char | True | False) => {
                self.skip();
                Pattern::Literal
            }
            Some(Minus) => {
                self.skip();
                self.expect(Int)?;
                Pattern::Literal
            }
            Some(Name) => {
                let path = self.path()?;
                let arguments = if self.kind() == Some(LeftParen) {
                    let entries = self.within([LeftParen, RightParen], |parser| {
                        let mut entries = vec![parser.pat_arg()?];
                        if parser.eat(Comma) {
                            entries.extend(parser.entries(
                                RightParen,
                                &[Comma],
                                true,
                                &Self::pat_arg,
                            )?);
                        }
                        Ok(entries)
                    })?;
                    Some(self.tree.add_list(&entries))
                } else {
                    None
                };
                Pattern::Path { path, arguments }
            }
            Some(LeftParen) => {
                let parts = self.within([LeftParen, RightParen], |parser| {
                    let mut parts = vec![parser.pattern()?];
                    parser.expect(Comma)?;
                    parts.push(parser.pattern()?);
                    while parser.eat(Comma) {
                        parts.push(parser.pattern()?);
                    }
                    Ok(parts)
                })?;
                Pattern::Tuple(self.limited(&parts, MAX_PARTS, "parts in this tuple")?)
            }
            _ => {
                self.refuse_word()?;
                return Err(self.fail("a pattern"));
            }
        };
        Ok(self.add(Node::Pattern(node), start))
    }

    fn pat_arg(&mut self) -> Parsed {
        let start = self.here();
        let name = self.name_before_colon()?;
        let pattern = self.pattern()?;
        Ok(self.add(Node::PatternArgument { name, pattern }, start))
    }
}
