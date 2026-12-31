//! Expressions.

use ice_base::{Code, Span};

use crate::parser::{MAX_PARTS, Parsed, Parser};
use crate::{Expression, List, Mode, Node, NodeId, TokenKind};

use TokenKind::{
    Arena, Bar, Break, Char, Colon, Comma, Continue, Do, Dot, DotDot, DotDotEqual, Dyn, Else,
    Equal, Extern, Fail, False, FatArrow, Float, Fn, Freeze, Ice, If, Int, LeftBrace, LeftBracket,
    LeftParen, Let, Loop, Match, Minus, Mut, Name, Not, Once, Or, Question, Return, RightBrace,
    RightBracket, RightParen, SelfWord, Semicolon, Take, Tasks, Text, Thaw, Tilde, True, Unsafe,
};

/// The operators with two sides, loosest first, as in the grammar. `not` stands between `and` and the
/// comparisons.
const LEVELS: &[&[TokenKind]] = &[
    &[Or],
    &[TokenKind::And],
    COMPARISONS,
    &[Bar],
    &[TokenKind::Caret],
    &[TokenKind::Ampersand],
    &[TokenKind::ShiftLeft, TokenKind::ShiftRight],
    &[
        TokenKind::Plus,
        Minus,
        TokenKind::PlusPercent,
        TokenKind::MinusPercent,
        TokenKind::PlusBar,
        TokenKind::MinusBar,
    ],
    &[
        TokenKind::Star,
        TokenKind::StarPercent,
        TokenKind::StarBar,
        TokenKind::Slash,
        TokenKind::Percent,
    ],
];
const COMPARISON_LEVEL: usize = 2;
const COMPARISONS: &[TokenKind] = &[
    TokenKind::EqualEqual,
    TokenKind::BangEqual,
    TokenKind::LessEqual,
    TokenKind::GreaterEqual,
    TokenKind::Less,
    TokenKind::Greater,
];

impl Parser<'_> {
    /// `lambda` or `range_expr`
    pub(crate) fn expr(&mut self) -> Parsed {
        if self.kind() == Some(Bar) || self.is_marked_lambda() {
            return self.lambda();
        }
        self.range_expr()
    }

    /// Whether `take |` or `mut |` stands here.
    fn is_marked_lambda(&self) -> bool {
        matches!(self.kind(), Some(Take | Mut)) && self.kind_after(1) == Some(Bar)
    }

    fn lambda(&mut self) -> Parsed {
        let start = self.here();
        let mode = self.mode();
        self.skip();
        let parameters = self.entries(Bar, &[Comma], false, &Self::lparam)?;
        self.expect(Bar)?;
        let parameters = self.limited(&parameters, MAX_PARTS, "parameters")?;
        let body = self.deeper(|parser| {
            if parser.kind() == Some(LeftBrace) { parser.block() } else { parser.expr() }
        })?;
        Ok(self.expression(Expression::Lambda { mode, parameters, body }, start))
    }

    fn lparam(&mut self) -> Parsed {
        let start = self.here();
        let mode = self.mode();
        let name = self.name()?;
        let declared = if self.eat(Colon) { Some(self.r#type()?) } else { None };
        Ok(self.add(Node::Parameter { mode, name, declared, default: None }, start))
    }

    pub(crate) fn range_expr(&mut self) -> Parsed {
        let start = self.here();
        let first = self.binary(0)?;
        if !matches!(self.kind(), Some(DotDot | DotDotEqual)) {
            return Ok(first);
        }
        self.range_from(start, first)
    }

    fn range_from(&mut self, start: Span, first: NodeId) -> Parsed {
        let inclusive = self.kind() == Some(DotDotEqual);
        self.skip();
        let last = Some(self.binary(0)?);
        Ok(self.expression(Expression::Range { first: Some(first), last, inclusive }, start))
    }

    /// Reads operators of one level of [`LEVELS`] and of all tighter ones.
    fn binary(&mut self, level: usize) -> Parsed {
        let start = self.here();
        if level == COMPARISON_LEVEL && self.kind() == Some(Not) {
            self.skip();
            let operand = self.deeper(|parser| parser.binary(COMPARISON_LEVEL))?;
            return Ok(self.expression(Expression::Unary { operator: Not, operand }, start));
        }
        let Some(operators) = LEVELS.get(level) else { return self.unary() };
        let mut left = self.binary(level + 1)?;
        let mut deepest = self.deepest;
        let mut compared = false;
        while let Some(operator) = self.kind().filter(|kind| operators.contains(kind)) {
            if compared {
                let here = self.here();
                let message = "comparisons cannot be chained".to_string();
                return Err(self.report(Code::E0104, here, message));
            }
            compared = level == COMPARISON_LEVEL;
            deepest = self.one_step(deepest)?;
            self.skip();
            let right = self.binary(level + 1)?;
            deepest = deepest.max(self.deepest);
            left = self.expression(Expression::Binary { operator, left, right }, start);
        }
        self.deepest = deepest;
        Ok(left)
    }

    fn unary(&mut self) -> Parsed {
        let start = self.here();
        let Some(operator @ (Minus | Tilde | Freeze | Thaw)) = self.kind() else {
            return self.postfix();
        };
        self.skip();
        let operand = self.deeper(Self::unary)?;
        Ok(self.expression(Expression::Unary { operator, operand }, start))
    }

    fn postfix(&mut self) -> Parsed {
        let start = self.here();
        let mut object = self.primary()?;
        let mut deepest = self.deepest;
        while let Some(Dot | Question | LeftParen | LeftBracket) = self.kind() {
            deepest = self.one_step(deepest)?;
            let next = match self.kind() {
                Some(LeftParen) => {
                    let arguments = self.args()?;
                    Expression::Call { function: object, arguments }
                }
                Some(LeftBracket) => {
                    let entries = self.within([LeftBracket, RightBracket], |parser| {
                        let mut entries = vec![parser.barg()?];
                        if parser.eat(Comma) {
                            entries.extend(parser.entries(
                                RightBracket,
                                &[Comma],
                                true,
                                &Self::barg,
                            )?);
                        }
                        Ok(entries)
                    })?;
                    Expression::Bracket { object, arguments: self.tree.add_list(&entries) }
                }
                Some(Dot) => {
                    self.skip();
                    let name = if self.kind() == Some(Int) { self.skip() } else { self.name()? };
                    Expression::Field { object, name }
                }
                _ => {
                    self.skip();
                    Expression::Try(object)
                }
            };
            deepest = deepest.max(self.deepest);
            object = self.expression(next, start);
        }
        self.deepest = deepest;
        Ok(object)
    }

    /// `(a, name: mut b)`
    pub(crate) fn args(&mut self) -> Parsed<List> {
        let entries = self.within([LeftParen, RightParen], |parser| {
            parser.entries(RightParen, &[Comma], true, &Self::arg)
        })?;
        self.limited(&entries, MAX_PARTS, "arguments")
    }

    fn arg(&mut self) -> Parsed {
        let start = self.here();
        let name = self.name_before_colon();
        let mode = if self.is_marked_lambda() { Mode::Read } else { self.mode() };
        let value = if mode == Mode::Read { self.expr()? } else { self.range_expr()? };
        Ok(self.add(Node::Argument { name, mode, value }, start))
    }

    /// What stands in the brackets after a value: an index, a part of a range, or a type.
    fn barg(&mut self) -> Parsed {
        let start = self.here();
        match self.kind() {
            Some(Ice | Dyn | Fn | Once | Extern) => return self.r#type(),
            Some(DotDot) => {
                self.skip();
                let is_open = matches!(self.kind(), Some(Comma | RightBracket));
                let last = if is_open { None } else { Some(self.binary(0)?) };
                return Ok(self
                    .expression(Expression::Range { first: None, last, inclusive: false }, start));
            }
            Some(DotDotEqual) => {
                self.skip();
                let last = Some(self.binary(0)?);
                return Ok(self
                    .expression(Expression::Range { first: None, last, inclusive: true }, start));
            }
            Some(Bar) => return self.lambda(),
            _ if self.is_marked_lambda() => return self.lambda(),
            _ => {}
        }
        let first = self.binary(0)?;
        match (self.kind(), self.kind_after(1)) {
            (Some(DotDot), Some(Comma | RightBracket)) => {
                self.skip();
                let first = Some(first);
                Ok(self
                    .expression(Expression::Range { first, last: None, inclusive: false }, start))
            }
            (Some(DotDot | DotDotEqual), _) => self.range_from(start, first),
            _ => Ok(first),
        }
    }

    fn primary(&mut self) -> Parsed {
        let start = self.here();
        self.deepest = self.depth;
        let node = match self.kind() {
            Some(Int | Float | Text | Char | True | False) => {
                self.skip();
                Expression::Literal
            }
            Some(Name | SelfWord) => {
                self.skip();
                Expression::Name
            }
            Some(LeftParen) => self.parentheses()?,
            Some(LeftBracket) => {
                let entries = self.within([LeftBracket, RightBracket], |parser| {
                    parser.entries(RightBracket, &[Comma], true, &Self::expr)
                })?;
                Expression::List(self.tree.add_list(&entries))
            }
            Some(If) => return self.if_expr(),
            Some(Match) => self.match_expr()?,
            Some(Loop | Unsafe | Do) => {
                let word = self.kind().unwrap_or(Do);
                self.skip();
                Expression::Block { word, name: None, body: self.block()? }
            }
            Some(Arena | Tasks) => {
                let word = self.kind().unwrap_or(Tasks);
                self.skip();
                let name = Some(self.name()?);
                Expression::Block { word, name, body: self.block()? }
            }
            _ => return Err(self.fail("an expression")),
        };
        Ok(self.expression(node, start))
    }

    /// `()`, `(a)` or `(a, b)`
    fn parentheses(&mut self) -> Parsed<Expression> {
        let entries = self.within([LeftParen, RightParen], |parser| {
            if parser.kind() == Some(RightParen) {
                return Ok(Vec::new());
            }
            let mut entries = vec![parser.expr()?];
            if parser.eat(Comma) {
                entries.push(parser.expr()?);
                if parser.eat(Comma) {
                    entries.extend(parser.entries(RightParen, &[Comma], true, &Self::expr)?);
                }
            }
            Ok(entries)
        })?;
        if let [only] = entries[..] {
            return Ok(Expression::Group(only));
        }
        Ok(Expression::Tuple(self.limited(&entries, MAX_PARTS, "parts in this tuple")?))
    }

    fn if_expr(&mut self) -> Parsed {
        let start = self.here();
        let (condition, body) = self.branch()?;
        let mut deepest = self.deepest;
        let mut more = Vec::new();
        let mut otherwise = None;
        while otherwise.is_none() && self.kind() == Some(Else) {
            deepest = self.one_step(deepest)?;
            self.skip();
            if self.kind() == Some(If) {
                let start = self.here();
                let (condition, body) = self.branch()?;
                more.push((start, condition, body));
            } else {
                otherwise = Some(self.block()?);
            }
            deepest = deepest.max(self.deepest);
        }
        self.deepest = deepest;
        // `else if` is an `if` inside the `else`, so the last one is finished first.
        for (start, condition, body) in more.into_iter().rev() {
            otherwise = Some(self.expression(Expression::If { condition, body, otherwise }, start));
        }
        Ok(self.expression(Expression::If { condition, body, otherwise }, start))
    }

    /// `if`, a condition and a block.
    fn branch(&mut self) -> Parsed<(NodeId, NodeId)> {
        self.skip();
        let condition = self.cond()?;
        let deepest = self.deepest;
        let body = self.block()?;
        self.deepest = deepest.max(self.deepest);
        Ok((condition, body))
    }

    fn cond(&mut self) -> Parsed {
        let start = self.here();
        if !self.eat(Let) {
            return self.expr();
        }
        let pattern = self.pattern()?;
        self.expect(Equal)?;
        let (mode, subject) = self.subject()?;
        Ok(self.expression(Expression::Matches { pattern, mode, subject }, start))
    }

    pub(crate) fn subject(&mut self) -> Parsed<(Mode, NodeId)> {
        if self.is_marked_lambda() {
            return Ok((Mode::Read, self.lambda()?));
        }
        let mode = self.mode();
        Ok((mode, if mode == Mode::Read { self.expr()? } else { self.range_expr()? }))
    }

    fn match_expr(&mut self) -> Parsed<Expression> {
        self.skip();
        let (mode, subject) = self.subject()?;
        let mut deepest = self.deepest;
        let arms = self.within([LeftBrace, RightBrace], |parser| {
            let mut arms = vec![parser.match_arm()?];
            deepest = deepest.max(parser.deepest);
            while matches!(parser.kind(), Some(Comma | Semicolon)) {
                parser.skip();
                if parser.kind() == Some(RightBrace) {
                    break;
                }
                arms.push(parser.match_arm()?);
                deepest = deepest.max(parser.deepest);
            }
            Ok(arms)
        })?;
        self.deepest = deepest;
        Ok(Expression::Match { mode, subject, arms: self.tree.add_list(&arms) })
    }

    fn match_arm(&mut self) -> Parsed {
        let start = self.here();
        self.deepest = self.depth;
        let pattern = self.pattern()?;
        let guard = if self.eat(If) { Some(self.expr()?) } else { None };
        let mut deepest = self.deepest;
        self.expect(FatArrow)?;
        let body = match self.kind() {
            Some(LeftBrace) => self.block()?,
            Some(Return | Fail | Break | Continue) => self.jump()?,
            _ => self.expr()?,
        };
        deepest = deepest.max(self.deepest);
        self.deepest = deepest;
        Ok(self.add(Node::Arm { pattern, guard, body }, start))
    }

    /// Adds an expression that began at `start`.
    pub(crate) fn expression(&mut self, node: Expression, start: Span) -> NodeId {
        self.add(Node::Expression(node), start)
    }

    /// Whether something can stand left of `=`, or of `+=` and the like.
    pub(crate) fn is_place(&self, id: NodeId, may_be_tuple: bool) -> bool {
        use Expression::{Bracket, Call, Field, Name, Tuple};
        match *self.tree.node(id) {
            Node::Expression(Name | Field { .. } | Bracket { .. } | Call { .. }) => true,
            Node::Expression(Tuple(parts)) => {
                let parts = self.tree.list(parts);
                may_be_tuple
                    && !parts.is_empty()
                    && parts.iter().all(|&part| self.is_place(part, true))
            }
            _ => false,
        }
    }
}
