//! Blocks, statements, expressions, types and patterns, and the lists inside brackets.

use ice_syntax::{
    Expression, FunctionKind, List, Node, NodeId, Pattern, Statement, TokenKind, Type,
};

use crate::builder::Builder;
use crate::doc::Doc;
use crate::items::Braces;

use TokenKind::{
    Ampersand, And, BangEqual, Bar, Caret, Colon, Comma, EqualEqual, Greater, GreaterEqual, Int,
    Less, LessEqual, Minus, MinusBar, MinusPercent, Mut, Or, Plus, PlusBar, PlusPercent, ShiftLeft,
    ShiftRight, Take,
};

/// How tightly an operator binds, as in the grammar. A chain of one level is broken at all its operators.
fn level(operator: TokenKind) -> u8 {
    match operator {
        Or => 0,
        And => 1,
        EqualEqual | BangEqual | Less | LessEqual | Greater | GreaterEqual => 2,
        Bar => 3,
        Caret => 4,
        Ampersand => 5,
        ShiftLeft | ShiftRight => 6,
        Plus | Minus | PlusPercent | MinusPercent | PlusBar | MinusBar => 7,
        // `*`, `/`, `%` and their kinds.
        _ => 8,
    }
}

impl<'a> Builder<'a> {
    pub(crate) fn node(&mut self, id: NodeId) {
        self.node_in(id, true);
    }

    /// Any node of the tree. With `grouped` unset, a group around a block decides about its lines.
    fn node_in(&mut self, id: NodeId, grouped: bool) {
        let tree = self.tree;
        match tree.node(id) {
            Node::Item { attributes, public, item } => self.item(*attributes, *public, item),
            Node::Attribute { arguments, .. } => self.attribute(*arguments),
            Node::Field { attributes, public, declared, .. } => {
                self.field(*attributes, *public, *declared);
            }
            Node::Case { fields, .. } => self.case(*fields),
            Node::Arm { pattern, guard, body } => self.arm(*pattern, *guard, *body),
            Node::Block { statements, is_closed } => {
                // An empty block stays `{ }` also in an `if` whose other blocks are broken.
                let broken = self.broken_block == Some(id) && !tree.list(*statements).is_empty();
                let forced = broken || !self.stays(id);
                let headed = self.headed_block == Some(id);
                let braces = Braces { forced, grouped, headed, comma: None, closed: *is_closed };
                self.statements(*statements, braces);
            }
            Node::Expression(node) => self.expression(id, node),
            Node::Statement(node) => self.statement(node),
            Node::Type(node) => self.r#type(node),
            Node::Pattern(node) => self.pattern(node),
            Node::Parameter { declared, default, .. } => self.parameter(*declared, *default),
            Node::Argument { value, .. } => self.argument(*value),
            Node::PatternArgument { pattern: inner, .. }
            | Node::CaseField { declared: inner, .. } => self.maybe_named(*inner),
            Node::TypeParameter { declared, .. } => {
                self.mode();
                self.node(*declared);
            }
            Node::Generic { bounds, constant, .. } => self.generic(*bounds, *constant),
            Node::Lent { declared, from, .. } => self.lent(*declared, *from),
            // A name. A file without a mistake has no other node.
            Node::Name | Node::TextPart | Node::Error => self.write(),
        }
    }

    /// `mut` or `take`, if it stands here.
    fn mode(&mut self) {
        if self.next_is(Mut) || self.next_is(Take) {
            self.word();
        }
    }

    /// `name: value`, or only the value.
    fn maybe_named(&mut self, value: NodeId) {
        if self.kind_after(1) == Some(Colon) {
            self.write();
            self.word();
        }
        self.node(value);
    }

    fn argument(&mut self, value: NodeId) {
        if self.kind_after(1) == Some(Colon) {
            self.write();
            self.word();
        }
        // The mode of a closure belongs to it.
        if self.start_of(0) < self.tree.span(value).start as usize {
            self.mode();
        }
        self.node(value);
    }

    fn parameter(&mut self, declared: Option<NodeId>, default: Option<NodeId>) {
        self.mode();
        self.write();
        self.declared(declared);
        if let Some(default) = default {
            self.space();
            self.write();
            self.assigned(|builder| builder.node(default));
        }
    }

    fn generic(&mut self, bounds: List, constant: Option<NodeId>) {
        if constant.is_some() {
            self.word();
        }
        self.write();
        self.declared(constant);
        self.bounds(bounds);
    }

    pub(crate) fn generics(&mut self, generics: List) {
        let generics = self.tree.list(generics);
        if !generics.is_empty() {
            self.list(generics, true);
        }
    }

    fn lent(&mut self, declared: NodeId, from: List) {
        while self.start_of(0) < self.tree.span(declared).start as usize {
            self.word();
        }
        self.node(declared);
        for &name in self.tree.list(from) {
            if self.next_is(Comma) {
                self.word();
            } else {
                self.space();
                self.word();
            }
            self.node(name);
        }
    }

    /// The brackets that start here and the entries inside. One line if they fit, otherwise one line for each.
    pub(crate) fn list(&mut self, entries: &'a [NodeId], trailing: bool) {
        // A list as the last argument stays on the line of the call, and so does what ends with a closure with braces.
        let is_list =
            |id: NodeId| matches!(self.tree.node(id), Node::Expression(Expression::List(_)));
        let last = entries.last().and_then(|&last| self.argument_value(last));
        let list = last.is_some_and(is_list);
        let hugs = list || last.is_some_and(|value| self.ends_with_closure(value));
        self.write();
        if entries.is_empty() && !self.has_comment_before_next() {
            self.write();
            return;
        }
        let open = self.open();
        self.bracket(Doc::Bracket, |builder| {
            builder.entries(entries, trailing, list);
            builder.line(Doc::SoftLine);
            builder.write();
        });
        self.close_group(open, false, hugs);
    }

    /// The entries between the brackets of a list.
    fn entries(&mut self, entries: &[NodeId], trailing: bool, list: bool) {
        self.nest(|builder| {
            for (index, &entry) in entries.iter().enumerate() {
                builder.line(if index == 0 { Doc::SoftLine } else { Doc::Line });
                if index > 0 {
                    builder.gap();
                }
                let is_last = index + 1 == entries.len();
                if is_last && list {
                    builder.comments_before_next();
                    builder.body(|builder| builder.node(entry));
                } else {
                    builder.node(entry);
                }
                builder.skip_separators();
                if !is_last {
                    builder.add_text(",");
                } else if trailing {
                    builder.push(Doc::IfBroken(","));
                }
            }
            builder.last_comments(entries.is_empty());
        });
    }

    /// The value of an argument of a call.
    fn argument_value(&self, entry: NodeId) -> Option<NodeId> {
        match *self.tree.node(entry) {
            Node::Argument { value, .. } => Some(value),
            _ => None,
        }
    }

    /// Whether an expression ends with a closure with braces on the line of its call, such as `a == f(|x| { x })?`.
    fn ends_with_closure(&self, id: NodeId) -> bool {
        let mut id = id;
        loop {
            id = match self.tree.node(id) {
                Node::Expression(Expression::Lambda { body, .. }) => return self.has_block(*body),
                Node::Expression(Expression::Call { arguments, .. }) => {
                    let last = self.tree.list(*arguments).last();
                    match last.and_then(|&last| self.argument_value(last)) {
                        Some(value) => value,
                        None => return false,
                    }
                }
                Node::Expression(
                    Expression::Binary { right: last, .. }
                    | Expression::Unary { operand: last, .. }
                    | Expression::Range { last: Some(last), .. }
                    | Expression::Try(last)
                    | Expression::Group(last),
                ) => *last,
                _ => return false,
            };
        }
    }

    /// Whether the body of a closure has braces, or is an expression with a block.
    fn has_block(&self, body: NodeId) -> bool {
        match self.tree.node(body) {
            Node::Expression(Expression::Lambda { body, .. }) => self.has_block(*body),
            Node::Block { .. }
            | Node::Expression(
                Expression::Block { .. } | Expression::If { .. } | Expression::Match { .. },
            ) => true,
            _ => false,
        }
    }

    pub(crate) fn arguments(&mut self, arguments: List) {
        self.list(self.tree.list(arguments), true);
    }

    pub(crate) fn block(&mut self, id: NodeId, grouped: bool) {
        self.node_in(id, grouped);
    }

    fn statements(&mut self, statements: List, braces: Braces) {
        let statements = self.tree.list(statements);
        self.braced(statements.len(), braces, &|builder, index| {
            let line = if index == 0 { Doc::Line } else { Doc::HardLine };
            builder.separate(line, index == 0, false);
            builder.node(statements[index]);
        });
    }

    /// Whether a block was on one line and holds at most one statement.
    fn stays(&self, block: NodeId) -> bool {
        let span = self.tree.span(block);
        let one_line = !self.text[span.start as usize..span.end as usize].contains('\n');
        // `{ }` is on one line wherever its braces stood.
        matches!(self.tree.node(block), Node::Block { statements, .. }
            if self.tree.list(*statements).is_empty()
                || (one_line && self.tree.list(*statements).len() == 1))
    }

    fn statement(&mut self, node: &Statement) {
        match *node {
            Statement::Let { pattern, declared, value, otherwise, .. } => {
                self.word();
                self.node(pattern);
                self.declared(declared);
                self.space();
                self.write();
                self.assigned(|builder| {
                    // `view`, `mut view`, `mut` or `take`.
                    while builder.start_of(0) < builder.tree.span(value).start as usize {
                        builder.word();
                    }
                    builder.node(value);
                });
                if let Some(otherwise) = otherwise {
                    self.before_else();
                    self.word();
                    self.block(otherwise, true);
                }
            }
            Statement::Var { declared, value, .. } => {
                self.word();
                self.write();
                self.declared(declared);
                self.space();
                self.write();
                self.assigned(|builder| builder.node(value));
            }
            Statement::Assign { place, value, .. } => {
                self.node(place);
                self.space();
                self.write();
                self.assigned(|builder| builder.node(value));
            }
            Statement::Jump { value, .. } => {
                self.write();
                if let Some(value) = value {
                    self.space();
                    self.node(value);
                }
            }
            Statement::Defer(body) => {
                self.word();
                self.block(body, true);
            }
            Statement::While { condition, body } => {
                self.push(Doc::Head);
                self.word();
                self.condition(|builder| builder.node(condition));
                self.space();
                self.block_after_head(body, true);
                self.push(Doc::HeadEnd);
            }
            Statement::For { parallel, mutable, pattern, changes, over, body } => {
                self.push(Doc::Head);
                for _ in 0..u8::from(parallel) + u8::from(mutable) + 1 {
                    self.word();
                }
                self.condition(|builder| {
                    builder.node(pattern);
                    builder.space();
                    builder.word();
                    if changes {
                        builder.word();
                    }
                    builder.node(over);
                });
                self.space();
                self.block_after_head(body, true);
                self.push(Doc::HeadEnd);
            }
        }
    }

    fn expression(&mut self, id: NodeId, node: &'a Expression) {
        match *node {
            // A text with `${...}` is one token.
            Expression::Literal | Expression::Name | Expression::Text(_) => self.write(),
            Expression::Group(inner) => {
                self.write();
                self.around(inner);
            }
            Expression::Tuple(entries) | Expression::List(entries) => {
                self.list(self.tree.list(entries), true);
            }
            Expression::Lambda { parameters, body, .. } => self.lambda(parameters, body),
            Expression::Range { first, last, .. } => self.range(first, last),
            Expression::Binary { operator, left, right } => self.binary(operator, left, right),
            Expression::Unary { operator, operand } => {
                if matches!(operator, Minus | TokenKind::Tilde) {
                    self.write();
                } else {
                    self.word();
                }
                self.node(operand);
            }
            Expression::Field { object, .. } | Expression::Bracket { object, .. } => {
                self.postfix(id, node, object);
            }
            Expression::Try(inner) => self.postfix(id, node, inner),
            Expression::Call { function, .. } => self.postfix(id, node, function),
            Expression::If { condition, body, otherwise } => {
                self.if_chain(condition, body, otherwise);
            }
            Expression::Matches { pattern, subject, .. } => {
                self.word();
                self.node(pattern);
                self.space();
                self.write();
                self.assigned(|builder| builder.subject(subject));
            }
            Expression::Match { subject, arms, .. } => self.match_expression(subject, arms),
            Expression::Block { name, body, .. } => {
                self.word();
                if name.is_some() {
                    self.word();
                }
                self.block(body, true);
            }
        }
    }

    /// What stands between brackets around one thing, and the closing bracket.
    fn around(&mut self, inner: NodeId) {
        self.bracket(Doc::Aligned, |builder| {
            builder.node(inner);
            if builder.has_comment_before_next() {
                builder.last_comments(false);
                builder.push(Doc::HardLine);
            }
            builder.write();
        });
    }

    /// A block whose `}` stands under the first line of its head.
    fn block_after_head(&mut self, body: NodeId, grouped: bool) {
        self.headed_block = Some(body);
        self.block(body, grouped);
    }

    /// A value, with the `mut` or `take` before it.
    fn subject(&mut self, subject: NodeId) {
        if self.start_of(0) < self.tree.span(subject).start as usize {
            self.word();
        }
        self.node(subject);
    }

    fn lambda(&mut self, parameters: List, body: NodeId) {
        self.mode();
        self.write();
        for (index, &parameter) in self.tree.list(parameters).iter().enumerate() {
            if index > 0 {
                self.word();
            }
            self.node(parameter);
        }
        self.write();
        self.space();
        self.body(|builder| builder.node(body));
    }

    /// `a..b`, which can be broken after the dots if both sides are there.
    fn range(&mut self, first: Option<NodeId>, last: Option<NodeId>) {
        self.comments_before_next();
        let open = self.open();
        if let Some(first) = first {
            self.node(first);
        }
        self.write();
        self.nest(|builder| {
            if let Some(last) = last {
                if first.is_some() {
                    builder.line(Doc::SoftLine);
                }
                builder.node(last);
            }
        });
        let ends_open = last.is_some_and(|last| self.ends_with_closure(last));
        self.close_group(open, false, ends_open);
    }

    fn binary(&mut self, operator: TokenKind, left: NodeId, right: NodeId) {
        let mut first = left;
        let mut rights = vec![right];
        while let Node::Expression(Expression::Binary { operator: inner, left, right }) =
            *self.tree.node(first)
        {
            if level(inner) != level(operator) {
                break;
            }
            rights.push(right);
            first = left;
        }
        self.comments_before_next();
        let open = self.open();
        self.node(first);
        self.nest(|builder| {
            for &right in rights.iter().rev() {
                builder.space();
                builder.write();
                builder.line(Doc::Line);
                builder.node(right);
            }
        });
        let ends_open = self.ends_with_closure(rights[0]);
        self.close_group(open, false, ends_open);
    }

    /// Names, calls, indexes and `?` after a value. Two or more calls can be broken before each `.name(`.
    fn postfix(&mut self, id: NodeId, node: &'a Expression, object: NodeId) {
        let tree = self.tree;
        let mut links = vec![node];
        let mut head = object;
        while let Node::Expression(
            link @ (Expression::Field { object: next, .. }
            | Expression::Bracket { object: next, .. }
            | Expression::Call { function: next, .. }
            | Expression::Try(next)),
        ) = tree.node(head)
        {
            links.push(link);
            head = *next;
        }
        links.reverse();
        let calls = links.iter().filter(|link| matches!(link, Expression::Call { .. })).count();
        // A `.name` that is called, perhaps after type arguments.
        let mut is_method = vec![false; links.len()];
        let mut is_called = false;
        for (index, link) in links.iter().enumerate().rev() {
            match link {
                Expression::Call { .. } => is_called = true,
                Expression::Field { .. } => is_method[index] = std::mem::take(&mut is_called),
                _ => {}
            }
        }
        // Where the first line of a broken chain starts.
        let first_method = is_method.iter().position(|&is_method| is_method);
        let first_method = first_method.filter(|_| calls > 1);
        self.comments_before_next();
        let open = first_method.map(|_| self.open());
        self.node(head);
        let (before, after) = links.split_at(first_method.unwrap_or(links.len()));
        for link in before {
            self.link(link);
        }
        if let Some(open) = open {
            self.nest(|builder| {
                for (link, &is_method) in after.iter().zip(&is_method[before.len()..]) {
                    if is_method {
                        builder.line(Doc::SoftLine);
                    }
                    builder.link(link);
                }
            });
            let ends_open = self.ends_with_closure(id);
            self.close_group(open, false, ends_open);
        }
    }

    fn link(&mut self, link: &Expression) {
        match *link {
            Expression::Field { .. } => {
                // `x.0 .1` must not become a number.
                if self.last_kind() == Some(Int) && self.kind_after(1) == Some(Int) {
                    self.space();
                }
                self.write_all(2);
            }
            Expression::Call { arguments, .. } => self.arguments(arguments),
            Expression::Bracket { arguments, .. } => {
                self.list(self.tree.list(arguments), true);
            }
            _ => self.write(),
        }
    }

    /// `if`, `else if` and `else`. The blocks of an `if` with `else` are all on one line or all broken.
    fn if_chain(&mut self, condition: NodeId, body: NodeId, otherwise: Option<NodeId>) {
        let mut branches = vec![(condition, body)];
        let mut last = otherwise;
        while let Some(Node::Expression(Expression::If { condition, body, otherwise })) =
            last.map(|id| self.tree.node(id))
        {
            branches.push((*condition, *body));
            last = *otherwise;
        }
        let bodies = branches.iter().map(|&(_, body)| body).chain(last);
        self.comments_before_next();
        let end = bodies.clone().last().map_or(0, |body| self.tree.span(body).end as usize);
        // One block alone decides for itself, after all that stands before it.
        let several = bodies.clone().count() > 1;
        let broken = several && bodies.clone().any(|body| self.must_break(body));
        let together = several && !broken && !self.has_comment_before(end);
        let open = together.then(|| self.open());
        self.push(Doc::Head);
        // The line breaks inside the blocks, not those in the conditions.
        let mut inside = 0;
        let mut block = |builder: &mut Self, body: NodeId| {
            let before = builder.breaks;
            builder.broken_block = broken.then_some(body);
            builder.block_after_head(body, !together);
            inside += builder.breaks - before;
        };
        for (index, &(condition, body)) in branches.iter().enumerate() {
            if index > 0 {
                self.before_else();
                self.word();
            }
            self.word();
            self.condition(|builder| builder.node(condition));
            self.space();
            block(self, body);
        }
        if let Some(last) = last {
            self.before_else();
            self.word();
            block(self, last);
        }
        self.push(Doc::HeadEnd);
        if let Some(open) = open {
            self.close_group(open, inside > 0, false);
        }
    }

    /// Whether a block with something inside cannot be on one line, whatever its width.
    fn must_break(&self, block: NodeId) -> bool {
        let span = self.tree.span(block);
        self.has_comment_between(span.start as usize, span.end as usize) || !self.stays(block)
    }

    /// `else` and `otherwise` stand on the line of what is before them, unless a comment ends it.
    fn before_else(&mut self) {
        if self.has_comment_before_next() {
            self.line(Doc::HardLine);
        } else {
            self.space();
        }
    }

    fn match_expression(&mut self, subject: NodeId, arms: List) {
        self.push(Doc::Head);
        self.word();
        self.condition(|builder| builder.subject(subject));
        self.space();
        let arms = self.tree.list(arms);
        let forced = self.is_over_lines();
        let braces =
            Braces { forced, grouped: true, headed: true, comma: Some(","), closed: false };
        self.braced(arms.len(), braces, &|builder, index| {
            builder.separate(Doc::Line, index == 0, false);
            builder.node(arms[index]);
        });
        self.push(Doc::HeadEnd);
    }

    fn arm(&mut self, pattern: NodeId, guard: Option<NodeId>, body: NodeId) {
        self.node(pattern);
        if let Some(guard) = guard {
            self.space();
            self.word();
            self.node(guard);
        }
        self.space();
        self.write();
        self.assigned(|builder| builder.node(body));
    }

    fn r#type(&mut self, node: &Type) {
        match *node {
            Type::Number => self.write(),
            Type::Path { path, arguments } => {
                self.path(path);
                let arguments = self.tree.list(arguments);
                if !arguments.is_empty() {
                    self.list(arguments, true);
                }
            }
            Type::Sequence(entry) => {
                self.write();
                self.around(entry);
            }
            Type::Ice(inner) | Type::Dyn(inner) => {
                self.word();
                self.node(inner);
            }
            Type::Tuple(parts) => self.list(self.tree.list(parts), true),
            Type::Function { kind, parameters, result } => {
                match kind {
                    FunctionKind::Normal => {}
                    FunctionKind::Once => self.word(),
                    FunctionKind::Extern(_) => {
                        self.word();
                        self.word();
                    }
                }
                self.write();
                self.list(self.tree.list(parameters), false);
                if let Some(result) = result {
                    self.space();
                    self.word();
                    self.node(result);
                }
            }
        }
    }

    /// `a.b.C`
    fn path(&mut self, path: List) {
        self.write_all(self.tree.list(path).len() * 2 - 1);
    }

    fn pattern(&mut self, node: &Pattern) {
        match *node {
            Pattern::Any => self.write(),
            Pattern::Literal => {
                if self.next_is(Minus) {
                    self.write();
                }
                self.write();
            }
            Pattern::Path { path, arguments } => {
                self.path(path);
                if let Some(arguments) = arguments {
                    self.list(self.tree.list(arguments), true);
                }
            }
            Pattern::Tuple(parts) => self.list(self.tree.list(parts), false),
            Pattern::Or(choices) => {
                let choices = self.tree.list(choices);
                self.comments_before_next();
                let open = self.open();
                self.node(choices[0]);
                self.nest(|builder| {
                    for &choice in &choices[1..] {
                        builder.space();
                        builder.write();
                        builder.line(Doc::Line);
                        builder.node(choice);
                    }
                });
                self.close_group(open, false, false);
            }
        }
    }
}
