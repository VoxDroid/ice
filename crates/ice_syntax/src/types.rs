//! Types.

use crate::parser::{MAX_PARTS, Parsed, Parser};
use crate::{FunctionKind, List, Mode, Node, TokenKind, Type};

use TokenKind::{
    Comma, Dot, Dyn, Extern, Fn, Ice, Int, LeftBracket, LeftParen, Name, Once, RightBracket,
    RightParen,
};

impl Parser<'_> {
    /// `a.b.C`
    pub(crate) fn path(&mut self) -> Parsed<List> {
        let path = self.chain(Dot, &Self::name_node)?;
        Ok(self.tree.add_list(&path))
    }

    pub(crate) fn path_type(&mut self) -> Parsed {
        let start = self.here();
        let path = self.path()?;
        let mut arguments = List::default();
        if self.kind() == Some(LeftBracket) {
            let entries = self.within([LeftBracket, RightBracket], |parser| {
                let first = parser.targ()?;
                let mut entries = vec![first];
                if parser.eat(Comma) {
                    entries.extend(parser.entries(RightBracket, &[Comma], true, &Self::targ)?);
                }
                Ok(entries)
            })?;
            arguments = self.tree.add_list(&entries);
        }
        Ok(self.add(Node::Type(Type::Path { path, arguments }), start))
    }

    fn targ(&mut self) -> Parsed {
        if self.kind() != Some(Int) {
            return self.r#type();
        }
        let number = self.skip();
        Ok(self.add(Node::Type(Type::Number), number))
    }

    pub(crate) fn r#type(&mut self) -> Parsed {
        let start = self.here();
        let node = match self.kind() {
            Some(LeftBracket) => {
                Type::Sequence(self.within([LeftBracket, RightBracket], Self::r#type)?)
            }
            Some(Ice) => {
                self.skip();
                Type::Ice(self.deeper(Self::r#type)?)
            }
            Some(Dyn) => {
                self.skip();
                Type::Dyn(self.path_type()?)
            }
            Some(LeftParen) => {
                let parts = self.within([LeftParen, RightParen], |parser| {
                    let mut parts = vec![parser.r#type()?];
                    parser.expect(Comma)?;
                    parts.push(parser.r#type()?);
                    if parser.eat(Comma) {
                        parts.extend(parser.entries(RightParen, &[Comma], true, &Self::r#type)?);
                    }
                    Ok(parts)
                })?;
                Type::Tuple(self.limited(&parts, MAX_PARTS, "parts in this tuple")?)
            }
            Some(Fn | Once | Extern) => return self.fn_type(),
            Some(Name) => return self.path_type(),
            _ => return Err(self.fail("a type")),
        };
        Ok(self.add(Node::Type(node), start))
    }

    fn fn_type(&mut self) -> Parsed {
        let start = self.here();
        let kind = if self.eat(Once) {
            FunctionKind::Once
        } else if self.eat(Extern) {
            FunctionKind::Extern(self.expect(TokenKind::Text)?)
        } else {
            FunctionKind::Normal
        };
        self.expect(Fn)?;
        let parameters = self.within([LeftParen, RightParen], |parser| {
            parser.entries(RightParen, &[Comma], false, &Self::fn_type_arg)
        })?;
        let parameters = self.limited(&parameters, MAX_PARTS, "parameters")?;
        let result =
            if self.eat(TokenKind::Arrow) { Some(self.deeper(Self::r#type)?) } else { None };
        Ok(self.add(Node::Type(Type::Function { kind, parameters, result }), start))
    }

    fn fn_type_arg(&mut self) -> Parsed {
        let start = self.here();
        let mode = self.mode();
        let declared = self.r#type()?;
        Ok(self.add(Node::TypeParameter { mode, declared }, start))
    }

    /// `mut` or `take`, if there is one.
    pub(crate) fn mode(&mut self) -> Mode {
        if self.eat(TokenKind::Mut) {
            Mode::Mut
        } else if self.eat(TokenKind::Take) {
            Mode::Take
        } else {
            Mode::Read
        }
    }

    /// `A + B`
    pub(crate) fn bound(&mut self) -> Parsed<List> {
        let bounds = self.chain(TokenKind::Plus, &Self::r#type)?;
        Ok(self.tree.add_list(&bounds))
    }
}
