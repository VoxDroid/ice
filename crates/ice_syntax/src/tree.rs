//! The syntax tree of a file: one array of nodes that name each other by number.

use ice_base::Span;

use crate::TokenKind;

/// A node of one [`Tree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

/// Several nodes of one [`Tree`], in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct List {
    start: u32,
    length: u32,
}

/// How a value is passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Only read.
    Read,
    /// `mut`
    Mut,
    /// `take`
    Take,
}

/// A piece of the program. Names and literals are places in the source text.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Node {
    /// A name, such as one part of a path. `self` is one too.
    Name,
    /// Something that could not be read. The reason has been reported, so later stages say nothing about it.
    Error,
    /// What stands in a text before, between or after `${...}`, as it is written, with its escapes.
    TextPart,
    /// Something at the top of a file, in a trait or in an `impl`.
    Item { attributes: List, public: bool, item: Item },
    /// `@name(...)`
    Attribute { name: Span, arguments: List },
    /// `T: A + B`, or `const N: Int` if `constant` is set.
    Generic { name: Span, bounds: List, constant: Option<NodeId> },
    /// A parameter of a function. `self` has no type.
    Parameter { mode: Mode, name: Span, declared: Option<NodeId>, default: Option<NodeId> },
    /// `maybe mut view T from a, b` and `each view T from a`. `each T` has an empty `from`.
    Lent { maybe: bool, each: bool, mutable: bool, view: bool, declared: NodeId, from: List },
    /// A field of a struct.
    Field { attributes: List, public: bool, name: Span, declared: NodeId },
    /// A case of an enum.
    Case { name: Span, fields: List },
    /// A field of a case, with or without a name.
    CaseField { name: Option<Span>, declared: NodeId },
    /// A parameter of a function type.
    TypeParameter { mode: Mode, declared: NodeId },
    /// A type.
    Type(Type),
    /// A pattern.
    Pattern(Pattern),
    /// One entry in the brackets of a pattern.
    PatternArgument { name: Option<Span>, pattern: NodeId },
    /// A value for a parameter, or an entry of an attribute.
    Argument { name: Option<Span>, mode: Mode, value: NodeId },
    /// One case of a `match`.
    Arm { pattern: NodeId, guard: Option<NodeId>, body: NodeId },
    /// `{ ... }`. `is_closed` means that a `;` written by hand follows an expression at the end, so the block has no
    /// value.
    Block { statements: List, is_closed: bool },
    /// A statement. An expression alone is one too, and has no node of its own.
    Statement(Statement),
    /// An expression.
    Expression(Expression),
}

/// What a `let` does with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LetValue {
    /// `let v = view p`
    View,
    /// `let v = mut view p`
    MutView,
    /// `let P = x`, and with `otherwise` also `take x` and `mut x`.
    Passed(Mode),
}

/// A statement.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Statement {
    Let {
        pattern: NodeId,
        declared: Option<NodeId>,
        kind: LetValue,
        value: NodeId,
        otherwise: Option<NodeId>,
    },
    Var {
        name: Span,
        declared: Option<NodeId>,
        value: NodeId,
    },
    /// `place = value`, `place += value` and so on.
    Assign {
        operator: TokenKind,
        place: NodeId,
        value: NodeId,
    },
    /// `return`, `fail`, `yield`, `break` or `continue`.
    Jump {
        word: TokenKind,
        value: Option<NodeId>,
    },
    Defer(NodeId),
    While {
        condition: NodeId,
        body: NodeId,
    },
    /// `changes` stands for the `mut` after `in`.
    For {
        parallel: bool,
        mutable: bool,
        pattern: NodeId,
        changes: bool,
        over: NodeId,
        body: NodeId,
    },
}

/// An expression.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Expression {
    Literal,
    /// `"a ${b} c"`: each part is a [`Node::TextPart`] or an expression.
    Text(List),
    /// A name or `self`.
    Name,
    /// `(a)`
    Group(NodeId),
    /// `(a, b)`, and `()` for the value of `Unit`.
    Tuple(List),
    /// `[a, b]`
    List(List),
    Lambda {
        mode: Mode,
        parameters: List,
        body: NodeId,
    },
    Range {
        first: Option<NodeId>,
        last: Option<NodeId>,
        inclusive: bool,
    },
    Binary {
        operator: TokenKind,
        left: NodeId,
        right: NodeId,
    },
    /// `not`, `-`, `~`, `freeze` or `thaw`.
    Unary {
        operator: TokenKind,
        operand: NodeId,
    },
    /// `a.name` or `a.0`
    Field {
        object: NodeId,
        name: Span,
    },
    /// `a?`
    Try(NodeId),
    Call {
        function: NodeId,
        arguments: List,
    },
    /// `a[...]`: an index, a slice or type arguments. Only the types tell which.
    Bracket {
        object: NodeId,
        arguments: List,
    },
    If {
        condition: NodeId,
        body: NodeId,
        otherwise: Option<NodeId>,
    },
    /// `let P = x` as a condition.
    Matches {
        pattern: NodeId,
        mode: Mode,
        subject: NodeId,
    },
    Match {
        mode: Mode,
        subject: NodeId,
        arms: List,
    },
    /// `loop`, `unsafe` and `do`, and with a name `arena` and `tasks`.
    Block {
        word: TokenKind,
        name: Option<Span>,
        body: NodeId,
    },
}

/// Something at the top of a file, in a trait or in an `impl`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Item {
    Use {
        path: List,
        names: Option<List>,
    },
    /// `type Name = T`, and in a trait `type Name: Bound`.
    TypeName {
        name: Span,
        generics: List,
        bounds: List,
        target: Option<NodeId>,
    },
    Static {
        name: Span,
        declared: NodeId,
        value: NodeId,
    },
    Const {
        name: Span,
        declared: NodeId,
        value: NodeId,
    },
    Function {
        abi: Option<Span>,
        constant: bool,
        is_unsafe: bool,
        name: Span,
        generics: List,
        parameters: List,
        result: Option<NodeId>,
        error: Option<NodeId>,
        body: Option<NodeId>,
    },
    Struct {
        copy: bool,
        name: Span,
        generics: List,
        fields: List,
    },
    Enum {
        copy: bool,
        name: Span,
        generics: List,
        cases: List,
    },
    Trait {
        name: Span,
        generics: List,
        bounds: List,
        items: List,
    },
    /// `impl first`, or `impl first for target`.
    Impl {
        generics: List,
        first: NodeId,
        target: Option<NodeId>,
        items: List,
    },
    Test {
        name: Span,
        body: NodeId,
    },
    Extern {
        abi: Span,
        functions: List,
    },
}

/// Which functions a function type stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionKind {
    /// `fn`
    Normal,
    /// `once fn`
    Once,
    /// `extern "c" fn`
    Extern(Span),
}

/// A type.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Type {
    /// `a.b.C[T, 4]`
    Path { path: List, arguments: List },
    /// A number as a type argument.
    Number,
    /// `[T]`
    Sequence(NodeId),
    /// `ice T`
    Ice(NodeId),
    /// `dyn Trait`
    Dyn(NodeId),
    /// `(A, B)`
    Tuple(List),
    /// `fn(A) -> B`
    Function { kind: FunctionKind, parameters: List, result: Option<NodeId> },
}

/// A pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the fields are the parts of the grammar rule with the same name")]
pub enum Pattern {
    /// `_`
    Any,
    /// A literal, or `-` and an integer.
    Literal,
    /// A name alone, or a case with its parts.
    Path { path: List, arguments: Option<List> },
    /// `(a, b)`
    Tuple(List),
    /// `a | b`
    Or(List),
}

/// The syntax tree of one file.
#[derive(Debug, Default)]
pub struct Tree {
    nodes: Vec<(Node, Span)>,
    entries: Vec<NodeId>,
    /// The items of the file.
    pub items: List,
}

impl Tree {
    /// Returns a node.
    #[must_use]
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0 as usize].0
    }

    /// Returns the place of a node.
    #[must_use]
    pub fn span(&self, id: NodeId) -> Span {
        self.nodes[id.0 as usize].1
    }

    /// All nodes with their places. A node stands after all of its parts.
    pub fn nodes(&self) -> impl Iterator<Item = (&Node, Span)> {
        self.nodes.iter().map(|(node, span)| (node, *span))
    }

    /// Returns the nodes of a list.
    #[must_use]
    pub fn list(&self, list: List) -> &[NodeId] {
        &self.entries[list.start as usize..][..list.length as usize]
    }

    pub(crate) fn add(&mut self, node: Node, span: Span) -> NodeId {
        self.nodes.push((node, span));
        NodeId(small(self.nodes.len() - 1))
    }

    pub(crate) fn add_list(&mut self, entries: &[NodeId]) -> List {
        let start = small(self.entries.len());
        self.entries.extend(entries);
        List { start, length: small(entries.len()) }
    }
}

/// Each node needs at least one byte of source text, and files are smaller than 4 GiB.
fn small(number: usize) -> u32 {
    u32::try_from(number).expect("a tree has fewer than 2^32 nodes")
}
