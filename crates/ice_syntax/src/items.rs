//! Items: everything that stands at the top of a file, in a trait or in an `impl`.

use ice_base::Span;

use crate::parser::{MAX_CASES, MAX_PARTS, Parsed, Parser};
use crate::{Item, List, Node, NodeId, TokenKind};

use TokenKind::{
    At, Bang, Colon, Comma, Const, Copy, Dot, Each, Enum, Equal, Extern, Fn, For, From, Impl,
    LeftBrace, LeftBracket, LeftParen, Maybe, Mut, Pub, RightBrace, RightBracket, RightParen,
    SelfWord, Semicolon, Static, Struct, Test, Text, Trait, Type, Unsafe, Use, View,
};

const BRACES: [TokenKind; 2] = [LeftBrace, RightBrace];

impl Parser<'_> {
    pub(crate) fn item(&mut self) -> Parsed {
        let start = self.here();
        let attributes = self.attributes()?;
        let public = self.eat(Pub);
        let item = match self.kind() {
            Some(Use) => self.use_decl()?,
            Some(Type) => self.type_decl()?,
            Some(Static) => self.static_decl()?,
            Some(Const) if self.is_constant() => self.const_decl()?,
            Some(Extern) if self.kind_after(2) == Some(LeftBrace) => self.extern_decl()?,
            Some(Const | Extern | Unsafe | Fn) => self.fn_decl()?,
            Some(Copy) if self.kind_after(1) == Some(Enum) => self.enum_decl()?,
            Some(Copy | Struct) => self.struct_decl()?,
            Some(Enum) => self.enum_decl()?,
            Some(Trait) => self.trait_decl()?,
            Some(Impl) => self.impl_decl()?,
            Some(Test) => self.test_decl()?,
            _ => return Err(self.fail("an item")),
        };
        Ok(self.add(Node::Item { attributes, public, item }, start))
    }

    /// Whether `const` starts a constant and not a function. `const fn: Int` is a constant with a bad name.
    fn is_constant(&self) -> bool {
        !matches!(self.kind_after(1), Some(Fn | Unsafe)) || self.kind_after(2) == Some(Colon)
    }

    fn attributes(&mut self) -> Parsed<List> {
        let mut attributes = Vec::new();
        while self.kind() == Some(At) {
            attributes.push(self.attr()?);
        }
        Ok(self.tree.add_list(&attributes))
    }

    fn attr(&mut self) -> Parsed {
        let start = self.skip();
        let name = self.name()?;
        let has_arguments = self.kind() == Some(LeftParen);
        let arguments = if has_arguments { self.args()? } else { List::default() };
        let attribute = self.add(Node::Attribute { name, arguments }, start);
        self.eat(Semicolon);
        Ok(attribute)
    }

    fn type_decl(&mut self) -> Parsed<Item> {
        let (name, generics) = self.head()?;
        self.expect(Equal)?;
        let target = Some(self.r#type()?);
        Ok(Item::TypeName { name, generics, bounds: List::default(), target })
    }

    fn static_decl(&mut self) -> Parsed<Item> {
        let (name, declared, value) = self.constant()?;
        Ok(Item::Static { name, declared, value })
    }

    fn const_decl(&mut self) -> Parsed<Item> {
        let (name, declared, value) = self.constant()?;
        Ok(Item::Const { name, declared, value })
    }

    fn test_decl(&mut self) -> Parsed<Item> {
        self.skip();
        let name = self.expect(Text)?;
        Ok(Item::Test { name, body: self.block()? })
    }

    fn use_decl(&mut self) -> Parsed<Item> {
        self.skip();
        self.in_chain(Self::use_path)
    }

    fn use_path(&mut self) -> Parsed<Item> {
        let mut path = vec![self.name_node()?];
        let mut names = None;
        while names.is_none() && self.kind() == Some(Dot) {
            self.step()?;
            self.skip();
            if self.kind() != Some(LeftBrace) {
                path.push(self.name_node()?);
                continue;
            }
            let entries = self.within(BRACES, |parser| {
                let mut entries = vec![parser.name_node()?];
                while parser.eat(Comma) && !matches!(parser.kind(), Some(RightBrace | Semicolon)) {
                    entries.push(parser.name_node()?);
                }
                parser.eat(Semicolon);
                Ok(entries)
            })?;
            names = Some(self.tree.add_list(&entries));
        }
        Ok(Item::Use { path: self.tree.add_list(&path), names })
    }

    /// The word of an item, its name and its type parameters.
    fn head(&mut self) -> Parsed<(Span, List)> {
        self.skip();
        let name = self.name()?;
        Ok((name, self.generics()?))
    }

    /// `const NAME: T = value`, and the same with `static`.
    fn constant(&mut self) -> Parsed<(Span, NodeId, NodeId)> {
        self.skip();
        let name = self.name()?;
        self.expect(Colon)?;
        let declared = self.r#type()?;
        self.expect(Equal)?;
        Ok((name, declared, self.expr()?))
    }

    fn extern_decl(&mut self) -> Parsed<Item> {
        self.skip();
        let abi = self.expect(Text)?;
        let functions = self.within(BRACES, |parser| {
            parser.entries(RightBrace, &[Semicolon], true, &|parser| {
                let start = parser.here();
                let item = parser.fn_sig()?;
                let attributes = List::default();
                Ok(parser.add(Node::Item { attributes, public: false, item }, start))
            })
        })?;
        Ok(Item::Extern { abi, functions: self.tree.add_list(&functions) })
    }

    fn fn_decl(&mut self) -> Parsed<Item> {
        self.function(Some(true))
    }

    fn fn_sig(&mut self) -> Parsed<Item> {
        self.function(Some(false))
    }

    /// A function that must have a body, cannot have one, or may have one.
    fn function(&mut self, body: Option<bool>) -> Parsed<Item> {
        let abi =
            if body != Some(false) && self.eat(Extern) { Some(self.expect(Text)?) } else { None };
        let constant = self.eat(Const);
        let is_unsafe = self.eat(Unsafe);
        self.expect(Fn)?;
        let name = self.name()?;
        let generics = self.generics()?;
        let parameters = self.within([LeftParen, RightParen], |parser| {
            parser.entries(RightParen, &[Comma], true, &Self::param)
        })?;
        let parameters = self.limited(&parameters, MAX_PARTS, "parameters")?;
        let result = if self.eat(TokenKind::Arrow) { Some(self.ret()?) } else { None };
        let error = if self.eat(Bang) { Some(self.r#type()?) } else { None };
        // Only a function with a body can be `extern`.
        let has_body = body.unwrap_or(abi.is_some() || self.kind() == Some(LeftBrace));
        let body = if has_body { Some(self.block()?) } else { None };
        Ok(Item::Function {
            abi,
            constant,
            is_unsafe,
            name,
            generics,
            parameters,
            result,
            error,
            body,
        })
    }

    fn generics(&mut self) -> Parsed<List> {
        if self.kind() != Some(LeftBracket) {
            return Ok(List::default());
        }
        let entries = self.within([LeftBracket, RightBracket], |parser| {
            let mut entries = vec![parser.generic()?];
            if parser.eat(Comma) {
                entries.extend(parser.entries(RightBracket, &[Comma], true, &Self::generic)?);
            }
            Ok(entries)
        })?;
        Ok(self.tree.add_list(&entries))
    }

    fn generic(&mut self) -> Parsed {
        let start = self.here();
        let is_constant = self.eat(Const);
        let name = self.name()?;
        let (mut bounds, mut constant) = (List::default(), None);
        if is_constant {
            self.expect(Colon)?;
            constant = Some(self.r#type()?);
        } else if self.eat(Colon) {
            bounds = self.bound()?;
        }
        Ok(self.add(Node::Generic { name, bounds, constant }, start))
    }

    fn param(&mut self) -> Parsed {
        let start = self.here();
        let mode = self.mode();
        let (mut declared, mut default) = (None, None);
        let name = if self.kind() == Some(SelfWord) {
            self.skip()
        } else {
            let name = self.name()?;
            self.expect(Colon)?;
            declared = Some(self.r#type()?);
            if self.eat(Equal) {
                default = Some(self.expr()?);
            }
            name
        };
        Ok(self.add(Node::Parameter { mode, name, declared, default }, start))
    }

    fn ret(&mut self) -> Parsed {
        let start = self.here();
        if !matches!(self.kind(), Some(Maybe | Mut | View | Each)) {
            return self.r#type();
        }
        let each = self.eat(Each);
        let maybe = !each && self.eat(Maybe);
        let mutable = self.eat(Mut);
        let mut view = false;
        if !each || mutable || self.kind() == Some(View) {
            self.expect(View)?;
            view = true;
        }
        let declared = self.r#type()?;
        let mut from = List::default();
        if view {
            self.expect(From)?;
            let mut names = vec![self.name_or_self()?];
            while self.eat(Comma) {
                names.push(self.name_or_self()?);
            }
            from = self.tree.add_list(&names);
        }
        Ok(self.add(Node::Lent { maybe, each, mutable, view, declared, from }, start))
    }

    fn name_or_self(&mut self) -> Parsed {
        if self.kind() != Some(SelfWord) {
            return self.name_node();
        }
        let name = self.skip();
        Ok(self.tree.add(Node::Name, name))
    }

    fn struct_decl(&mut self) -> Parsed<Item> {
        let copy = self.eat(Copy);
        if self.kind() != Some(Struct) {
            return Err(self.fail("`struct`"));
        }
        let (name, generics) = self.head()?;
        let fields = self.within(BRACES, |parser| {
            parser.entries(RightBrace, &[Comma, Semicolon], true, &Self::field)
        })?;
        let fields = self.limited(&fields, MAX_PARTS, "fields")?;
        Ok(Item::Struct { copy, name, generics, fields })
    }

    fn field(&mut self) -> Parsed {
        let start = self.here();
        let attributes = self.attributes()?;
        let public = self.eat(Pub);
        let name = self.name()?;
        self.expect(Colon)?;
        let declared = self.r#type()?;
        Ok(self.add(Node::Field { attributes, public, name, declared }, start))
    }

    fn enum_decl(&mut self) -> Parsed<Item> {
        let copy = self.eat(Copy);
        let (name, generics) = self.head()?;
        let cases = self.within(BRACES, |parser| {
            let mut cases = vec![parser.variant()?];
            if matches!(parser.kind(), Some(Comma | Semicolon)) {
                parser.skip();
                cases.extend(parser.entries(
                    RightBrace,
                    &[Comma, Semicolon],
                    true,
                    &Self::variant,
                )?);
            }
            Ok(cases)
        })?;
        let cases = self.limited(&cases, MAX_CASES, "cases")?;
        Ok(Item::Enum { copy, name, generics, cases })
    }

    fn variant(&mut self) -> Parsed {
        let name = self.name()?;
        let mut fields = List::default();
        if self.kind() == Some(LeftParen) {
            let entries = self.within([LeftParen, RightParen], |parser| {
                let mut entries = vec![parser.vfield()?];
                if parser.eat(Comma) {
                    entries.extend(parser.entries(RightParen, &[Comma], true, &Self::vfield)?);
                }
                Ok(entries)
            })?;
            fields = self.limited(&entries, MAX_PARTS, "fields")?;
        }
        Ok(self.add(Node::Case { name, fields }, name))
    }

    fn vfield(&mut self) -> Parsed {
        let start = self.here();
        let name = self.name_before_colon()?;
        let declared = self.r#type()?;
        Ok(self.add(Node::CaseField { name, declared }, start))
    }

    fn trait_decl(&mut self) -> Parsed<Item> {
        let (name, generics) = self.head()?;
        let bounds = if self.eat(Colon) { self.bound()? } else { List::default() };
        let items = self.within(BRACES, |parser| {
            parser.entries(RightBrace, &[Semicolon], true, &Self::trait_item)
        })?;
        Ok(Item::Trait { name, generics, bounds, items: self.tree.add_list(&items) })
    }

    fn trait_item(&mut self) -> Parsed {
        let start = self.here();
        if self.eat(Type) {
            let name = self.name()?;
            let bounds = if self.eat(Colon) { self.bound()? } else { List::default() };
            let item = Item::TypeName { name, generics: List::default(), bounds, target: None };
            return Ok(
                self.add(Node::Item { attributes: List::default(), public: false, item }, start)
            );
        }
        let attributes = self.attributes()?;
        let item = self.function(None)?;
        Ok(self.add(Node::Item { attributes, public: false, item }, start))
    }

    fn impl_decl(&mut self) -> Parsed<Item> {
        self.skip();
        let generics = self.generics()?;
        let first = self.path_type()?;
        let target = if self.eat(For) { Some(self.r#type()?) } else { None };
        let items = self.within(BRACES, |parser| {
            parser.entries(RightBrace, &[Semicolon], true, &Self::impl_item)
        })?;
        Ok(Item::Impl { generics, first, target, items: self.tree.add_list(&items) })
    }

    fn impl_item(&mut self) -> Parsed {
        let start = self.here();
        if self.eat(Type) {
            let name = self.name()?;
            self.expect(Equal)?;
            let target = Some(self.r#type()?);
            let (generics, bounds) = (List::default(), List::default());
            let item = Item::TypeName { name, generics, bounds, target };
            return Ok(
                self.add(Node::Item { attributes: List::default(), public: false, item }, start)
            );
        }
        let attributes = self.attributes()?;
        let public = self.eat(Pub);
        let item = self.fn_decl()?;
        Ok(self.add(Node::Item { attributes, public, item }, start))
    }
}
