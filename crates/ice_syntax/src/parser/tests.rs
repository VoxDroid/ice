use super::*;
use crate::dump;

/// Parses a file. Returns the dumped tree and the errors as `CODE@start..end message`.
fn run(text: &str) -> (String, Vec<String>) {
    let mut files = FileTable::default();
    let file = files.add("a.icy", text.as_bytes().to_vec()).expect("a good file");
    let mut sink = Sink::default();
    let tree = parse(&files, file, &mut sink);
    (dump(&tree, &files), errors_of(sink))
}

/// Runs a test with the stack that the compiler gives its threads. Test threads have only 2 MiB.
fn with_stack(test: fn()) {
    let thread = std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(test);
    thread.expect("a thread can start").join().expect("the test passes");
}

fn errors_of(sink: Sink) -> Vec<String> {
    let show = |diagnostic: Diagnostic| {
        let Label { span, message: detail } = diagnostic.place.expect("every error has a place");
        let detail = if detail.is_empty() { detail } else { format!(" | {detail}") };
        let (code, message) = (diagnostic.code.number(), diagnostic.message);
        format!("{code}@{}..{} {message}{detail}", span.start, span.end)
    };
    sink.finish().into_iter().map(show).collect()
}

fn good(text: &str) -> String {
    let (tree, errors) = run(text);
    assert_eq!(errors, Vec::<String>::new(), "{text}");
    tree.trim_end().to_string()
}

fn error(text: &str) -> String {
    let (_, errors) = run(text);
    assert_eq!(errors.len(), 1, "{text}: {errors:?}");
    errors.into_iter().next().unwrap_or_default()
}

/// Each source with its tree. Together they use every alternative of the grammar for items and types.
const ITEMS: &[(&str, &str)] = &[
    ("use a", "(use a)"),
    ("use a.b.C", "(use a.b.C)"),
    ("pub use a.{B}", "(use pub a (names B))"),
    ("use a.b.{C, D,}", "(use a.b (names C D))"),
    ("use a.{\n B,\n C\n}", "(use a (names B C))"),
    ("use a.{B,;}", "(use a (names B))"),
    ("const N: Int = 1 + f(2)", "(const N Int (+ 1 (call f 2)))"),
    ("static S: Once[Int] = [1, do { 2 }]", "(static S (Once Int) (list 1 (do {2})))"),
    ("type A = B", "(type A B)"),
    (
        "type A[T: X + Y, const N: Int,] = B[T, 4]",
        "(type A (generic T X Y) (generic N (const Int)) (B T 4))",
    ),
    ("test \"a b\" { x; do { y } }", "(test \"a b\" {x (do {y})})"),
    ("extern \"c\" { }", "(extern \"c\")"),
    (
        "extern \"c\" {\n fn a()\n unsafe fn b(x: Int) -> Int\n}",
        "(extern \"c\" (fn a) (fn unsafe b (param x Int) (-> Int)))",
    ),
    ("fn f() { }", "(fn f {})"),
    (
        "impl A {\n extern \"c\" fn f() {}\n pub extern \"c\" const unsafe fn g() {}\n}",
        "(impl A (fn (extern \"c\") f {}) (fn pub (extern \"c\") const unsafe g {}))",
    ),
    ("trait A {\n extern \"c\" fn f() {}\n}", "(trait A (fn (extern \"c\") f {}))"),
    ("extern \"c\" fn f() {}", "(fn (extern \"c\") f {})"),
    ("const unsafe fn f[T]() {}", "(fn const unsafe f (generic T) {})"),
    ("unsafe fn f() {}", "(fn unsafe f {})"),
    (
        "fn f(self, mut x: A, take y: B = [1, 2],) ! E {}",
        "(fn f (param self) (param mut x A) (param take y B (default (list 1 2))) (! E) {})",
    ),
    ("fn f(take self, z: C = 1) {}", "(fn f (param take self) (param z C (default 1)) {})"),
    ("fn f() -> T ! E {}", "(fn f (-> T) (! E) {})"),
    ("fn f() -> view T from a {}", "(fn f (-> (lent view T (from a))) {})"),
    ("fn f() -> mut view T from self, b {}", "(fn f (-> (lent mut view T (from self b))) {})"),
    ("fn f() -> maybe view T from a {}", "(fn f (-> (lent maybe view T (from a))) {})"),
    ("fn f() -> maybe mut view T from a {}", "(fn f (-> (lent maybe mut view T (from a))) {})"),
    ("fn f() -> each T {}", "(fn f (-> (lent each T)) {})"),
    ("fn f() -> each view [T] from a {}", "(fn f (-> (lent each view [T] (from a))) {})"),
    ("fn f() -> each mut view T from a {}", "(fn f (-> (lent each mut view T (from a))) {})"),
    ("struct S { }", "(struct S)"),
    (
        "copy struct S[T] { a: Int, pub b: T }",
        "(struct copy S (generic T) (field a Int) (field pub b T))",
    ),
    ("struct S {\n @x\n a: Int\n b: Int,\n}", "(struct S (field (@ x) a Int) (field b Int))"),
    (
        "enum E { A, B(Int), C(x: Int, Str,), }",
        "(enum E (case A) (case B Int) (case C (x: Int) Str))",
    ),
    ("copy enum E[T] {\n A\n B\n}", "(enum copy E (generic T) (case A) (case B))"),
    ("trait T { }", "(trait T)"),
    (
        "trait T[A]: X + Y {\n type I\n type J: Z\n @a fn f(self)\n fn g() {}\n}",
        "(trait T (generic A) (bound X Y) (type I) (type J (bound Z)) (fn (@ a) f (param self)) (fn g {}))",
    ),
    ("impl A { }", "(impl A)"),
    (
        "impl[T] A[T] for [T] {\n type I = T\n @a(1)\n pub fn f() {}\n fn g() {}\n}",
        "(impl (generic T) (A T) (for [T]) (type I T) (fn (@ a 1) pub f {}) (fn g {}))",
    ),
    ("@a @b(x: 1, (2)) @c()\npub fn f() {}", "(fn (@ a) (@ b (x: 1) (group 2)) (@ c) pub f {})"),
    ("type A = ice B", "(type A (ice B))"),
    ("type A = dyn b.C[D]", "(type A (dyn (b.C D)))"),
    ("type A = (B, C, [D],)", "(type A (tuple B C [D]))"),
    ("type A = fn()", "(type A (fn-type))"),
    (
        "type A = once fn(B, mut C, take D) -> E",
        "(type A (fn-type once B (mut C) (take D) (-> E)))",
    ),
    ("type A = extern \"c\" fn(I32) -> I32", "(type A (fn-type (extern \"c\") I32 (-> I32)))"),
    ("type A = B[C,]", "(type A (B C))"),
];

#[test]
fn every_alternative_has_its_tree() {
    for (source, tree) in ITEMS {
        assert_eq!(good(source), *tree, "{source}");
    }
}

#[test]
fn a_file_holds_items() {
    assert_eq!(good(""), "");
    assert_eq!(good("// nothing\n"), "");
    assert_eq!(good("use a\n\nuse b; use c;"), "(use a)\n(use b)\n(use c)");
}

#[test]
fn the_examples_are_accepted() {
    let folder = format!("{}/../../examples", env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for entry in std::fs::read_dir(folder).expect("the examples exist") {
        let path = entry.expect("the examples can be read").path();
        good(&std::fs::read_to_string(&path).expect("examples are text"));
        count += 1;
    }
    assert!(count >= 5);
}

/// Every token of every sample is needed: cutting the text there, or putting a wrong token there, is
/// reported once and never ends the program.
#[test]
fn every_missing_token_is_reported_once() {
    for (source, _) in ITEMS {
        let mut files = FileTable::default();
        let file = files.add("a", source.as_bytes().to_vec()).expect("a good file");
        for token in lex(&files, file, &mut Sink::default()) {
            let start = token.span.start as usize;
            for text in [
                source[..start].to_string(),
                format!("{} => {}", &source[..start], &source[start..]),
            ] {
                assert!(run(&text).1.len() <= 1, "{text}");
            }
        }
    }
}

#[test]
fn messages_name_what_is_needed() {
    for (text, message) in [
        ("x", "E0101@0..1 expected an item, found a name"),
        ("pub", "E0101@3..3 expected an item, found the end of the file"),
        ("pub impl", "E0101@8..8 expected a name, found the end of the file"),
        ("use", "E0101@3..3 expected a name, found the end of the file"),
        ("use a.", "E0101@6..6 expected a name, found the end of the file"),
        ("use a.{}", "E0101@7..8 expected a name, found `}`"),
        ("use a.{b c}", "E0101@9..10 expected `}`, found a name"),
        ("use a use b", "E0101@6..9 expected `;`, found `use`"),
        ("use fn", "E0103@4..6 `fn` is a reserved word"),
        ("use a.view", "E0103@6..10 `view` is a reserved word"),
        ("const 1", "E0101@6..7 expected a name, found a number"),
        ("const self: Int = 1", "E0103@6..10 `self` is a reserved word"),
        ("const fn: Int = 1", "E0103@6..8 `fn` is a reserved word"),
        ("fn f[const N Int]() {}", "E0101@13..16 expected `:`, found a name"),
        ("impl A { type X B }", "E0101@16..17 expected `=`, found a name"),
        ("impl A { type = B }", "E0101@14..15 expected a name, found `=`"),
        ("trait T { type }", "E0101@15..16 expected a name, found `}`"),
        ("const type: Int = 1", "E0103@6..10 `type` is a reserved word"),
        ("enum E { A(type: Int) }", "E0103@11..15 `type` is a reserved word"),
        ("trait T { extern \"c\" fn f() }", "E0101@28..29 expected `{`, found `}`"),
        ("trait T { extern fn f() {} }", "E0101@17..19 expected a text, found `fn`"),
        ("const A Int", "E0101@8..11 expected `:`, found a name"),
        ("const A: Int", "E0101@12..12 expected `=`, found the end of the file"),
        ("const A: Int =", "E0101@14..14 expected an expression, found the end of the file"),
        ("const A: Int = ;", "E0101@15..16 expected an expression, found `;`"),
        ("const A: Int = 1)", "E0101@16..17 expected `;`, found `)`"),
        ("static A: 'x'", "E0101@10..13 expected a type, found a character"),
        ("type A\n= B", "E0101@6..6 expected `=`, found the end of the line"),
        ("type A = \"t\"", "E0101@9..12 expected a type, found a text"),
        ("type A = _", "E0101@9..10 expected a type, found `_`"),
        ("type A = (B)", "E0101@11..12 expected `,`, found `)`"),
        ("type A = (B, C D)", "E0101@15..16 expected `)`, found a name"),
        ("type A = [B", "E0102@9..10 `[` is not closed"),
        ("type A = B[C", "E0102@10..11 `[` is not closed"),
        ("type A = once B", "E0101@14..15 expected `fn`, found a name"),
        ("type A = extern fn()", "E0101@16..18 expected a text, found `fn`"),
        ("type A = fn(B,)", "E0101@14..15 expected a type, found `)`"),
        ("copy fn f() {}", "E0101@5..7 expected `struct`, found `fn`"),
        ("struct S(", "E0101@8..9 expected `{`, found `(`"),
        ("struct S { a Int }", "E0101@13..16 expected `:`, found a name"),
        ("struct S { a: Int b: Int }", "E0101@18..19 expected `}`, found a name"),
        ("enum E { }", "E0101@9..10 expected a name, found `}`"),
        ("enum E { A() }", "E0101@11..12 expected a type, found `)`"),
        ("fn f(x) {}", "E0101@6..7 expected `:`, found `)`"),
        ("fn f(x: Int = ) {}", "E0101@14..15 expected an expression, found `)`"),
        ("fn f(self: Int) {}", "E0101@9..10 expected `)`, found `:`"),
        ("fn f()", "E0101@6..6 expected `{`, found the end of the file"),
        ("fn f() -> view T {}", "E0101@17..18 expected `from`, found `{`"),
        ("fn f() -> each mut T {}", "E0101@19..20 expected `view`, found a name"),
        ("fn f() -> maybe T {}", "E0101@16..17 expected `view`, found a name"),
        ("fn f() { (] }", "E0101@10..11 expected an expression, found `]`"),
        ("fn f() { (", "E0102@9..10 `(` is not closed"),
        ("fn f() { a[1", "E0102@10..11 `[` is not closed"),
        ("fn f() {", "E0102@7..8 `{` is not closed"),
        ("extern \"c\" { fn f() {} }", "E0101@20..21 expected `}`, found `{`"),
        ("extern \"c\" { extern \"c\" fn f() }", "E0101@13..19 expected `fn`, found `extern`"),
        ("impl [A] { }", "E0101@9..10 expected a name, found `{`"),
        ("impl A { fn f() }", "E0101@16..17 expected `{`, found `}`"),
        ("trait T { x }", "E0101@10..11 expected `fn`, found a name"),
        ("extern x { }", "E0101@7..8 expected a text, found a name"),
        ("test x {}", "E0101@5..6 expected a text, found a name"),
        ("@ fn f() {}", "E0103@2..4 `fn` is a reserved word"),
    ] {
        assert_eq!(error(text), message, "{text}");
    }
}

#[test]
fn a_bad_token_is_reported_only_by_the_lexer() {
    assert_eq!(error("use #"), "E0001@4..5 unexpected character `#`");
    assert_eq!(error("const A: Int = 0x"), "E0005@15..17 number has no digits after its prefix");
}

#[test]
fn what_comes_before_an_error_is_kept() {
    assert_eq!(run("use a\nuse b\nuse\nuse c").0, "(use a)\n(use b)\n(error)\n(use c)\n");
    assert_eq!(run("use a use b").0, "(error)\n");
}

#[test]
fn nesting_has_a_limit() {
    with_stack(nesting_has_a_limit_inside);
}

fn nesting_has_a_limit_inside() {
    let nested = |[left, right]: [&str; 2], count: usize| {
        format!("type A = {}B{}", left.repeat(count), right.repeat(count))
    };
    for pair in [["[", "]"], ["ice ", ""], ["fn() -> ", ""], ["C[", "]"]] {
        assert!(good(&nested(pair, 256)).contains('B'));
        let message = error(&nested(pair, 257));
        assert!(message.starts_with("E0110") && message.ends_with("nesting is deeper than 256"));
        assert!(error(&nested(pair, 100_000)).starts_with("E0110"));
    }
    let path = |count: usize| format!("type A = a{}", ".b".repeat(count));
    good(&path(256));
    good(&format!("use a{}", ".b".repeat(256)));
    assert_eq!(
        error(&format!("use a{}", ".b".repeat(257))),
        "E0110@517..518 nesting is deeper than 256"
    );
    assert_eq!(error(&path(257)), "E0110@522..523 nesting is deeper than 256");
    let code = |count: usize| format!("fn f() {{ {}{} }}", "(".repeat(count), ")".repeat(count));
    good(&code(255));
    assert!(error(&code(256)).starts_with("E0110"));
}

#[test]
fn lists_have_limits() {
    let many = |count: usize, entry: &str| vec![entry; count].join(", ");
    for (before, entry, after, what, most) in [
        ("fn f(", "a: B", ") {}", "parameters", 255),
        ("type A = fn(", "B", ")", "parameters", 255),
        ("type A = (", "B", ")", "parts in this tuple", 255),
        ("struct S { ", "a: B", " }", "fields", 255),
        ("enum E { A(", "B", ") }", "fields", 255),
        ("enum E { ", "A", " }", "cases", 65_535),
        ("fn f() { (", "b", ") }", "parts in this tuple", 255),
        ("fn f() { |", "b", "| c }", "parameters", 255),
    ] {
        good(&format!("{before}{}{after}", many(most, entry)));
        let message = error(&format!("{before}{}{after}", many(most + 1, entry)));
        let start = before.len() + most * (entry.len() + 2);
        assert_eq!(message, format!("E0111@{start}..{} too many {what}", start + entry.len()));
    }
}

/// Parses only a pattern.
fn pattern(text: &str) -> Result<String, String> {
    let mut files = FileTable::default();
    let file = files.add("a", text.as_bytes().to_vec()).expect("a good file");
    let mut sink = Sink::default();
    let mut tokens = lex(&files, file, &mut sink);
    tokens.retain(|token| !token.kind.is_trivia());
    let length = u32::try_from(text.len()).expect("a small file");
    let end = Span { file, start: length, end: length };
    let tree = Tree::default();
    let mut parser = Parser {
        text,
        input: Input { tokens, at: 0, end, open: vec![], in_text: false },
        item_column: 0,
        line: Line { token: 0, start: 0, column: 0 },
        depth: 0,
        deepest: 0,
        tree,
        sink: &mut sink,
    };
    let result = parser.pattern();
    let mut tree = parser.tree;
    match result {
        Ok(id) => {
            tree.items = tree.add_list(&[id]);
            Ok(dump(&tree, &files).trim_end().to_string())
        }
        Err(Failed) => Err(errors_of(sink).join("; ")),
    }
}

#[test]
fn patterns_have_their_tree() {
    for (source, tree) in [
        ("_", "_"),
        ("1", "1"),
        ("-1", "-1"),
        ("1.5", "1.5"),
        ("\"t\"", "\"t\""),
        ("'c'", "'c'"),
        ("true", "true"),
        ("false", "false"),
        ("a", "a"),
        ("a.B", "a.B"),
        ("Some(x)", "(Some x)"),
        ("A(x: 1, _,)", "(A (x: 1) _)"),
        ("A(b.c, d)", "(A b.c d)"),
        ("(a, b)", "(tuple a b)"),
        ("(a, b, c)", "(tuple a b c)"),
        ("a | 1 | A(_)", "(| a 1 (A _))"),
        ("A(1 | 2)", "(A (| 1 2))"),
    ] {
        assert_eq!(pattern(source), Ok(tree.to_string()));
    }
}

#[test]
fn bad_patterns_are_reported() {
    for (source, message) in [
        ("", "E0101@0..0 expected a pattern, found the end of the file"),
        ("- x", "E0101@2..3 expected a number, found a name"),
        ("a |", "E0101@3..3 expected a pattern, found the end of the file"),
        ("a.1", "E0101@2..3 expected a name, found a number"),
        ("A()", "E0101@2..3 expected a pattern, found `)`"),
        ("A(if: b)", "E0103@2..4 `if` is a reserved word"),
        ("A(1: b)", "E0101@3..4 expected `)`, found `:`"),
        ("A(b c)", "E0101@4..5 expected `)`, found a name"),
        ("A(b, +)", "E0101@5..6 expected a pattern, found `+`"),
        ("(a)", "E0101@2..3 expected `,`, found `)`"),
        ("(+", "E0101@1..2 expected a pattern, found `+`"),
        ("(a, +", "E0101@4..5 expected a pattern, found `+`"),
        ("(a, b, )", "E0101@7..8 expected a pattern, found `)`"),
    ] {
        assert_eq!(pattern(source), Err(message.to_string()), "{source}");
    }
    let long = format!("({})", vec!["_"; 256].join(", "));
    assert_eq!(pattern(&long), Err("E0111@766..767 too many parts in this tuple".to_string()));
}

/// The tree of code in a function, without the function around it.
fn code(text: &str) -> String {
    let tree = good(&format!("fn f() {{ {text} }}"));
    let inner = tree.strip_prefix("(fn f {").and_then(|tree| tree.strip_suffix("})"));
    inner.expect("a function with a body").to_string()
}

/// The error in code in a function. Its place counts from the start of the code.
fn code_error(text: &str) -> String {
    let message = error(&format!("fn f() {{ {text} }}"));
    let (code, rest) = message.split_once('@').expect("a place");
    let (place, rest) = rest.split_once(' ').expect("a message");
    let (start, _) = place.split_once("..").expect("a range");
    let start: usize = start.parse().expect("a number");
    format!("{code}@{} {rest}", start.wrapping_sub("fn f() { ".len()))
}

const CODE: &[(&str, &str)] = &[
    ("", ""),
    ("a; b", "a b"),
    ("a; b;", "a b;"),
    ("a\nb\n", "a b"),
    ("a\nb;\n", "a b;"),
    ("let x = 1", "(let x 1)"),
    ("let (a, _): (A, B) = c", "(let (tuple a _) (type (tuple A B)) c)"),
    ("let Some(x) = a otherwise { return }", "(let (Some x) a (otherwise {(return)}))"),
    ("let A(x) = take a otherwise { }", "(let (A x) take a (otherwise {}))"),
    ("let A(x) = mut a.b otherwise { }", "(let (A x) mut (. a b) (otherwise {}))"),
    ("let v = view a[0]", "(let v view ([] a 0))"),
    ("let v = mut view a", "(let v mut view a)"),
    ("let f = take || 1", "(let f (lambda take 1))"),
    ("var x = 1", "(var x 1)"),
    ("var x: Int = 1", "(var x (type Int) 1)"),
    ("a = b", "(= a b)"),
    ("(a, b.c) = (b, a)", "(= (tuple a (. b c)) (tuple b a))"),
    ("a[0] += 1; a.b -= 1; f() *= 2", "(+= ([] a 0) 1) (-= (. a b) 1) (*= (call f) 2)"),
    ("a /= b; a %= b; a &= b; a |= b", "(/= a b) (%= a b) (&= a b) (|= a b)"),
    ("a ^= b; a <<= b; a >>= b", "(^= a b) (<<= a b) (>>= a b)"),
    ("return", "(return)"),
    ("return a", "(return a)"),
    ("fail E.A", "(fail (. E A))"),
    ("yield a", "(yield a)"),
    ("loop { break; break 1; continue }", "(loop {(break) (break 1) (continue)})"),
    ("defer { a }", "(defer {a})"),
    ("while a < b { c }", "(while (< a b) {c})"),
    ("for x in a { }", "(for x a {})"),
    ("for mut x in mut a.b { }", "(for mut x (mut (. a b)) {})"),
    ("par for i in 0..9 { }", "(for par i (.. 0 9) {})"),
    ("for x in mut |a| a { }", "(for x (lambda mut (param a) a) {})"),
    ("1; 1.5; \"t\"; 'c'; true; false; self", "1 1.5 \"t\" 'c' true false self"),
    (
        "(); (a); (a, b); (a, b,); (a, b, c, d)",
        "(tuple) (group a) (tuple a b) (tuple a b) (tuple a b c d)",
    ),
    ("[]; [a]; [a, b,]", "(list) (list a) (list a b)"),
    ("|| a", "(lambda a)"),
    ("|a, mut b: B, take c| { a }", "(lambda (param a) (param mut b B) (param take c) {a})"),
    ("mut |a| a + 1", "(lambda mut (param a) (+ a 1))"),
    ("a..b; a..=b + 1", "(.. a b) (..= a (+ b 1))"),
    (
        "f(); f(a, b: c,); f(mut a, x: take b.c)",
        "(call f) (call f a (b: c)) (call f (mut a) (x: (take (. b c))))",
    ),
    ("f(take |x| x, mut || a)", "(call f (lambda take (param x) x) (lambda mut a))"),
    ("a.b.0?.c()", "(call (. (? (. (. a b) 0)) c))"),
    (
        "a[1]; a[1, B,]; a[ice B, dyn C, fn()]",
        "([] a 1) ([] a 1 B) ([] a (ice B) (dyn C) (fn-type))",
    ),
    (
        "a[..]; a[1..]; a[..2]; a[..=2]; a[1..2]",
        "([] a (.. _ _)) ([] a (.. 1 _)) ([] a (.. _ 2)) ([] a (..= _ 2)) ([] a (.. 1 2))",
    ),
    (
        "a[1..=2]; a[.., 1..]; a[|x| x]; a[take || 1]",
        "([] a (..= 1 2)) ([] a (.. _ _) (.. 1 _)) ([] a (lambda (param x) x)) ([] a (lambda take 1))",
    ),
    ("a[once fn()]; a[extern \"c\" fn()]", "([] a (fn-type once)) ([] a (fn-type (extern \"c\")))"),
    ("a[i.., j]; ((a, b), c) = d", "([] a (.. i _) j) (= (tuple (tuple a b) c) d)"),
    ("List[Int].new()", "(call (. ([] List Int) new))"),
    ("if a { b }", "(if a {b})"),
    ("if a { b } else { c }", "(if a {b} (else {c}))"),
    ("if a { } else if b { } else { c }", "(if a {} (else (if b {} (else {c}))))"),
    ("if if a { b } else { c } { d }", "(if (if a {b} (else {c})) {d})"),
    ("if let Some(x) = a { }", "(if (let (Some x) a) {})"),
    ("if let Some(x) = take a { }", "(if (let (Some x) take a) {})"),
    ("match a { _ => b }", "(match a (arm _ b))"),
    (
        "match take a { A(x) if x => { b }, _ => return, }",
        "(match take a (arm (A x) (if x) {b}) (arm _ (return)))",
    ),
    (
        "match mut a {\n A => fail b\n B => break\n C => break 1\n _ => continue\n}",
        "(match mut a (arm A (fail b)) (arm B (break)) (arm C (break 1)) (arm _ (continue)))",
    ),
    ("match a { A => return b }", "(match a (arm A (return b)))"),
    ("unsafe { a }; do { b }", "(unsafe {a}) (do {b})"),
    ("arena x { a }; tasks g { b }", "(arena x {a}) (tasks g {b})"),
    ("-a.b", "(- (. a b))"),
    ("not a == b", "(not (== a b))"),
    ("freeze f(x)?", "(freeze (? (call f x)))"),
    ("thaw ~a", "(thaw (~ a))"),
    ("take |x| x + 1", "(lambda take (param x) (+ x 1))"),
];

#[test]
fn code_has_its_tree() {
    for (source, tree) in CODE {
        assert_eq!(code(source), *tree, "{source}");
    }
}

#[test]
fn code_with_a_missing_token_never_ends_the_program() {
    for (source, _) in CODE {
        let source = format!("fn f() {{ {source} }}");
        let mut files = FileTable::default();
        let file = files.add("a", source.as_bytes().to_vec()).expect("a good file");
        for token in lex(&files, file, &mut Sink::default()) {
            let start = token.span.start as usize;
            for text in [
                source[..start].to_string(),
                format!("{} => {}", &source[..start], &source[start..]),
            ] {
                assert!(run(&text).1.len() <= 1, "{text}");
            }
        }
    }
}

#[test]
fn tighter_operators_come_first() {
    // One operator of each level, loosest first.
    let levels = ["or", "and", "==", "|", "^", "&", "<<", "+", "*"];
    for (index, loose) in levels.iter().enumerate() {
        for tight in &levels[index + 1..] {
            assert_eq!(
                code(&format!("a {loose} b {tight} c")),
                format!("({loose} a ({tight} b c))")
            );
            assert_eq!(
                code(&format!("a {tight} b {loose} c")),
                format!("({loose} ({tight} a b) c)")
            );
        }
        if *loose != "==" {
            assert_eq!(
                code(&format!("a {loose} b {loose} c")),
                format!("({loose} ({loose} a b) c)")
            );
        }
    }
    for (word, position) in [("or", 0), ("and", 0), ("==", 1), ("+", 1)] {
        let wanted = [format!("({word} (not a) b)"), format!("(not ({word} a b))")];
        assert_eq!(code(&format!("not a {word} b")), wanted[position]);
    }
    // A range is looser than every operator, and a closure takes all that follows.
    for operator in &levels {
        let (left, right) = (format!("a {operator} b"), format!("c {operator} d"));
        let wanted = format!("(({operator} a b) ({operator} c d))");
        assert_eq!(code(&format!("{left}..{right}")), wanted.replacen('(', "(.. ", 1));
        assert_eq!(code(&format!("{left}..={right}")), wanted.replacen('(', "(..= ", 1));
        assert_eq!(code(&format!("|x| {left}")), format!("(lambda (param x) ({operator} a b))"));
    }
    assert_eq!(code("not a..not b"), "(.. (not a) (not b))");
    assert_eq!(code("|x| a..b"), "(lambda (param x) (.. a b))");
    assert_eq!(code("-a * b"), "(* (- a) b)");
    assert_eq!(code("not not a"), "(not (not a))");
    for symbols in [
        &["!=", "<=", ">=", "<", ">"][..],
        &["-", "+%", "-%", "+|", "-|", "*%", "*|", "/", "%", ">>"],
    ] {
        for symbol in symbols {
            assert_eq!(code(&format!("a {symbol} b")), format!("({symbol} a b)"));
        }
    }
}

#[test]
fn texts_have_parts() {
    for (text, tree) in [
        (r#""${a}${b}""#, r#"(text a b)"#),
        (r#""a ${x + 1} b""#, r#"(text "a " (+ x 1) " b")"#),
        (r#""é${ a }ü""#, r#"(text "é" a "ü")"#),
        (r#""${a.b(c, mut d)[2]?.e}""#, r#"(text (. (? ([] (call (. a b) c (mut d)) 2)) e))"#),
        (r#""${|x| x}: ${(a, b)}""#, r#"(text (lambda (param x) x) ": " (tuple a b))"#),
        (r#""\${a}""#, r#""\${a}""#),
        (r#""\\${a}""#, r#"(text "\\" a)"#),
        (r#""\u{41}\"$${a}$""#, r#"(text "\u{41}\"$" a "$")"#),
        (r#""$""#, r#""$""#),
        (r#""$a {b} $$ }""#, r#""$a {b} $$ }""#),
        (r#""""#, r#""""#),
        (r#"f("${a}", "b") + "${c}""#, r#"(+ (call f (text a) "b") (text c))"#),
    ] {
        assert_eq!(code(text), tree, "{text}");
    }
    assert_eq!(good("@a(\"${b}\") fn f() {}"), "(fn (@ a (text b)) f {})");
}

#[test]
fn bad_parts_of_texts_are_explained() {
    for (text, message) in [
        (r#""${}""#, "E0106@3 bad `${}` in text | expected an expression, found `}`"),
        (r#""é${ }""#, "E0106@6 bad `${}` in text | expected an expression, found `}`"),
        (r#""a${b""#, "E0106@2 bad `${}` in text | `${` is not closed before the text ends"),
        (r#""${a}${""#, "E0106@5 bad `${}` in text | `${` is not closed before the text ends"),
        (r#""${a[\"b\"]}""#, "E0106@6 bad `${}` in text | `\"` cannot stand inside `${...}`"),
        (r#""${'b'}""#, "E0106@3 bad `${}` in text | `'` cannot stand inside `${...}`"),
        (r#""${do { a }}""#, "E0106@6 bad `${}` in text | `{` cannot stand inside `${...}`"),
        (r#""${a b}""#, "E0106@5 bad `${}` in text | expected `}`, found a name"),
        (r#""${(a}""#, "E0106@3 bad `${}` in text | `(` is not closed"),
        (r#""${a +}""#, "E0106@6 bad `${}` in text | expected an expression, found `}`"),
        (r#""${a < b < c}""#, "E0106@9 bad `${}` in text | comparisons cannot be chained"),
        (r#""${a.fn}""#, "E0106@5 bad `${}` in text | `fn` is a reserved word"),
        (r#""${a\n}""#, "E0106@4 bad `${}` in text | unexpected character `\\`"),
        (r#""${1x}""#, "E0106@4 bad `${}` in text | unknown number ending `x`"),
        (r#""${a\n\n}""#, "E0106@4 bad `${}` in text | unexpected character `\\`"),
        (r#""${a; b}""#, "E0106@4 bad `${}` in text | expected `}`, found `;`"),
        (r#""${a["b"]}""#, "E0106@5 bad `${}` in text | `\"` cannot stand inside `${...}`"),
        (r#""${a // b}""#, "E0106@5 bad `${}` in text | a comment cannot stand inside `${...}`"),
        (r#""${/// a}""#, "E0106@3 bad `${}` in text | a comment cannot stand inside `${...}`"),
    ] {
        assert_eq!(code_error(text), message, "{text}");
    }
    let brackets =
        |count: usize| format!("fn f() {{ \"${{{}a{}}}\" }}", "(".repeat(count), ")".repeat(count));
    good(&brackets(255));
    assert!(error(&brackets(256)).contains("nesting is deeper than 256"));
    assert!(error(&brackets(256)).starts_with("E0110"));
    let many_parts = format!("fn f() {{ \"${{({}a)}}\" }}", "a, ".repeat(255));
    assert!(error(&many_parts).starts_with("E0111"));
    assert!(error(&many_parts).ends_with("too many parts in this tuple"));
}

#[test]
fn a_text_with_quotes_inside_ends_where_it_was_meant_to() {
    for inside in [
        r#"c.join("\n")"#,
        r#"c("$5 $")"#,
        r#"c("día", "it's", "1st", "0x", "\\d+", "}", "{", "", "// c", "${b}")"#,
        r#"s.replace('}', "").a('"').b('\'').c('"#,
        r##"P{x: 1}.show("#")"##,
        "do { a }",
        "|x| { x }",
    ] {
        let text = format!("g(\"é ${{{inside}}} d\", b c)\n1 = 2");
        let (_, errors) = run(&format!("fn f() {{\n{text}\n}}"));
        let codes: Vec<&str> = errors.iter().map(|error| &error[..5]).collect();
        assert_eq!(codes, ["E0106", "E0105"], "{text}: {errors:?}");
        assert!(errors[0].ends_with("cannot stand inside `${...}`"), "{errors:?}");
    }
    // Here nobody can know it.
    let two = "fn f() {\n g(\"${a\", \"${b\")\n \"${a[\"b]}\" é\n 1 = 2\n}";
    let codes: Vec<String> = run(two).1.iter().map(|error| error[..5].to_string()).collect();
    assert_eq!(codes, ["E0106", "E0106", "E0106", "E0105"]);
}

#[test]
fn many_bad_texts_in_one_line_are_fast() {
    let start = std::time::Instant::now();
    let (_, errors) = run(&format!("fn f() {{ {} }}", "\"${a\" ".repeat(100_000)));
    assert!(errors.len() > 99_000);
    assert!(start.elapsed().as_secs() < 8, "{:?}", start.elapsed());
}

#[test]
fn five_mistakes_give_five_errors() {
    for (source, codes) in [
        (
            "fn a() { let x = }\nfn b() { c d }\nfn e(f) {}\nstruct G { h Int, i: J }\nconst k = 1",
            vec!["E0101"; 5],
        ),
        (
            "fn f() {\n a b\n let = 1\n f(1 2)\n g[\n if { c }\n h\n}",
            vec!["E0101", "E0101", "E0101", "E0101"],
        ),
        ("fn f() {\n if a {\n  b c\n  d\n }\n e f\n}", vec!["E0101"; 2]),
        ("struct A {\n a\n b: C\n c D\n}\nenum B {\n 1\n c(\n}\nenum D {}", vec!["E0101"; 5]),
        (
            "trait T {\n fn a(\n type\n fn b()\n x\n}\nimpl T {\n struct B {}\n pub x\n fn f() {}\n}",
            vec!["E0103", "E0103", "E0101", "E0101", "E0101"],
        ),
        ("extern \"c\" {\n fn a(x)\n b\n fn c()\n}", vec!["E0101"; 2]),
        ("fn f() { f(a; b); c d }", vec!["E0101"; 2]),
        ("fn a() {} }\nfn b() { c d }\n)\nfn e() { f g }", vec!["E0101"; 4]),
        ("x y\nz", vec!["E0101"; 2]),
        ("trait T {\n pub fn a()\n b c\n}", vec!["E0101"; 2]),
        ("fn f() {\n a b { ( }\n c d\n}", vec!["E0101"; 2]),
        ("use a; type B\n= C", vec!["E0101"]),
        ("fn f() { a b; = 1; c }", vec!["E0101"]),
        ("fn a() {\nif b c {\nlet d = e\n}\n}\nfn f() {\n g h\n}", vec!["E0101"; 2]),
        ("fn f() {\n if a b { (\n }; c d\n}", vec!["E0101"; 2]),
        // The line of `d` shows that the block of `if` was over before.
        ("fn a() {\n  if b {\n    c()\n  d()\n  let = 1\n}\nfn e() {}", vec!["E0101"]),
    ] {
        let (_, errors) = run(source);
        let found: Vec<&str> = errors.iter().map(|error| &error[..5]).collect();
        assert_eq!(found, codes, "{source}: {errors:#?}");
    }
}

#[test]
fn a_missing_brace_does_not_hide_the_next_functions() {
    for first in [
        "fn a() { b",
        "fn a() {\n if b {\n c\n}",
        "fn a() {\n match b { c => {\n d\n }",
        "fn a() {\n f(b c {\n",
        "struct A {\n b: C",
        "enum A {\n b",
        "impl A {\n fn b() {\n c\n}\n",
        "impl A {\n fn b() {\n c\n pub fn d() {}\n}",
        "trait A {\n fn b()\n struct C {}\n",
        "fn a(b {\n c\n}",
    ] {
        let source =
            format!("{first}\npub fn b() {{ c }}\n\n@x\nfn c() {{\n d e\n}}\nconst F: G = 1");
        let (tree, errors) = run(&source);
        assert_eq!(errors.len(), 2, "{source}\n{errors:#?}\n{tree}");
        assert!(
            errors.iter().any(|error| error.ends_with("expected `}`, found a name")),
            "{errors:?}"
        );
        assert!(tree.contains("(const F G 1)"), "{tree}");
    }
}

/// Programs as people write them, each line that holds a mistake marked with `//!`. There is one error for each, in that
/// line or at the start of the next one.
const MISTAKES: &[&str] = &[
    "fn main() //!\n    let a = 1\n    let b = 2\n    print(a)\n}\n\nfn b() {\n    let = 1 //!\n}",
    "fn main() {\n    for x in xs //!\n        print(x)\n    }\n    print(\"after\")\n    let = 2 //!\n}",
    "impl A {\n    fn a(self) //!\n        let b = 2\n        b\n    }\n\n    fn b(self) {\n        c d //!\n    }\n}",
    "struct P //!\n    x: Int\n    y: Int\n}\n\nfn b() {\n    let = 1 //!\n}",
    "fn a() {\n    print(\"x\" //!\n    let = 1 //!\n    let b 2 //!\n    c d //!\n    f(,) //!\n}",
    "fn a() {\n    let v = [1, 2) //!\n    let = 1 //!\n}\n\nfn b() {\n    x(a] //!\n    let = 1 //!\n}",
    "fn a() //!\n    x()\n}\n\nfn b() {\n    if y {\n        z()\n} //!\n\nfn c() {\n    let = 1 //!\n}",
    "fn a() {\n    if x {\n        y() //!\n    else {\n        z()\n    }\n    a b //!\n}\n\nfn b() {\n    let = 1 //!\n}",
    "fn a() {\n    if x {\n        y()\n    } esle { //!\n        z()\n    }\n    w()\n}",
    "fn a() {\n    match x {\n        1 => a b, //!\n        _ => c,\n    }\n    d e //!\n}",
    "fn a() {\n    x()\n    }\n    y() //!\n    z()\n}\n\nfn b() {\n    let = 1 //!\n}",
    "fn a() {\n    use b.c //!\n    fn d() { //!\n    }\n    const E: F = 1 //!\n    x()\n}\n\nfn b() {\n    let = 1 //!\n}",
    "fn a() {{ //!\n    b()\n}\n\nfn b() {\n    if c {{ //!\n        d()\n    }\n    e f //!\n}",
    "fn a() { b c //!\n    d e //!\n}\n\nfn b() { let = (1 //!\n}\n\nfn c() { d e } //!",
    "fn a() {\n    let b = c(d, |e| {\n        e + 1 //!\n    )\n    let = 2 //!\n}",
    "fn a() {\n    match b {\n        1 => {\n            c() //!\n        _ => d(),\n    }\n    e()\n    let = 2 //!\n}",
    "impl A {\n    fn b() {\n        c() //!\n\nextern \"c\" {\n    fn d(e) //!\n}",
    "fn f() {\n    a(); if c {\n        d()\n    } else q { //!\n        w()\n    }\n    b(1 2) //!\n    e(3 4) //!\n}",
    "fn f() {\n    a(); if c {\n        if d {\n            let = 2 //!\n        }\n    } else q { //!\n        w()\n    }\n    e(3 4) //!\n}",
    "fn a() {\n    let b = [|e| {\n        e + 1 //!\n    ]\n    let = 2 //!\n}",
    "fn a() {\n    match b {\n        1 => c, //!\n\n    let d = 1\n    let = 2 //!\n}",
    "fn a() {\nb c //!\n}\n\nfn d() {\n    e f //!\n}",
    "funk a() { //!\n    b()\n    c()\n}\n\nfn b() {\n    c d //!\n}",
    "fn a(b: Int, { //!\n    c()\n}\n\nfn d() {\n    e f //!\n}",
    "struct A {\n    a: Int\n    b Int //!\n    c: [Int //!\n    d: Int\n}\n\n@x\npub fn b() {\n    c d //!\n}",
    "struct A {\n    a: Int\n//!\n@x(1)\npub fn b() {\n    c d //!\n}",
    "trait A {\n    fn a(self)\n    fun b(self) //!\n    type //!\n    fn c(self)\n}\n\nconst A: B = //!\nconst C: D = 1",
    "fn a() {\n    let b = Point{x: 1} //!\n    let c = f(1,\n        2,\n        3 4) //!\n    let d = b. //!\n}",
    "impl A {\n    fn b(self) {\n        c()\n//!\n    pub fn d(self) {\n        e f //!\n    }\n}\n\nfn g() {\n    h i //!\n}",
];

#[test]
fn each_mistake_gives_one_error() {
    for source in MISTAKES {
        let (_, errors) = run(source);
        let lines: Vec<usize> = errors
            .iter()
            .map(|error| {
                let at = error[6..].split("..").next().and_then(|at| at.parse().ok());
                source[..at.expect("an error has a place")].matches('\n').count() + 1
            })
            .collect();
        let wanted: Vec<usize> = (1..)
            .zip(source.lines())
            .filter(|(_, line)| line.contains("//!"))
            .map(|(n, _)| n)
            .collect();
        let fits = lines.len() == wanted.len()
            && lines.iter().zip(&wanted).all(|(line, wanted)| (*wanted..wanted + 3).contains(line));
        assert!(fits, "errors in {lines:?}, wanted {wanted:?}\n{source}\n{errors:#?}");
    }
}

#[test]
fn the_indentation_of_a_good_program_does_not_matter() {
    for (source, tree) in ITEMS {
        for indentation in ["", "  ", "\t\t\t"] {
            let lines = source.lines().map(|line| format!("\n{indentation}{}", line.trim_start()));
            assert_eq!(good(&lines.collect::<String>()), *tree);
        }
    }
    good("fn f() {\nunsafe { a }\nlet b = c\n}\n  @a(1)\n  pub fn g() {\n }");
    good("    impl A {\nfn f() {\nb\n}\n@x\npub unsafe fn g() {}\nconst fn h() {}\ntype I = J\n}");
    good(
        "    struct A {\n@a(b, c)\npub x: fn(D)\n}\n  enum B {\nc\n}\ntrait C {\ntype D\nfn e()\n}",
    );
}

#[test]
fn many_bad_attributes_are_fast() {
    let start = std::time::Instant::now();
    for line in ["@a\n", "@a(\n", "@a(1)\n"] {
        let (_, errors) = run(&format!("fn f() {{\n{}", line.repeat(50_000)));
        assert!(!errors.is_empty());
    }
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

#[test]
fn an_error_node_stands_for_what_is_bad() {
    let (tree, _) = run("fn f() { a; b c; d }\nlet\nfn g() { 1 2; }");
    assert_eq!(tree, "(fn f {a (error) d})\n(error)\n(fn g {(error);})\n");
}

/// What a user sees. Item 1.10 moves the files to `tests/ui/recovery`.
#[test]
fn recovery_snapshots() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/parser/recovery");
    for name in ["five-mistakes", "missing-brace"] {
        let source = std::fs::read(format!("{folder}/{name}.icy")).expect("the program is there");
        let mut files = FileTable::default();
        let file = files.add(&format!("{name}.icy"), source).expect("a good file");
        let mut sink = Sink::default();
        parse(&files, file, &mut sink);
        let mut shown = Vec::new();
        ice_base::render(&sink.finish(), &files, ice_base::Format::Plain, &mut shown)
            .expect("memory can be written");
        let wanted = std::fs::read_to_string(format!("{folder}/{name}.stderr"));
        let wanted = wanted.expect("the snapshot is there").replace("\r\n", "\n");
        assert_eq!(String::from_utf8_lossy(&shown), wanted, "{name}");
    }
}

#[test]
fn a_hidden_character_in_a_text_is_reported_once() {
    let text = "\"${a\u{202E}}\"";
    assert_eq!(code_error(text), "E0008@4 hidden text-direction character is not allowed");
}

#[test]
fn code_after_a_mistake_that_is_clear_is_still_read() {
    for (text, codes) in [
        ("2 = a; 1 = b; \"${}\"", ["E0105", "E0105", "E0106"]),
        ("1 = a; 2 = b; c d", ["E0105", "E0105", "E0101"]),
    ] {
        let (_, errors) = run(&format!("fn f() {{ {text} }}"));
        let found: Vec<&str> = errors.iter().map(|error| &error[..5]).collect();
        assert_eq!(found, codes);
    }
}

#[test]
fn bad_code_is_explained() {
    for (text, message) in [
        ("a < b < c", "E0104@6 comparisons cannot be chained"),
        ("a == b != c", "E0104@7 comparisons cannot be chained"),
        ("1 = a", "E0105@0 cannot assign to this expression"),
        ("(a, 1) = b", "E0105@0 cannot assign to this expression"),
        ("(a, b) += c", "E0105@0 cannot assign to this expression"),
        ("() = a", "E0105@0 cannot assign to this expression"),
        ("a + b = c", "E0105@0 cannot assign to this expression"),
        ("a; break = b", "E0101@9 expected an expression, found `=`"),
        ("a b", "E0101@2 expected `}`, found a name"),
        ("a == not b", "E0101@5 expected an expression, found `not`"),
        ("a +", "E0101@4 expected an expression, found `}`"),
        ("f(a b)", "E0101@4 expected `)`, found a name"),
        ("f(take)", "E0101@6 expected an expression, found `)`"),
        ("a.", "E0101@3 expected a name, found `}`"),
        ("a[]", "E0101@2 expected an expression, found `]`"),
        ("|a", "E0101@3 expected `|`, found `}`"),
        ("|a: | a", "E0101@4 expected a type, found `|`"),
        ("if a b", "E0101@5 expected `{`, found a name"),
        ("if let a b", "E0101@9 expected `=`, found a name"),
        ("if a { } else b", "E0101@14 expected `{`, found a name"),
        ("match a { }", "E0101@10 expected a pattern, found `}`"),
        ("match a { b c }", "E0101@12 expected `=>`, found a name"),
        ("match a { b => c d => e }", "E0101@17 expected `}`, found a name"),
        ("arena { }", "E0101@6 expected a name, found `{`"),
        ("let a", "E0101@6 expected `=`, found `}`"),
        ("let type = 1", "E0103@4 `type` is a reserved word"),
        ("let A(x) = take a", "E0101@18 expected `otherwise`, found `}`"),
        ("var 1", "E0101@4 expected a name, found a number"),
        ("let a = mut b", "E0101@14 expected `otherwise`, found `}`"),
        ("var a: Int", "E0101@11 expected `=`, found `}`"),
        ("par a", "E0101@4 expected `for`, found a name"),
        ("for a b", "E0101@6 expected `in`, found a name"),
        ("fail", "E0101@5 expected an expression, found `}`"),
        ("f(type: 1)", "E0103@2 `type` is a reserved word"),
        ("defer a", "E0101@6 expected `{`, found a name"),
        ("loop a", "E0101@5 expected `{`, found a name"),
        ("unsafe a", "E0101@7 expected `{`, found a name"),
        ("do a", "E0101@3 expected `{`, found a name"),
        ("while a b", "E0101@8 expected `{`, found a name"),
        ("for a in b c", "E0101@11 expected `{`, found a name"),
        ("arena a b", "E0101@8 expected `{`, found a name"),
        ("tasks a b", "E0101@8 expected `{`, found a name"),
        ("match a b", "E0101@8 expected `{`, found a name"),
        ("a..", "E0101@4 expected an expression, found `}`"),
    ] {
        assert_eq!(code_error(text), message, "{text}");
    }
}

#[test]
fn chains_and_brackets_in_code_have_a_limit() {
    with_stack(chains_and_brackets_in_code_have_a_limit_inside);
}

fn chains_and_brackets_in_code_have_a_limit_inside() {
    // The body of the function is one level.
    for (start, step, end) in [
        ("a", " + a", ""),
        ("a", ".b", ""),
        ("a", "?", ""),
        ("a", "()", ""),
        ("", "-", "a"),
        ("", "not ", "a"),
        ("", "|| ", "a"),
    ] {
        code(&format!("{start}{}{end}", step.repeat(255)));
        assert!(
            code_error(&format!("{start}{}{end}", step.repeat(256))).starts_with("E0110"),
            "{step}"
        );
        assert!(
            code_error(&format!("{start}{}{end}", step.repeat(50_000))).starts_with("E0110"),
            "{step}"
        );
    }
    // The condition and body of the first `if` stand before each `else`. What follows `if` is one level.
    let ifs = |count: usize| format!("if a {{ }}{}", " else if a { }".repeat(count));
    code(&ifs(254));
    assert!(code_error(&ifs(255)).starts_with("E0110"));
    // What is deep inside the first part counts together with the chain after it.
    let mixed = |brackets: usize, steps: usize| {
        format!("{}a{}{}", "(".repeat(brackets), ")".repeat(brackets), " * a".repeat(steps))
    };
    code(&mixed(100, 155));
    assert!(code_error(&mixed(100, 156)).starts_with("E0110"));
}

#[test]
fn nested_conditions_have_a_limit() {
    with_stack(nested_conditions_have_a_limit_inside);
}

fn nested_conditions_have_a_limit_inside() {
    let ifs = |count: usize| format!("{}a{}", "if ".repeat(count), " {}".repeat(count));
    let matches =
        |count: usize| format!("{}a{}", "match ".repeat(count), " { _ => 1 }".repeat(count));
    for nested in [ifs, matches] {
        code(&nested(255));
        assert!(code_error(&nested(256)).starts_with("E0110"));
        assert!(code_error(&nested(100_000)).starts_with("E0110"));
    }
    assert!(code_error(&"if ".repeat(100_000)).starts_with("E0110"));
}

/// Every part of an expression counts together with a chain after it, wherever it stands.
#[test]
fn depth_cannot_hide_in_an_earlier_part() {
    with_stack(depth_cannot_hide_in_an_earlier_part_inside);
}

fn depth_cannot_hide_in_an_earlier_part_inside() {
    let long = format!("a{}", " + b".repeat(200));
    for whole in [
        "({}, 0)",
        "[{}, 0]",
        "f({}, 0)",
        "f(x: mut {}, 0)",
        "f({}..0)",
        "x[{}, 0]",
        "x[{}..0]",
        "x[{}..]",
        "(|c| {})",
        "(match {} { _ => 0 })",
        "(match a { _ if {} => 0 })",
        "(match a { _ => { {} }, _ => 0 })",
        "do { {}; 0 }",
        "(if {} { 0 })",
        "(if a { {} } else { 0 })",
        "(if a { 0 } else if {} { 0 } else { 0 })",
        "do { while {} { } }",
        "do { for c in {} { } }",
        "do { let c = {}; 0 }",
        "do { return {} }",
        "-({})",
        "do { c = {} }",
        "({}?.b)",
    ] {
        let part = whole.replacen("{}", &long, 1);
        code(&part);
        let message = code_error(&format!("{part}{}", " * c".repeat(100)));
        assert!(message.starts_with("E0110"), "{whole}: {message}");
        // What stands in another statement does not count.
        code(&format!("{part}; c{}", " * c".repeat(100)));
    }
    let types = format!("a[{}B{}]{}", "[".repeat(200), "]".repeat(200), ".b".repeat(100));
    assert!(code_error(&types.replacen('[', "[fn() -> ", 1)).starts_with("E0110"));
}

/// The kind and text of every node, in the order in which they are finished.
fn places(source: &str) -> Vec<String> {
    let mut files = FileTable::default();
    let file = files.add("a", source.as_bytes().to_vec()).expect("a good file");
    let mut sink = Sink::default();
    let tree = parse(&files, file, &mut sink);
    assert_eq!(errors_of(sink), Vec::<String>::new());
    let show = |(node, span): (&Node, Span)| {
        let name = format!("{node:?}");
        let inner = ["Type(", "Pattern(", "Statement(", "Expression("].iter();
        let name =
            inner.fold(name.as_str(), |name, outer| name.strip_prefix(outer).unwrap_or(name));
        let end = name.find([' ', '(', ')']).unwrap_or(name.len());
        format!("{} {}", &name[..end], &source[span.start as usize..span.end as usize])
    };
    tree.nodes().map(show).collect()
}

#[test]
fn nodes_know_their_place() {
    for (source, wanted) in PLACES {
        assert_eq!(places(source), *wanted, "{source}");
    }
}

/// Checked by eye. A part that is wrong here would put the `^^^^` of a message in the wrong place.
const PLACES: &[(&str, &[&str])] = &[
    (
        "@a(1, x: mut b) pub fn f[T: A + B](mut self, x: c.D[E, 4] = 1) -> maybe view T from x ! E { }",
        &[
            "Literal 1",
            "Argument 1",
            "Name b",
            "Argument x: mut b",
            "Attribute @a(1, x: mut b)",
            "Name A",
            "Path A",
            "Name B",
            "Path B",
            "Generic T: A + B",
            "Parameter mut self",
            "Name c",
            "Name D",
            "Name E",
            "Path E",
            "Number 4",
            "Path c.D[E, 4]",
            "Literal 1",
            "Parameter x: c.D[E, 4] = 1",
            "Name T",
            "Path T",
            "Name x",
            "Lent maybe view T from x",
            "Name E",
            "Path E",
            "Block { }",
            "Item @a(1, x: mut b) pub fn f[T: A + B](mut self, x: c.D[E, 4] = 1) -> maybe view T from x ! E { }",
        ],
    ),
    (
        "trait T { type I: A\n fn g() }\nimpl A for B { type I = C\n fn h() { } }",
        &[
            "Name A",
            "Path A",
            "Item type I: A",
            "Item fn g()",
            "Item trait T { type I: A\n fn g() }",
            "Name A",
            "Path A",
            "Name B",
            "Path B",
            "Name C",
            "Path C",
            "Item type I = C",
            "Block { }",
            "Item fn h() { }",
            "Item impl A for B { type I = C\n fn h() { } }",
        ],
    ),
    (
        "struct S { @a pub b: C, }\nenum E { A(x: B, C), D }\nuse a.{b, c}",
        &[
            "Attribute @a",
            "Name C",
            "Path C",
            "Field @a pub b: C",
            "Item struct S { @a pub b: C, }",
            "Name B",
            "Path B",
            "CaseField x: B",
            "Name C",
            "Path C",
            "CaseField C",
            "Case A(x: B, C)",
            "Case D",
            "Item enum E { A(x: B, C), D }",
            "Name a",
            "Name b",
            "Name c",
            "Item use a.{b, c}",
        ],
    ),
    (
        "type A = fn(mut [B], ice C) -> (D, dyn E)",
        &[
            "Name B",
            "Path B",
            "Sequence [B]",
            "TypeParameter mut [B]",
            "Name C",
            "Path C",
            "Ice ice C",
            "TypeParameter ice C",
            "Name D",
            "Path D",
            "Name E",
            "Path E",
            "Dyn dyn E",
            "Tuple (D, dyn E)",
            "Function fn(mut [B], ice C) -> (D, dyn E)",
            "Item type A = fn(mut [B], ice C) -> (D, dyn E)",
        ],
    ),
    (
        "fn f() { let (a, B(x: _)) | -1: T = view c; a.b += -1 }",
        &[
            "Name a",
            "Path a",
            "Name B",
            "Any _",
            "PatternArgument x: _",
            "Path B(x: _)",
            "Tuple (a, B(x: _))",
            "Literal -1",
            "Or (a, B(x: _)) | -1",
            "Name T",
            "Path T",
            "Name c",
            "Let let (a, B(x: _)) | -1: T = view c",
            "Name a",
            "Field a.b",
            "Literal 1",
            "Unary -1",
            "Assign a.b += -1",
            "Block { let (a, B(x: _)) | -1: T = view c; a.b += -1 }",
            "Item fn f() { let (a, B(x: _)) | -1: T = view c; a.b += -1 }",
        ],
    ),
    (
        "fn f() { for x in 0..9 { return a? }; if let A = take b { } else { c; } }",
        &[
            "Name x",
            "Path x",
            "Literal 0",
            "Literal 9",
            "Range 0..9",
            "Name a",
            "Try a?",
            "Jump return a?",
            "Block { return a? }",
            "For for x in 0..9 { return a? }",
            "Name A",
            "Path A",
            "Name b",
            "Matches let A = take b",
            "Block { }",
            "Name c",
            "Block { c; }",
            "If if let A = take b { } else { c; }",
            "Block { for x in 0..9 { return a? }; if let A = take b { } else { c; } }",
            "Item fn f() { for x in 0..9 { return a? }; if let A = take b { } else { c; } }",
        ],
    ),
    (
        "fn f() { match a { b if c => d(e), _ => break }; |x: A| [x[1..], (y), ()] }",
        &[
            "Name a",
            "Name b",
            "Path b",
            "Name c",
            "Name d",
            "Name e",
            "Argument e",
            "Call d(e)",
            "Arm b if c => d(e)",
            "Any _",
            "Jump break",
            "Arm _ => break",
            "Match match a { b if c => d(e), _ => break }",
            "Name A",
            "Path A",
            "Parameter x: A",
            "Name x",
            "Literal 1",
            "Range 1..",
            "Bracket x[1..]",
            "Name y",
            "Group (y)",
            "Tuple ()",
            "List [x[1..], (y), ()]",
            "Lambda |x: A| [x[1..], (y), ()]",
            "Block { match a { b if c => d(e), _ => break }; |x: A| [x[1..], (y), ()] }",
            "Item fn f() { match a { b if c => d(e), _ => break }; |x: A| [x[1..], (y), ()] }",
        ],
    ),
    (
        "trait T { @a fn g() }\nfn f() { var x: A = 1; while a { defer { b } } }",
        &[
            "Attribute @a",
            "Item @a fn g()",
            "Item trait T { @a fn g() }",
            "Name A",
            "Path A",
            "Literal 1",
            "Var var x: A = 1",
            "Name a",
            "Name b",
            "Block { b }",
            "Defer defer { b }",
            "Block { defer { b } }",
            "While while a { defer { b } }",
            "Block { var x: A = 1; while a { defer { b } } }",
            "Item fn f() { var x: A = 1; while a { defer { b } } }",
        ],
    ),
    (
        "const A: B = \"é${c + 1}d${e}\"",
        &[
            "Name B",
            "Path B",
            "TextPart é",
            "Name c",
            "Literal 1",
            "Binary c + 1",
            "TextPart d",
            "Name e",
            "Text \"é${c + 1}d${e}\"",
            "Item const A: B = \"é${c + 1}d${e}\"",
        ],
    ),
];
