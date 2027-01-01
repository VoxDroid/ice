//! Shows a syntax tree as text, for tests and for comparing it with the grammar.

use ice_base::{FileTable, Span};

use crate::{
    Expression, FunctionKind, Item, LetValue, List, Mode, Node, NodeId, Pattern, Statement,
    TokenKind, Tree, Type,
};

/// Writes a tree in one line for each item. Each node is `(kind parts...)`.
#[must_use]
pub fn dump(tree: &Tree, files: &FileTable) -> String {
    let dumper = Dumper { tree, files };
    tree.list(tree.items).iter().map(|&item| dumper.node(item) + "\n").collect()
}

struct Dumper<'a> {
    tree: &'a Tree,
    files: &'a FileTable,
}

/// Joins what is not empty.
fn form(kind: &str, parts: &[String]) -> String {
    let parts = parts.iter().filter(|part| !part.is_empty()).map(|part| format!(" {part}"));
    format!("({kind}{})", parts.collect::<String>())
}

fn word(is_there: bool, word: &str) -> String {
    if is_there { word.to_string() } else { String::new() }
}

fn mode(mode: Mode) -> String {
    match mode {
        Mode::Read => String::new(),
        Mode::Mut => "mut".to_string(),
        Mode::Take => "take".to_string(),
    }
}

impl Dumper<'_> {
    fn text(&self, span: Span) -> String {
        self.files.get(span.file).text()[span.start as usize..span.end as usize].to_string()
    }

    fn optional(&self, kind: &str, id: Option<NodeId>) -> String {
        id.map_or(String::new(), |id| form(kind, &[self.node(id)]))
    }

    fn list(&self, list: List) -> String {
        let nodes = self.tree.list(list).iter().map(|&id| self.node(id));
        nodes.collect::<Vec<_>>().join(" ")
    }

    /// A list with a name, or nothing if it is empty.
    fn named(&self, kind: &str, list: List) -> String {
        if self.tree.list(list).is_empty() { String::new() } else { form(kind, &[self.list(list)]) }
    }

    fn path(&self, path: List) -> String {
        let names = self.tree.list(path).iter().map(|&id| self.text(self.tree.span(id)));
        names.collect::<Vec<_>>().join(".")
    }

    fn node(&self, id: NodeId) -> String {
        let source = || self.text(self.tree.span(id));
        match *self.tree.node(id) {
            Node::Error => "(error)".to_string(),
            Node::Name => source(),
            Node::TextPart => format!("\"{}\"", source()),
            Node::Item { attributes, public, ref item } => {
                let (kind, parts) = self.item(item);
                let mut all = vec![self.list(attributes), word(public, "pub")];
                all.extend(parts);
                form(kind, &all)
            }
            Node::Attribute { name, arguments } => {
                form("@", &[self.text(name), self.list(arguments)])
            }
            Node::Generic { name, bounds, constant } => form(
                "generic",
                &[self.text(name), self.list(bounds), self.optional("const", constant)],
            ),
            Node::Parameter { mode: passed, name, declared, default } => {
                let declared = declared.map_or(String::new(), |id| self.node(id));
                form(
                    "param",
                    &[mode(passed), self.text(name), declared, self.optional("default", default)],
                )
            }
            Node::Lent { maybe, each, mutable, view, declared, from } => {
                let words = [(each, "each"), (maybe, "maybe"), (mutable, "mut"), (view, "view")];
                let mut parts: Vec<String> =
                    words.map(|(is_there, text)| word(is_there, text)).into();
                parts.extend([self.node(declared), self.named("from", from)]);
                form("lent", &parts)
            }
            Node::Field { attributes, public, name, declared } => {
                let public = word(public, "pub");
                form(
                    "field",
                    &[self.list(attributes), public, self.text(name), self.node(declared)],
                )
            }
            Node::Case { name, fields } => form("case", &[self.text(name), self.list(fields)]),
            Node::CaseField { name, declared } => self.maybe_named(name, declared),
            Node::PatternArgument { name, pattern } => self.maybe_named(name, pattern),
            Node::TypeParameter { mode: Mode::Read, declared } => self.node(declared),
            Node::TypeParameter { mode: passed, declared } => {
                form(&mode(passed), &[self.node(declared)])
            }
            Node::Argument { name, mode: Mode::Read, value } => self.maybe_named(name, value),
            Node::Argument { name, mode: passed, value } => {
                let value = form(&mode(passed), &[self.node(value)]);
                match name {
                    Some(name) => form(&format!("{}:", self.text(name)), &[value]),
                    None => value,
                }
            }
            Node::Arm { pattern, guard, body } => {
                form("arm", &[self.node(pattern), self.optional("if", guard), self.node(body)])
            }
            Node::Block { statements, is_closed } => {
                format!("{{{}{}}}", self.list(statements), if is_closed { ";" } else { "" })
            }
            Node::Statement(ref node) => self.statement(node),
            Node::Expression(ref node) => self.expression(node, &source()),
            Node::Type(ref node) => self.r#type(node, &source()),
            Node::Pattern(ref node) => self.pattern(node, &source()),
        }
    }

    fn maybe_named(&self, name: Option<Span>, id: NodeId) -> String {
        name.map_or_else(
            || self.node(id),
            |name| form(&format!("{}:", self.text(name)), &[self.node(id)]),
        )
    }

    fn item(&self, item: &Item) -> (&'static str, Vec<String>) {
        match *item {
            Item::Use { path, names } => {
                let names = names.map_or(String::new(), |names| self.named("names", names));
                ("use", vec![self.path(path), names])
            }
            Item::TypeName { name, generics, bounds, target } => {
                let target = target.map_or(String::new(), |id| self.node(id));
                (
                    "type",
                    vec![self.text(name), self.list(generics), self.named("bound", bounds), target],
                )
            }
            Item::Static { name, declared, value } => {
                ("static", vec![self.text(name), self.node(declared), self.node(value)])
            }
            Item::Const { name, declared, value } => {
                ("const", vec![self.text(name), self.node(declared), self.node(value)])
            }
            Item::Function {
                abi,
                constant,
                is_unsafe,
                name,
                generics,
                parameters,
                result,
                error,
                body,
            } => {
                let abi = abi.map_or(String::new(), |abi| form("extern", &[self.text(abi)]));
                let parts = vec![
                    abi,
                    word(constant, "const"),
                    word(is_unsafe, "unsafe"),
                    self.text(name),
                    self.list(generics),
                    self.list(parameters),
                    self.optional("->", result),
                    self.optional("!", error),
                    body.map_or(String::new(), |id| self.node(id)),
                ];
                ("fn", parts)
            }
            Item::Struct { copy, name, generics, fields } => (
                "struct",
                vec![word(copy, "copy"), self.text(name), self.list(generics), self.list(fields)],
            ),
            Item::Enum { copy, name, generics, cases } => (
                "enum",
                vec![word(copy, "copy"), self.text(name), self.list(generics), self.list(cases)],
            ),
            Item::Trait { name, generics, bounds, items } => {
                let bounds = self.named("bound", bounds);
                ("trait", vec![self.text(name), self.list(generics), bounds, self.list(items)])
            }
            Item::Impl { generics, first, target, items } => {
                let target = self.optional("for", target);
                ("impl", vec![self.list(generics), self.node(first), target, self.list(items)])
            }
            Item::Test { name, body } => ("test", vec![self.text(name), self.node(body)]),
            Item::Extern { abi, functions } => {
                ("extern", vec![self.text(abi), self.list(functions)])
            }
        }
    }

    fn r#type(&self, node: &Type, source: &str) -> String {
        match *node {
            Type::Number => source.to_string(),
            Type::Path { path, arguments } if self.tree.list(arguments).is_empty() => {
                self.path(path)
            }
            Type::Path { path, arguments } => form(&self.path(path), &[self.list(arguments)]),
            Type::Sequence(entry) => format!("[{}]", self.node(entry)),
            Type::Ice(inner) => form("ice", &[self.node(inner)]),
            Type::Dyn(inner) => form("dyn", &[self.node(inner)]),
            Type::Tuple(parts) => form("tuple", &[self.list(parts)]),
            Type::Function { kind, parameters, result } => {
                let kind = match kind {
                    FunctionKind::Normal => String::new(),
                    FunctionKind::Once => "once".to_string(),
                    FunctionKind::Extern(abi) => form("extern", &[self.text(abi)]),
                };
                form("fn-type", &[kind, self.list(parameters), self.optional("->", result)])
            }
        }
    }

    fn pattern(&self, node: &Pattern, source: &str) -> String {
        match *node {
            Pattern::Any => source.to_string(),
            // `- 1` is `-1`.
            Pattern::Literal if source.starts_with('-') => {
                let number = source.split_whitespace().last().unwrap_or(source);
                format!("-{}", number.trim_start_matches('-'))
            }
            Pattern::Literal => source.to_string(),
            Pattern::Path { path, arguments: None } => self.path(path),
            Pattern::Path { path, arguments: Some(parts) } => {
                form(&self.path(path), &[self.list(parts)])
            }
            Pattern::Tuple(parts) => form("tuple", &[self.list(parts)]),
            Pattern::Or(choices) => form("|", &[self.list(choices)]),
        }
    }

    fn statement(&self, node: &Statement) -> String {
        match *node {
            Statement::Let { pattern, declared, kind, value, otherwise } => {
                let kind = match kind {
                    LetValue::View => "view".to_string(),
                    LetValue::MutView => "mut view".to_string(),
                    LetValue::Passed(passed) => mode(passed),
                };
                let declared = self.optional("type", declared);
                let otherwise = self.optional("otherwise", otherwise);
                form("let", &[self.node(pattern), declared, kind, self.node(value), otherwise])
            }
            Statement::Var { name, declared, value } => {
                form("var", &[self.text(name), self.optional("type", declared), self.node(value)])
            }
            Statement::Assign { operator, place, value } => {
                form(symbol(operator), &[self.node(place), self.node(value)])
            }
            Statement::Jump { word, value } => {
                form(symbol(word), &[value.map_or(String::new(), |id| self.node(id))])
            }
            Statement::Defer(body) => form("defer", &[self.node(body)]),
            Statement::While { condition, body } => {
                form("while", &[self.node(condition), self.node(body)])
            }
            Statement::For { parallel, mutable, pattern, changes, over, body } => {
                let (parallel, mutable) = (word(parallel, "par"), word(mutable, "mut"));
                let over = if changes { form("mut", &[self.node(over)]) } else { self.node(over) };
                form("for", &[parallel, mutable, self.node(pattern), over, self.node(body)])
            }
        }
    }

    fn expression(&self, node: &Expression, source: &str) -> String {
        match *node {
            Expression::Literal | Expression::Name => source.to_string(),
            Expression::Text(parts) => form("text", &[self.list(parts)]),
            Expression::Group(inner) => form("group", &[self.node(inner)]),
            Expression::Tuple(parts) => form("tuple", &[self.list(parts)]),
            Expression::List(entries) => form("list", &[self.list(entries)]),
            Expression::Lambda { mode: kind, parameters, body } => {
                form("lambda", &[mode(kind), self.list(parameters), self.node(body)])
            }
            Expression::Range { first, last, inclusive } => {
                let side = |id: Option<NodeId>| id.map_or("_".to_string(), |id| self.node(id));
                form(if inclusive { "..=" } else { ".." }, &[side(first), side(last)])
            }
            Expression::Binary { operator, left, right } => {
                form(symbol(operator), &[self.node(left), self.node(right)])
            }
            Expression::Unary { operator, operand } => {
                form(symbol(operator), &[self.node(operand)])
            }
            Expression::Field { object, name } => form(".", &[self.node(object), self.text(name)]),
            Expression::Try(inner) => form("?", &[self.node(inner)]),
            Expression::Call { function, arguments } => {
                form("call", &[self.node(function), self.list(arguments)])
            }
            Expression::Bracket { object, arguments } => {
                form("[]", &[self.node(object), self.list(arguments)])
            }
            Expression::If { condition, body, otherwise } => form(
                "if",
                &[self.node(condition), self.node(body), self.optional("else", otherwise)],
            ),
            Expression::Matches { pattern, mode: passed, subject } => {
                form("let", &[self.node(pattern), mode(passed), self.node(subject)])
            }
            Expression::Match { mode: passed, subject, arms } => {
                form("match", &[mode(passed), self.node(subject), self.list(arms)])
            }
            Expression::Block { word, name, body } => {
                let name = name.map_or(String::new(), |name| self.text(name));
                form(symbol(word), &[name, self.node(body)])
            }
        }
    }
}

/// The text of a word or symbol.
fn symbol(kind: TokenKind) -> &'static str {
    let known =
        TokenKind::WORDS.iter().chain(TokenKind::SYMBOLS).find(|&&(known, _)| known == kind);
    known.map_or("", |&(_, text)| text)
}
