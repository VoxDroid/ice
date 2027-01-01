//! The file and its items: empty lines between them, braces with entries, and the order of `use`.

use ice_syntax::{Item, List, Node, NodeId, TokenKind};

use crate::builder::Builder;
use crate::doc::Doc;

use TokenKind::{Comma, LeftBrace, RightBrace};

/// How the braces around some entries are laid out.
#[derive(Clone, Copy, Default)]
pub(crate) struct Braces {
    /// They do not stand on one line, whatever their width.
    pub(crate) forced: bool,
    /// Set unless a group around them decides about the lines.
    pub(crate) grouped: bool,
    /// What stands between the entries of one line.
    pub(crate) comma: Option<&'static str>,
    /// A `;` after the last entry is kept.
    pub(crate) closed: bool,
}

/// One entry that has been built on its own, so that it can be put in another place.
struct Sorted<'a> {
    key: String,
    docs: Vec<Doc<'a>>,
    comments: Vec<Doc<'a>>,
}

impl<'a> Builder<'a> {
    pub(crate) fn file(&mut self) {
        let items = self.tree.list(self.tree.items);
        let mut done = 0;
        while done < items.len() {
            // No empty line is needed between two `use` lines.
            let together = |pair: &[NodeId]| pair.iter().all(|&item| self.is_use(item));
            let wanted = done > 0 && !together(&items[done - 1..=done]);
            self.separate(Doc::HardLine, done == 0, wanted);
            let together = self.use_lines(&items[done..]);
            if together > 0 {
                self.sorted_uses(&items[done..done + together]);
                done += together;
            } else {
                self.node(items[done]);
                self.skip_separators();
                done += 1;
            }
        }
        self.last_comments(items.is_empty());
    }

    fn is_use(&self, id: NodeId) -> bool {
        matches!(self.tree.node(id), Node::Item { item: Item::Use { .. }, .. })
    }

    fn is_without_body(&self, id: NodeId) -> bool {
        matches!(self.tree.node(id), Node::Item { item: Item::Function { body: None, .. }, .. })
    }

    /// Whether the empty lines between two entries of a `trait`, an `impl` or an `extern` stay as written.
    fn is_one_line_member(&self, id: NodeId) -> bool {
        let is_type = matches!(self.tree.node(id), Node::Item { item: Item::TypeName { .. }, .. });
        is_type || self.is_without_body(id)
    }

    /// How many `use` lines are sorted together: those without an empty line or a comment on its own line between
    /// them.
    fn use_lines(&self, items: &[NodeId]) -> usize {
        let follows = |pair: &&[NodeId]| {
            let (before, after) = (self.tree.span(pair[0]), self.tree.span(pair[1]));
            let (end, start) = (before.end as usize, after.start as usize);
            self.is_use(pair[1])
                && !self.is_after_empty_line(start)
                && !self.has_own_comment(end, start)
        };
        if !items.first().is_some_and(|&item| self.is_use(item)) {
            return 0;
        }
        1 + items.windows(2).take_while(follows).count()
    }

    fn sorted_uses(&mut self, items: &[NodeId]) {
        let mut end = self.position();
        let mut entries: Vec<Sorted<'a>> = items
            .iter()
            .map(|&id| {
                self.seek(id);
                let mut entry = self.sorted_entry(String::new(), |builder| {
                    builder.node(id);
                    builder.skip_separators();
                });
                entry.key = last_line(&entry.docs);
                end = end.max(self.position());
                entry
            })
            .collect();
        self.set_position(end);
        entries.sort_by(|first, second| first.key.cmp(&second.key));
        for (index, entry) in entries.into_iter().enumerate() {
            if index > 0 {
                self.push(Doc::HardLine);
            }
            self.docs.extend(entry.docs);
            self.docs.extend(entry.comments);
        }
    }

    fn sorted_entry(&mut self, key: String, build: impl FnOnce(&mut Self)) -> Sorted<'a> {
        let open = self.open();
        build(self);
        let docs = self.close(open);
        let open = self.open();
        self.trailing_comment();
        let comments = self.close(open);
        Sorted { key, docs, comments }
    }

    pub(crate) fn item(&mut self, attributes: List, public: bool, item: &Item) {
        self.attributes(attributes, public);
        self.declaration(item);
    }

    /// The attributes, each on its own line, and `pub`.
    fn attributes(&mut self, attributes: List, public: bool) {
        for &attribute in self.tree.list(attributes) {
            self.comments_before_next();
            self.node(attribute);
            self.line(Doc::HardLine);
        }
        if public {
            self.word();
        }
    }

    /// `@name(...)`
    pub(crate) fn attribute(&mut self, arguments: List) {
        self.write_all(2);
        if self.next_is(TokenKind::LeftParen) {
            self.arguments(arguments);
        }
        self.skip_separators();
    }

    fn declaration(&mut self, item: &Item) {
        match *item {
            Item::Use { names, .. } => self.use_declaration(names),
            Item::TypeName { generics, bounds, target, .. } => {
                self.word();
                self.write();
                self.generics(generics);
                self.bounds(bounds);
                if let Some(target) = target {
                    self.equals(target);
                }
            }
            Item::Static { declared, value, .. } | Item::Const { declared, value, .. } => {
                self.word();
                self.write();
                self.declared(Some(declared));
                self.equals(value);
            }
            Item::Function {
                abi,
                constant,
                is_unsafe,
                generics,
                parameters,
                result,
                error,
                body,
                ..
            } => {
                // `extern "c"`, `const`, `unsafe` and `fn`.
                let words =
                    2 * usize::from(abi.is_some()) + usize::from(constant) + usize::from(is_unsafe);
                self.function(words + 1, generics, parameters, [result, error], body);
            }
            Item::Struct { copy, generics, fields, .. } => {
                self.data(copy, generics, fields);
            }
            Item::Enum { copy, generics, cases, .. } => {
                self.data(copy, generics, cases);
            }
            Item::Trait { generics, bounds, items, .. } => {
                self.word();
                self.write();
                self.generics(generics);
                self.bounds(bounds);
                self.space();
                self.members(items);
            }
            Item::Impl { generics, first, target, items } => {
                self.write();
                self.generics(generics);
                self.space();
                self.node(first);
                if let Some(target) = target {
                    self.space();
                    self.word();
                    self.node(target);
                }
                self.space();
                self.members(items);
            }
            Item::Test { body, .. } => {
                self.word();
                self.word();
                self.block(body, true);
            }
            Item::Extern { functions, .. } => {
                self.word();
                self.word();
                self.members(functions);
            }
        }
    }

    /// `= value`
    fn equals(&mut self, value: NodeId) {
        self.space();
        self.write();
        self.assigned(|builder| builder.node(value));
    }

    /// `: T`, if there is a type.
    pub(crate) fn declared(&mut self, declared: Option<NodeId>) {
        if let Some(declared) = declared {
            self.word();
            self.node(declared);
        }
    }

    /// `: A + B`
    pub(crate) fn bounds(&mut self, bounds: List) {
        for (index, &bound) in self.tree.list(bounds).iter().enumerate() {
            if index > 0 {
                self.space();
            }
            self.word();
            self.node(bound);
        }
    }

    fn function(
        &mut self,
        words: usize,
        generics: List,
        parameters: List,
        result_and_error: [Option<NodeId>; 2],
        body: Option<NodeId>,
    ) {
        for _ in 0..words {
            self.word();
        }
        self.write();
        self.generics(generics);
        self.list(self.tree.list(parameters), true);
        for part in result_and_error.into_iter().flatten() {
            self.space();
            self.word();
            self.node(part);
        }
        if let Some(body) = body {
            self.space();
            self.block(body, true);
        }
    }

    fn data(&mut self, copy: bool, generics: List, parts: List) {
        if copy {
            self.word();
        }
        self.word();
        self.write();
        self.generics(generics);
        self.space();
        let parts = self.tree.list(parts);
        let forced = self.is_over_lines();
        let braces = Braces { forced, grouped: true, comma: Some(","), closed: false };
        self.braced(parts.len(), braces, &|builder, index| {
            builder.separate(Doc::Line, index == 0, false);
            builder.node(parts[index]);
        });
    }

    pub(crate) fn field(&mut self, attributes: List, public: bool, declared: NodeId) {
        self.attributes(attributes, public);
        self.write();
        self.declared(Some(declared));
    }

    pub(crate) fn case(&mut self, fields: List) {
        self.write();
        if self.next_is(TokenKind::LeftParen) {
            self.list(self.tree.list(fields), true);
        }
    }

    /// The braces of a `trait`, an `impl` or an `extern`.
    fn members(&mut self, items: List) {
        let items = self.tree.list(items);
        let braces = Braces { forced: !items.is_empty(), grouped: true, ..Braces::default() };
        self.braced(items.len(), braces, &|builder, index| {
            let together =
                |pair: &[NodeId]| pair.iter().all(|&item| builder.is_one_line_member(item));
            let wanted = index > 0 && !together(&items[index - 1..=index]);
            builder.separate(Doc::HardLine, index == 0, wanted);
            builder.node(items[index]);
        });
    }

    /// Whether the braces that start here are closed in a later line.
    pub(crate) fn is_over_lines(&self) -> bool {
        let mut open = 0usize;
        let closing = (0..).map_while(|count| self.kind_after(count)).position(|kind| {
            open += usize::from(kind == LeftBrace);
            open -= usize::from(kind == RightBrace);
            open == 0
        });
        let end = self.start_of(closing.unwrap_or_default());
        self.text[self.next_start()..end.max(self.next_start())].contains('\n')
    }

    /// `{`, entries and `}`. Each entry starts with its own line break. `{ }` if there is nothing inside.
    pub(crate) fn braced(
        &mut self,
        count: usize,
        braces: Braces,
        entry: &dyn Fn(&mut Self, usize),
    ) {
        self.comments_before_next();
        // A comment inside braces breaks them, and nothing around them that is no braces.
        let before = self.written;
        let breaks = self.breaks;
        let open = braces.grouped.then(|| self.open());
        self.write();
        // Empty braces are `{ }`, wherever they stood and however long the line is.
        if count == 0 && !self.has_comment_before_next() {
            self.space();
            self.write();
            if let Some(open) = open {
                let docs = self.close(open);
                self.docs.extend(docs);
            }
            return;
        }
        self.bracket(Doc::Bracket, |builder| {
            builder.nest(|builder| {
                for index in 0..count {
                    if let Some(comma) = braces.comma.filter(|_| index > 0) {
                        builder.push(Doc::IfFlat(comma));
                    }
                    entry(builder, index);
                    // Any other `;` after the last entry gives the block no value, which it has not anyway.
                    if index + 1 == count && braces.closed {
                        builder.write();
                    }
                    builder.skip_separators();
                }
                builder.last_comments(count == 0);
            });
            builder.line(Doc::Line);
            builder.write();
        });
        if let Some(open) = open {
            let forced = braces.forced || self.breaks > breaks;
            self.close_group(open, forced, false);
        }
        self.written = before;
    }

    fn use_declaration(&mut self, names: Option<List>) {
        self.word();
        self.write();
        while self.next_is(TokenKind::Dot) && self.kind_after(1) != Some(LeftBrace) {
            self.write_all(2);
        }
        let Some(names) = names else { return };
        self.write();
        let names = self.tree.list(names);
        let close = self.tree.span(names[names.len() - 1]).end as usize;
        let close = close + self.text[close..].find('}').unwrap_or(0);
        if names.len() == 1 && !self.has_comment_before(close) {
            self.skip();
            self.write();
            self.skip_separators();
            self.skip();
        } else {
            self.sorted_names(names);
        }
    }

    /// The braces of a `use`, with the names sorted. A comment on a line of its own stays where it is, and the names
    /// before and after it are sorted on their own.
    fn sorted_names(&mut self, names: &[NodeId]) {
        let open = self.open();
        self.write();
        self.bracket(Doc::Bracket, |builder| builder.names_inside(names));
        self.close_group(open, false, false);
    }

    fn names_inside(&mut self, names: &[NodeId]) {
        self.nest(|builder| {
            let mut done = 0;
            while done < names.len() {
                let follows = |pair: &&[NodeId]| {
                    let end = builder.tree.span(pair[0]).end as usize;
                    !builder.has_own_comment(end, builder.tree.span(pair[1]).start as usize)
                };
                let run = 1 + names[done..].windows(2).take_while(follows).count();
                builder.line(if done == 0 { Doc::SoftLine } else { Doc::Line });
                if done > 0 {
                    builder.gap();
                }
                builder.comments_before_next();
                builder.sorted_run(&names[done..done + run], done + run == names.len());
                done += run;
            }
            builder.last_comments(false);
        });
        self.line(Doc::SoftLine);
        self.write();
    }

    fn sorted_run(&mut self, names: &[NodeId], is_last_run: bool) {
        // An empty line stays at its place in the sorted names.
        let is_after_empty =
            |&name: &NodeId| self.is_after_empty_line(self.tree.span(name).start as usize);
        let blanks: Vec<bool> = names.iter().map(is_after_empty).collect();
        let mut end = self.position();
        let mut entries: Vec<Sorted<'a>> = names
            .iter()
            .map(|&name| {
                self.seek(name);
                let key = self.slice(self.tree.span(name)).to_string();
                let entry = self.sorted_entry(key, |builder| {
                    builder.write();
                    if builder.next_is(Comma) {
                        builder.skip();
                    }
                });
                end = end.max(self.position());
                entry
            })
            .collect();
        self.set_position(end);
        self.skip_separators();
        entries.sort_by(|first, second| first.key.cmp(&second.key));
        let count = entries.len();
        for (index, entry) in entries.into_iter().enumerate() {
            if index > 0 {
                self.push(Doc::Line);
                if blanks[index] {
                    self.push(Doc::Blank);
                }
            }
            self.docs.extend(entry.docs);
            let is_last = is_last_run && index + 1 == count;
            self.push(if is_last { Doc::IfBroken(",") } else { Doc::Text(",".into()) });
            self.docs.extend(entry.comments);
        }
    }
}

/// The last line of some documents as it is written if it is not broken, without comments.
fn last_line(docs: &[Doc]) -> String {
    let mut line = String::new();
    add_line(docs, &mut line);
    line
}

fn add_line(docs: &[Doc], line: &mut String) {
    for doc in docs {
        match doc {
            Doc::Text(text) => line.push_str(text),
            Doc::Space | Doc::Line => line.push(' '),
            Doc::HardLine => line.clear(),
            Doc::Nest(docs)
            | Doc::Body(_, docs)
            | Doc::Bracket(docs)
            | Doc::Assigned(docs)
            | Doc::Group { docs, .. } => add_line(docs, line),
            _ => {}
        }
    }
}
