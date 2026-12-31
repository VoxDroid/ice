//! Statements and blocks.

use ice_base::Code;

use crate::parser::{Parsed, Parser};
use crate::{LetValue, Mode, Node, NodeId, Statement, TokenKind};

use TokenKind::{
    Break, Colon, Comma, Continue, Defer, Equal, Fail, For, In, LeftBrace, Let, Mut, Otherwise,
    Par, Return, RightBrace, Semicolon, Var, View, While, Yield,
};

/// The operators that change a place.
const ASSIGNMENTS: &[TokenKind] = &[
    Equal,
    TokenKind::PlusEqual,
    TokenKind::MinusEqual,
    TokenKind::StarEqual,
    TokenKind::SlashEqual,
    TokenKind::PercentEqual,
    TokenKind::AmpersandEqual,
    TokenKind::BarEqual,
    TokenKind::CaretEqual,
    TokenKind::ShiftLeftEqual,
    TokenKind::ShiftRightEqual,
];

impl Parser<'_> {
    pub(crate) fn block(&mut self) -> Parsed {
        let start = self.here();
        let mut deepest = self.depth;
        let mut is_closed = false;
        let statements = self.within([LeftBrace, RightBrace], |parser| {
            let mut statements = Vec::new();
            while parser.kind() != Some(RightBrace) {
                parser.deepest = parser.depth;
                statements.push(parser.stmt()?);
                deepest = deepest.max(parser.deepest);
                is_closed = false;
                if parser.kind() != Some(Semicolon) {
                    break;
                }
                let semicolon = parser.skip();
                // One that a line break made does not change the value of the block.
                is_closed = semicolon.start < semicolon.end;
            }
            Ok(statements)
        })?;
        self.deepest = deepest;
        let statements = self.tree.add_list(&statements);
        Ok(self.add(Node::Block { statements, is_closed }, start))
    }

    fn stmt(&mut self) -> Parsed {
        let start = self.here();
        let statement = match self.kind() {
            Some(Let) => self.let_stmt()?,
            Some(Var) => {
                self.skip();
                let name = self.name()?;
                let declared = if self.eat(Colon) { Some(self.r#type()?) } else { None };
                self.expect(Equal)?;
                Statement::Var { name, declared, value: self.expr()? }
            }
            Some(Return | Fail | Break | Continue | Yield) => return self.jump(),
            Some(Defer) => {
                self.skip();
                Statement::Defer(self.block()?)
            }
            Some(While) => {
                self.skip();
                let condition = self.expr()?;
                let deepest = self.deepest;
                let body = self.block()?;
                self.deepest = deepest.max(self.deepest);
                Statement::While { condition, body }
            }
            Some(Par | For) => self.for_stmt()?,
            _ => {
                let place = self.expr()?;
                let Some(operator) = self.kind().filter(|kind| ASSIGNMENTS.contains(kind)) else {
                    return Ok(place);
                };
                if !self.is_place(place, operator == Equal) {
                    let span = self.tree.span(place);
                    let message = "cannot assign to this expression".to_string();
                    return Err(self.report(Code::E0105, span, message));
                }
                self.skip();
                Statement::Assign { operator, place, value: self.expr()? }
            }
        };
        Ok(self.add(Node::Statement(statement), start))
    }

    fn let_stmt(&mut self) -> Parsed<Statement> {
        self.skip();
        let pattern = self.pattern()?;
        let declared = if self.eat(Colon) { Some(self.r#type()?) } else { None };
        self.expect(Equal)?;
        let is_mut_view = self.kind() == Some(Mut) && self.kind_after(1) == Some(View);
        if is_mut_view || self.kind() == Some(View) {
            let kind = if self.eat(Mut) { LetValue::MutView } else { LetValue::View };
            self.skip();
            return Ok(Statement::Let {
                pattern,
                declared,
                kind,
                value: self.expr()?,
                otherwise: None,
            });
        }
        let (mode, value) = self.subject()?;
        let must_check = mode != Mode::Read;
        let otherwise = if must_check || self.kind() == Some(Otherwise) {
            self.expect(Otherwise)?;
            Some(self.block()?)
        } else {
            None
        };
        Ok(Statement::Let { pattern, declared, kind: LetValue::Passed(mode), value, otherwise })
    }

    fn for_stmt(&mut self) -> Parsed<Statement> {
        let parallel = self.eat(Par);
        self.expect(For)?;
        let mutable = self.eat(Mut);
        let pattern = self.pattern()?;
        self.expect(In)?;
        let changes = self.kind() == Some(Mut) && self.kind_after(1) != Some(TokenKind::Bar);
        let over = if changes {
            self.skip();
            self.range_expr()?
        } else {
            self.expr()?
        };
        let deepest = self.deepest;
        let body = self.block()?;
        self.deepest = deepest.max(self.deepest);
        Ok(Statement::For { parallel, mutable, pattern, changes, over, body })
    }

    /// `return`, `fail`, `yield`, `break` and `continue`, as statements and in `match` arms.
    pub(crate) fn jump(&mut self) -> Parsed {
        let start = self.here();
        let word = self.kind().unwrap_or(Continue);
        self.skip();
        let ends = matches!(self.kind(), None | Some(Semicolon | Comma | RightBrace));
        let value: Option<NodeId> = match word {
            Continue => None,
            Return | Break if ends => None,
            _ => Some(self.expr()?),
        };
        Ok(self.add(Node::Statement(Statement::Jump { word, value }), start))
    }
}
