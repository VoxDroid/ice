//! One or more tests for each sentence of `docs/spec/style.md`.

use ice_base::{Code, FileTable, MAX_FILE_SIZE};

use crate::{Failure, check, format};

fn run(source: &str) -> Result<String, Failure> {
    let mut files = FileTable::default();
    let file = files.add("a.icy", source.into()).expect("a good file");
    format(&files, file)
}

fn formatted(source: &str) -> String {
    run(source).unwrap_or_else(|failure| panic!("{failure:?}\n{source}"))
}

/// Each source becomes the text next to it, and that text stays as it is.
fn gives<S: AsRef<str>, W: AsRef<str>>(cases: &[(S, W)]) {
    for (source, wanted) in cases {
        let (source, wanted) = (source.as_ref(), wanted.as_ref());
        assert_eq!(formatted(source), wanted, "for {source:?}");
        assert_eq!(formatted(wanted), wanted, "the second run, for {source:?}");
    }
}

/// Texts that are in the style already.
fn keeps(texts: &[&str]) {
    let cases: Vec<(&str, &str)> = texts.iter().map(|&text| (text, text)).collect();
    gives(&cases);
}

/// A name of this length.
fn name(length: usize) -> String {
    "n".repeat(length)
}

#[test]
fn indentation_and_ends_of_lines() {
    gives(&[
        ("fn f() {\n\ta()   \n  b()\r\n}", "fn f() {\n    a()\n    b()\n}\n"),
        ("fn f() { a() }\r\n\r\n\r\n", "fn f() { a() }\n"),
        ("\n\n  fn   f ( )   {   }", "fn f() { }\n"),
        ("", ""),
        (" \n\t\n", ""),
    ]);
}

#[test]
fn a_line_has_at_most_100_characters() {
    // `fn f() { g(` and `) }` are 14 characters.
    let (fits, long) = (name(86), name(87));
    gives(&[(&format!("fn f() {{ g({fits}) }}"), &format!("fn f() {{ g({fits}) }}\n"))]);
    let wanted = format!("fn f() {{\n    g({long})\n}}\n");
    gives(&[(&format!("fn f() {{ g({long}) }}"), &wanted)]);
    // A column counts characters, not bytes.
    let text = "é".repeat(84);
    keeps(&[&format!("fn f() {{ g(\"{text}\") }}\n")]);
}

#[test]
fn texts_and_comments_are_never_broken() {
    let long = name(120);
    keeps(&[
        &format!("const A: Str =\n    \"{long}\"\n"),
        &format!("// {long}\nfn f() {{ }}\n"),
        &format!("fn f() {{\n    a()  // {long}\n}}\n"),
    ]);
}

#[test]
fn one_empty_line_between_items() {
    gives(&[
        (
            "fn a() {}\nfn b() {}\n\n\n\nconst C: Int = 1; const D: Int = 2",
            "fn a() { }\n\nfn b() { }\n\nconst C: Int = 1\n\nconst D: Int = 2\n",
        ),
        ("use a\nfn b() {}", "use a\n\nfn b() { }\n"),
        ("impl A { fn a() {}\nfn b() {} }", "impl A {\n    fn a() { }\n\n    fn b() { }\n}\n"),
    ]);
}

#[test]
fn empty_lines_stay_but_never_more_than_one_and_none_at_a_brace() {
    gives(&[
        (
            "fn f() {\n\n    a()\n\n\n\n    b()\n    c()\n\n}",
            "fn f() {\n    a()\n\n    b()\n    c()\n}\n",
        ),
        (
            "struct A {\n\n x: Int\n\n\n y: Int\n z: Int\n\n}",
            "struct A {\n    x: Int\n\n    y: Int\n    z: Int\n}\n",
        ),
        ("enum A {\n\n X\n\n Y\n\n}", "enum A {\n    X\n\n    Y\n}\n"),
        (
            "fn f() { match x {\n\n 1 => a\n\n 2 => b\n\n } }",
            "fn f() {\n    match x {\n        1 => a\n\n        2 => b\n    }\n}\n",
        ),
        ("use a\n\n\nuse b\nuse c", "use a\n\nuse b\nuse c\n"),
        (
            "trait T {\n fn a()\n fn b()\n\n\n fn c() }",
            "trait T {\n    fn a()\n    fn b()\n\n    fn c()\n}\n",
        ),
        // A function with a body is not one of those.
        (
            "trait T { fn a()\n fn b() {}\n type C\n fn d() }",
            "trait T {\n    fn a()\n\n    fn b() { }\n\n    type C\n    fn d()\n}\n",
        ),
        ("fn f() {\n\n // c\n\n}", "fn f() {\n    // c\n}\n"),
    ]);
}

#[test]
fn a_semicolon_becomes_a_line_break() {
    gives(&[
        ("fn f() { a(); b() }", "fn f() {\n    a()\n    b()\n}\n"),
        ("use b; use a", "use a\nuse b\n"),
        // After the last expression it changes the meaning.
        ("fn f() -> Int { a(); }", "fn f() -> Int { a(); }\n"),
        ("fn f() {\n    a()\n    b();\n}", "fn f() {\n    a()\n    b();\n}\n"),
        // After a statement that is no expression it does not.
        ("fn f() { x = 1; }", "fn f() { x = 1 }\n"),
        ("fn f() { return; }", "fn f() { return }\n"),
    ]);
}

#[test]
fn spaces_around_operators_and_after_commas() {
    gives(&[
        ("fn f(){x=a+b*c-d/e%f}", "fn f() { x = a + b * c - d / e % f }\n"),
        ("fn f(){x+=a==b and c!=d or not e}", "fn f() { x += a == b and c != d or not e }\n"),
        ("fn f(){g(a ,b,c:d)}", "fn f() { g(a, b, c: d) }\n"),
        ("fn f( a :Int ,b:Int=1)->Int!E{ a }", "fn f(a: Int, b: Int = 1) -> Int ! E { a }\n"),
        ("const A:Int=a<<2|b^c&d+%e*|f", "const A: Int = a << 2 | b ^ c & d +% e *| f\n"),
        ("const A:Int=a^b^c&d&e", "const A: Int = a ^ b ^ c & d & e\n"),
        (
            "fn f() {match x { A|B if c=>d , _=>e }}",
            "fn f() { match x { A | B if c => d, _ => e } }\n",
        ),
    ]);
}

#[test]
fn no_space_around_dots_and_after_prefixes() {
    gives(&[
        ("fn f() { a . b ?; c . 0 }", "fn f() {\n    a.b?\n    c.0\n}\n"),
        ("fn f() { for i in 0 .. n { } }", "fn f() { for i in 0..n { } }\n"),
        ("fn f() { x = a ..= b }", "fn f() { x = a..=b }\n"),
        ("fn f() { x = - a + ~ b - - c }", "fn f() { x = -a + ~b - -c }\n"),
        (
            "fn f() { x = freeze  a; y = thaw  b }",
            "fn f() {\n    x = freeze a\n    y = thaw b\n}\n",
        ),
        // Without the space, two numbers would become one with a point.
        ("fn f() { x . 0 . 1 }", "fn f() { x.0 .1 }\n"),
        ("fn f() { 1 . 0 }", "fn f() { 1 .0 }\n"),
        ("fn f() { 1 . a }", "fn f() { 1.a }\n"),
        (
            "fn f() { a[ .. ]; a[1 ..]; a[..= 2] }",
            "fn f() {\n    a[..]\n    a[1..]\n    a[..=2]\n}\n",
        ),
    ]);
}

#[test]
fn no_space_inside_brackets_and_before_those_of_a_call() {
    gives(&[
        ("fn f() { g ( [ a , b ] , ( c ) , ( ) ) }", "fn f() { g([a, b], (c), ()) }\n"),
        ("fn f() { a [ 0 ] ( 1 ) ? ( 2 ) }", "fn f() { a[0](1)?(2) }\n"),
        ("fn f [T] (x: List [ T ] ) { x.to [U32] () }", "fn f[T](x: List[T]) { x.to[U32]() }\n"),
        ("impl [T] A [T] for B [T] { }", "impl[T] A[T] for B[T] { }\n"),
        ("@ requires ( a > 0 ) fn f() {}", "@requires(a > 0)\nfn f() { }\n"),
        ("fn f() { not (a) }", "fn f() { not (a) }\n"),
    ]);
}

#[test]
fn one_space_inside_braces_but_none_in_a_use() {
    gives(&[
        ("fn f() {a}", "fn f() { a }\n"),
        ("struct A {}", "struct A { }\n"),
        ("struct A {x:Int,y:Int,}", "struct A { x: Int, y: Int }\n"),
        (
            "impl A {}\ntrait B {}\nextern \"c\" {}",
            "impl A { }\n\ntrait B { }\n\nextern \"c\" { }\n",
        ),
        ("use std.compare.{ Order , Ordering , }", "use std.compare.{Order, Ordering}\n"),
    ]);
}

#[test]
fn a_block_stays_on_one_line_only_if_it_was_and_may() {
    gives(&[
        ("fn f() {\n a }", "fn f() {\n    a\n}\n"),
        ("fn f() { let a = 1; a }", "fn f() {\n    let a = 1\n    a\n}\n"),
        // Empty braces are `{ }`, also if they stood on two lines.
        ("fn f() {\n}", "fn f() { }\n"),
        ("fn f() { // c\n}", "fn f() {  // c\n}\n"),
        ("fn f() { loop { a } }", "fn f() { loop { a } }\n"),
        // A block that cannot stay breaks those around it.
        ("fn f() { loop { a; b } }", "fn f() {\n    loop {\n        a\n        b\n    }\n}\n"),
    ]);
}

#[test]
fn else_and_otherwise_stand_on_the_line_before_them() {
    gives(&[
        (
            "fn f() {\n if a { b }\n else if c { d }\n else { e }\n}",
            "fn f() {\n    if a { b } else if c { d } else { e }\n}\n",
        ),
        (
            "fn f() {\n let Some(a) = b\n otherwise { return }\n}",
            "fn f() {\n    let Some(a) = b otherwise { return }\n}\n",
        ),
        (
            "fn f() {\n if a {\n b }\n else { c }\n}",
            "fn f() {\n    if a {\n        b\n    } else {\n        c\n    }\n}\n",
        ),
    ]);
    // If all stayed on one line but do not fit together, none stays.
    let long = name(80);
    let wanted =
        format!("fn f() {{\n    if a {{\n        {long}\n    }} else {{\n        c\n    }}\n}}\n");
    gives(&[(&format!("fn f() {{ if a {{ {long} }} else {{ c }} }}"), &wanted)]);
}

#[test]
fn fields_cases_and_arms_on_one_line_or_one_each() {
    gives(&[
        ("enum A { X, Y(Int, b: Str,), }", "enum A { X, Y(Int, b: Str) }\n"),
        ("enum A { X, Y\n }", "enum A {\n    X\n    Y\n}\n"),
        ("struct A {\n x: Int, y: Int }", "struct A {\n    x: Int\n    y: Int\n}\n"),
        (
            "fn f() { match x { 1 => a, 2 => return, } }",
            "fn f() { match x { 1 => a, 2 => return } }\n",
        ),
    ]);
    let long = name(60);
    let wanted = format!("struct A {{\n    {long}: Int\n    {long}b: Int\n}}\n");
    gives(&[(&format!("struct A {{ {long}: Int, {long}b: Int }}"), &wanted)]);
}

#[test]
fn a_long_list_has_one_entry_on_each_line() {
    let (a, b) = (name(50), name(49));
    let entries = format!("    {a},\n    {b},\n");
    gives(&[
        // Calls, lists, tuples and indexes, with a comma after the last entry.
        (&format!("const C: T = g({a}, {b})"), &format!("const C: T = g(\n{entries})\n")),
        (&format!("const C: T = [{a}, {b}]"), &format!("const C: T = [\n{entries}]\n")),
        (&format!("const C: T = ({a}, {b})"), &format!("const C: T = (\n{entries})\n")),
        (&format!("const C: T = g[{a}, {b}]"), &format!("const C: T = g[\n{entries}]\n")),
        // Types, parameters and patterns.
        (&format!("type C = L[{a}, {b}]"), &format!("type C = L[\n{entries}]\n")),
        (&format!("type C = ({a}, {b})"), &format!("type C = (\n{entries})\n")),
    ]);
    gives(&[
        (
            &format!("fn f({a}: A, {b}: B) {{ }}"),
            &format!("fn f(\n    {a}: A,\n    {b}: B,\n) {{ }}\n"),
        ),
        // The grammar allows no comma after the last entry of these.
        (&format!("type C = fn({a}, {b})"), &format!("type C = fn(\n    {a},\n    {b}\n)\n")),
        (
            &format!("fn f() {{ let ({a}, {b}) = c }}"),
            &format!("fn f() {{\n    let (\n        {a},\n        {b}\n    ) = c\n}}\n"),
        ),
        // The braces of a `use`.
        (&format!("use s.{{{a}, {b}}}"), &format!("use s.{{\n    {b},\n    {a},\n}}\n")),
    ]);
}

#[test]
fn parentheses_around_one_expression_are_no_list() {
    let (a, b) = (name(50), name(49));
    gives(&[(&format!("const C: T = ({a} + {b})"), &format!("const C: T = ({a} +\n    {b})\n"))]);
}

#[test]
fn a_last_closure_or_list_stays_on_the_line_of_the_call() {
    let long = name(90);
    gives(&[
        (
            "fn f() { run(items, |x| {\n g(x) }) }",
            "fn f() {\n    run(items, |x| {\n        g(x)\n    })\n}\n",
        ),
        (
            &format!("const C: T = run(items, [{long}])"),
            &format!("const C: T = run(items, [\n    {long},\n])\n"),
        ),
        (
            &format!("const C: T = run(items, take |x| {{ {long} }})"),
            &format!("const C: T = run(items, take |x| {{\n    {long}\n}})\n"),
        ),
        // Not if what stands before it does not fit.
        (
            &format!("const C: T = run({long}, |x| {{ x }})"),
            &format!("const C: T = run(\n    {long},\n    |x| {{ x }},\n)\n"),
        ),
        // Line breaks in a closure do not break the list, also if it is not the last.
        ("const C: T = run(|x| {\n x }, items)", "const C: T = run(|x| {\n    x\n}, items)\n"),
    ]);
}

#[test]
fn a_long_line_is_broken_after_the_loosest_operators() {
    let (a, b, c) = (name(40), name(39), name(38));
    gives(&[
        (
            &format!("const C: T = {a} + {b} - {c}"),
            &format!("const C: T = {a} +\n    {b} -\n    {c}\n"),
        ),
        (&format!("const C: T = {a} * {b} + {c}"), &format!("const C: T = {a} * {b} +\n    {c}\n")),
        (
            &format!("const C: T = {a} and {b} or {c}"),
            &format!("const C: T = {a} and {b} or\n    {c}\n"),
        ),
        (&format!("const C: T = {a}{a}..{b}"), &format!("const C: T = {a}{a}..\n    {b}\n")),
        (
            &format!("fn f() {{ match x {{ {a} | {b} | {c} => 1 }} }}"),
            &format!(
                "fn f() {{\n    match x {{\n        {a} |\n            {b} |\n            {c} => 1\n    }}\n}}\n"
            ),
        ),
    ]);
}

#[test]
fn a_long_chain_is_broken_before_each_method() {
    let long = name(40);
    gives(&[
        (
            &format!("fn f() {{\n    v = value.{long}(1).and_then(|v| v).{long}(2)?\n}}"),
            &format!(
                "fn f() {{\n    v = value\n        .{long}(1)\n        .and_then(|v| v)\n        .{long}(2)?\n}}\n"
            ),
        ),
        // A field that is not called stays with what is before it.
        (
            &format!("const C: T = sys.out.{long}().to[{long}]().x"),
            &format!("const C: T = sys.out\n    .{long}()\n    .to[{long}]().x\n"),
        ),
        // One call is no chain.
        (
            &format!("const C: T = {long}.{long}({long})"),
            &format!("const C: T = {long}.{long}(\n    {long},\n)\n"),
        ),
    ]);
}

#[test]
fn no_line_break_before_the_arrow_or_the_bang() {
    let long = name(95);
    // The empty braces stay too, however long the head is.
    keeps(&[&format!("fn f() -> {long} ! {long} {{ }}\n")]);
}

#[test]
fn use_lines_without_an_empty_line_between_them_are_sorted() {
    gives(&[
        ("use b\nuse a.c\nuse a.B\nuse a\n", "use a\nuse a.B\nuse a.c\nuse b\n"),
        ("use b\n\nuse a\n", "use b\n\nuse a\n"),
        ("use a.{d, C, b}", "use a.{C, b, d}\n"),
        ("use b\npub use c\nuse a", "pub use c\nuse a\nuse b\n"),
        // An attribute does not decide the order, and moves with its line.
        ("@x\nuse b\nuse a", "use a\n@x\nuse b\n"),
        // Braces around one name are removed.
        ("use a.{b,}\nuse a.{\n c\n}", "use a.b\nuse a.c\n"),
    ]);
}

#[test]
fn comments_in_a_use_keep_their_place() {
    gives(&[
        ("use b  // b\nuse a  // a\n", "use a  // a\nuse b  // b\n"),
        ("use d\nuse c\n// x\nuse b\nuse a", "use c\nuse d\n// x\nuse a\nuse b\n"),
        (
            "use s.{d, // d\n c,\n // x\n b, a // a\n }",
            "use s.{\n    c,\n    d,  // d\n    // x\n    a,  // a\n    b,\n}\n",
        ),
        ("use s.{ // x\n a }", "use s.{  // x\n    a,\n}\n"),
    ]);
}

#[test]
fn attributes_and_literals() {
    gives(&[
        ("@b @a(1) pub fn f() {}", "@b\n@a(1)\npub fn f() { }\n"),
        ("@a;\nfn f() {}", "@a\nfn f() { }\n"),
        ("struct A { @x y: Int }", "struct A {\n    @x\n    y: Int\n}\n"),
    ]);
    keeps(&[
        "const A: T = (0xFF_ffu8, 1_000, 2.50e+1, \"a\\t${b}\\u{41}\", 'é', true)\n",
        "fn f() { match x { -1 => a } }\n",
    ]);
    gives(&[("fn f() { match x { - 1 => a } }", "fn f() { match x { -1 => a } }\n")]);
}

#[test]
fn comments_keep_their_place() {
    gives(&[
        (
            "// a\nfn f() { // b\n // c\n g() // d\n // e\n}\n// f\n",
            "// a\nfn f() {  // b\n    // c\n    g()  // d\n    // e\n}\n// f\n",
        ),
        ("fn a() {}\n// b\nfn b() {}", "fn a() { }\n\n// b\nfn b() { }\n"),
        ("fn a() {}\n// a\n\nfn b() {}", "fn a() { }\n// a\n\nfn b() { }\n"),
        ("fn a() {} // a\nfn b() {}", "fn a() { }  // a\n\nfn b() { }\n"),
        ("const A: T = x + // c\n y", "const A: T = x +  // c\n    y\n"),
        ("const A: T = // c\n x + y", "const A: T =  // c\n    x + y\n"),
        (
            "fn f() {\n if a { b } // c\n else { d }\n}",
            "fn f() {\n    if a { b }  // c\n    else { d }\n}\n",
        ),
        (
            "fn f() {\n let Some(a) = b // c\n otherwise { d }\n}",
            "fn f() {\n    let Some(a) = b  // c\n    otherwise { d }\n}\n",
        ),
    ]);
}

#[test]
fn a_comment_inside_a_list_breaks_it() {
    gives(&[
        ("const A: T = g(a, // c\n b)", "const A: T = g(\n    a,  // c\n    b,\n)\n"),
        ("const A: T = g(a, b // c\n )", "const A: T = g(\n    a,\n    b,  // c\n)\n"),
        ("const A: T = g(a\n // c\n )", "const A: T = g(\n    a,\n    // c\n)\n"),
        ("const A: T = g( // c\n )", "const A: T = g(  // c\n)\n"),
        ("const A: T = [\n // c\n a]", "const A: T = [\n    // c\n    a,\n]\n"),
        ("const A: T = g(a, |x| x // c\n )", "const A: T = g(\n    a,\n    |x| x,  // c\n)\n"),
    ]);
}

#[test]
fn a_comment_starts_with_one_space() {
    gives(&[
        ("//a\n//\n//  \n///b\n////\n//   c\n//\td", "// a\n//\n//\n///b\n////\n//   c\n//    d\n"),
        // Two comments cannot stand at the end of one line.
        (
            "const A: T = g(a // b\n, // c\n d)",
            "const A: T = g(\n    a,  // b\n    // c\n    d,\n)\n",
        ),
    ]);
}

#[test]
fn a_file_with_a_mistake_is_not_formatted() {
    let Err(Failure::Errors(errors)) = run("fn f() {") else { panic!("formatted") };
    assert_eq!(errors[0].code, Code::E0102);
}

#[test]
fn a_result_that_is_another_program_is_not_returned() {
    let mut files = FileTable::default();
    let file = files.add("a.icy", "// c\nfn f() { a }".into()).expect("a good file");
    let tree = ice_syntax::parse(&files, file, &mut ice_base::Sink::default());
    let verdict = |text: &str| check::same_program(&files, file, &tree, text);
    let bug = |what: &str| Err(Failure::Bug(format!("formatting `a.icy` would {what}")));
    assert_eq!(verdict("// d\nfn f() {\n    a\n}\n"), Ok(()));
    assert_eq!(verdict("// c\nfn f() {"), bug("make it wrong"));
    assert_eq!(verdict("// c\nfn f() { b }"), bug("change what it means"));
    assert_eq!(verdict("fn f() { a }"), bug("lose a comment"));
    let Err(Failure::Errors(errors)) = verdict(&" ".repeat(MAX_FILE_SIZE + 1)) else {
        panic!("a file over the limit")
    };
    assert_eq!(errors[0].code, Code::E0702);
    let message = "cannot write `a.icy`: the result would be larger than 16 MiB";
    assert_eq!(errors[0].message, message);
}

/// A program with every rule of the grammar.
const EVERYTHING: &str = include_str!("everything.icy");

/// Puts a comment before each token, and at the end, both on its own line and at the end of a line. Where the program
/// means the same with it, the comment must survive.
#[test]
fn every_comment_survives() {
    let mut files = FileTable::default();
    let file = files.add("a.icy", EVERYTHING.into()).expect("a good file");
    let lexed = ice_syntax::lex(&files, file, &mut ice_base::Sink::default());
    let meaning = |text: &str| {
        let mut files = FileTable::default();
        let file = files.add("a.icy", text.into()).expect("a good file");
        let mut sink = ice_base::Sink::default();
        let tree = ice_syntax::parse(&files, file, &mut sink);
        sink.finish().is_empty().then(|| ice_syntax::dump(&tree, &files))
    };
    let wanted = meaning(EVERYTHING).expect("the program is good");
    let places =
        lexed.iter().filter(|token| !token.kind.is_trivia() && token.span.start < token.span.end);
    let places: Vec<usize> =
        places.map(|token| token.span.start as usize).chain([EVERYTHING.len()]).collect();
    let mut tried = 0;
    for &at in &places {
        for comment in [" // here\n", "\n// here\n"] {
            let source = [&EVERYTHING[..at], comment, &EVERYTHING[at..]].concat();
            // A line break can end a statement. There, no comment is possible.
            if meaning(&source).as_ref() != Some(&wanted) {
                continue;
            }
            tried += 1;
            let text = formatted(&source);
            assert_eq!(text.matches("// here").count(), 1, "{source}\n{text}");
            assert_eq!(formatted(&text), text, "the second run:\n{source}");
        }
    }
    assert!(tried > places.len() * 3 / 2, "only {tried} of {} places", places.len() * 2);
}

#[test]
fn the_examples_keep_their_meaning_and_stay() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).expect("the examples exist") {
        let path = entry.expect("a readable folder").path();
        let source = std::fs::read_to_string(path).expect("an example is text");
        let text = formatted(&source);
        assert_eq!(formatted(&text), text);
        count += 1;
    }
    assert!(count > 3);
}

/// Runs on a stack of the size that `ice fmt` uses.
fn on_big_stack(work: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(work);
    thread.expect("a thread can start").join().expect("the work succeeds");
}

#[test]
fn the_deepest_programs_fit_on_the_stack() {
    on_big_stack(|| {
        let nested = |open: &str, close: &str| {
            let (open, close) = (open.repeat(250), close.repeat(250));
            format!("const C: T = {open}a{close}")
        };
        for (open, close) in
            [("g(", ")"), ("[", "]"), ("(", ")"), ("-", ""), ("|x| ", ""), ("loop { ", " }")]
        {
            let text = formatted(&nested(open, close));
            assert_eq!(formatted(&text), text);
        }
        for (step, count) in [(" + a", 250), (".b()", 120), ("?", 250)] {
            let text = formatted(&format!("const C: T = a{}", step.repeat(count)));
            assert_eq!(formatted(&text), text);
        }
        let otherwise = " else if a { b }".repeat(250);
        let text = formatted(&format!("fn f() {{ if a {{ b }}{otherwise} }}"));
        assert_eq!(formatted(&text), text);
    });
}

#[test]
fn long_files_are_quick() {
    let statements = "    a = b + g(c, d)  // e\n".repeat(20_000);
    let entries = "x, ".repeat(100_000);
    let source = format!("fn f() {{\n{statements}}}\n\nconst C: T = [{entries}]\n");
    let text = formatted(&source);
    assert_eq!(text.lines().count(), 20_000 + 2 + 1 + 100_000 + 2);
}

#[test]
fn empty_braces_are_always_the_same() {
    let long = name(100);
    gives(&[
        ("fn f() {\n\n}", "fn f() { }\n".to_string()),
        ("struct A {\n}", "struct A { }\n".to_string()),
        ("impl A {\n}\ntrait B {\n}", "impl A { }\n\ntrait B { }\n".to_string()),
        ("extern \"c\" {\n}", "extern \"c\" { }\n".to_string()),
        (
            "fn f() {\n    if a { b } else {\n    }\n}",
            "fn f() {\n    if a { b } else { }\n}\n".to_string(),
        ),
    ]);
    keeps(&[&format!("struct {long} {{ }}\n"), &format!("impl {long} {{ }}\n")]);
    // A comment is something inside.
    gives(&[("struct A { // c\n}", "struct A {  // c\n}\n")]);
}

#[test]
fn trait_impl_and_extern_have_one_entry_on_each_line() {
    gives(&[
        ("trait A { fn a() }", "trait A {\n    fn a()\n}\n"),
        ("impl A { fn a() {} }", "impl A {\n    fn a() { }\n}\n"),
        ("extern \"c\" { fn a(); fn b() }", "extern \"c\" {\n    fn a()\n    fn b()\n}\n"),
    ]);
}

#[test]
fn operators_break_before_the_lists_inside() {
    let (a, b) = (name(50), name(44));
    gives(&[
        (
            &format!("const C: T = {a} + g({b}) + c"),
            &format!("const C: T = {a} +\n    g({b}) +\n    c\n"),
        ),
        // Lists inside are broken only if that is not enough.
        (
            &format!("const C: T = a + g({a}, {b})"),
            &format!("const C: T = a +\n    g(\n        {a},\n        {b},\n    )\n"),
        ),
    ]);
}

#[test]
fn a_longer_closure_alone_breaks_nothing_before_it() {
    let long = name(90);
    let (head, tail) = ("fn f() {\n    ", "\n}\n");
    let block = |start: &str, end: &str| format!("{head}{start}\n        {long}\n    {end}{tail}");
    // Written on one line or on several, the result is the same.
    for (source, wanted) in [
        ("a == f(|x| {", "})"),
        ("items.iter().visit(|x| {", "})"),
        ("a + b.c().d(1, |x| {", "})?"),
        ("not g(h(|x| {", "}))"),
        ("0..n.map().visit(|x| {", "})"),
        ("a == (f(|x| {", "}))"),
    ] {
        let wanted = block(source, wanted);
        let one_line = wanted
            .replace("\n        ", " ")
            .replace(&format!("{long}\n    "), &format!("{long} "));
        gives(&[(&wanted, &wanted), (&one_line, &wanted)]);
    }
    // What stands before the content must fit.
    let (a, b) = (name(50), name(40));
    gives(&[(
        &format!("const C: T = {a} == {b}(|x| {{ y }})"),
        &format!("const C: T = {a} ==\n    {b}(|x| {{ y }})\n"),
    )]);
    // Neither do the line breaks of a closure that is not at the end.
    gives(&[(
        "const C: T = items.map(|x| {\n x }).count()",
        "const C: T = items.map(|x| {\n    x\n}).count()\n",
    )]);
    gives(&[("const C: T = f(|x| {\n x }) == a", "const C: T = f(|x| {\n    x\n}) == a\n")]);
}

#[test]
fn a_line_is_broken_after_the_assignment_only_if_nothing_else_helps() {
    let (a, long) = (name(60), name(90));
    gives(&[
        (&format!("const {a}: T = {a}"), &format!("const {a}: T =\n    {a}\n")),
        (&format!("type {a} = {a}"), &format!("type {a} =\n    {a}\n")),
        (
            &format!("fn f() {{\n    let {a} = {a}\n}}"),
            &format!("fn f() {{\n    let {a} =\n        {a}\n}}\n"),
        ),
        (
            &format!("fn f() {{\n    var {a} = {a}\n}}"),
            &format!("fn f() {{\n    var {a} =\n        {a}\n}}\n"),
        ),
        (
            &format!("fn f() {{\n    {a} += {a}\n}}"),
            &format!("fn f() {{\n    {a} +=\n        {a}\n}}\n"),
        ),
        (
            &format!("fn f() {{\n    let {a} = view {a}\n}}"),
            &format!("fn f() {{\n    let {a} =\n        view {a}\n}}\n"),
        ),
        (
            &format!("fn f() {{\n    if let {a} = {a} {{ b }}\n}}"),
            &format!("fn f() {{\n    if let {a} =\n        {a} {{ b }}\n}}\n"),
        ),
        (
            &format!("fn f(\n    {a}: T = {a},\n) {{ }}"),
            &format!("fn f(\n    {a}: T =\n        {a},\n) {{ }}\n"),
        ),
    ]);
    // The value is broken only as far as it must be on its own line.
    let (b, short) = (name(70), name(30));
    gives(&[(
        &format!("const {a}: T = {short} + {b}"),
        &format!("const {a}: T =\n    {short} +\n        {b}\n"),
    )]);
    keeps(&[
        // A list, an operator or a chain helps.
        &format!("const C: T = g(\n    {long},\n)\n"),
        &format!("const C: T = {a} +\n    {a}\n"),
        // The next line would not start further left.
        &format!("fn f() {{\n    a = {long}aaaaaaaa\n}}\n"),
    ]);
}

#[test]
fn a_comment_at_the_end_of_a_line_does_not_count() {
    let (a, long) = (name(80), name(120));
    keeps(&[&format!("const C: T = g({a})  // {long}\n")]);
    keeps(&[&format!("const C: T = {a}  // {long}\n")]);
}

#[test]
fn only_the_name_lines_of_a_broken_chain_get_the_extra_level() {
    keeps(&[
        "fn f() {\n    spawn(|| {\n        work()\n    }).join()\n}\n",
        "fn f() {\n    spawn(|| {\n        work()\n    }) and other\n}\n",
    ]);
    let (a, b) = (name(50), name(40));
    gives(&[(
        &format!("fn f() {{\n    let r = make({a}, {b}).build()\n}}"),
        &format!(
            "fn f() {{\n    let r = make(\n        {a},\n        {b},\n    )\n        .build()\n}}\n"
        ),
    )]);
    let long = name(95);
    gives(&[(
        &format!("fn f() {{\n    spawn(|| {{\n        work()\n    }}).{long}()\n}}"),
        &format!("fn f() {{\n    spawn(|| {{\n        work()\n    }})\n        .{long}()\n}}\n"),
    )]);
}

#[test]
fn line_breaks_in_a_block_or_closure_break_nothing_around_it() {
    keeps(&[
        "fn f() {\n    items.iter().map(|x| {\n        x\n    }).count()\n}\n",
        "fn f() {\n    run(|x| {\n        x\n    }, items)\n}\n",
        "fn f() {\n    spawn(|| {\n        // c\n        work()\n    }).join()\n}\n",
        "fn f() {\n    total = base + match x {\n        A => 1\n    } + rest\n}\n",
        "fn f() {\n    xs.map(|x| match x {\n        A => 1\n    })\n}\n",
        "fn f() {\n    if xs.any(|x| {\n        x\n    }) { a } else { b }\n}\n",
    ]);
    // A block that has to be broken for its width gives the same text, however it was written.
    let long = name(90);
    let wanted = format!("fn f() {{\n    a.b(|x| {{\n        {long}\n    }}).c()\n}}\n");
    gives(&[(format!("fn f() {{ a.b(|x| {{ {long} }}).c() }}"), wanted)]);
}

#[test]
fn a_closure_without_braces_stays_on_the_call_only_if_all_of_it_fits() {
    let (a, b, c) = (name(50), name(35), name(30));
    gives(&[
        (
            &format!("const C: T = run(items, |x| {a} + {b})"),
            &format!("const C: T = run(\n    items,\n    |x| {a} + {b},\n)\n"),
        ),
        (
            &format!("const C: T = run(items, |x| g(x, {a}, {c}))"),
            &format!("const C: T = run(\n    items,\n    |x| g(x, {a}, {c}),\n)\n"),
        ),
    ]);
}

#[test]
fn the_blocks_of_an_if_with_else_are_broken_together() {
    gives(&[
        (
            "fn f() {\n    if a {\n        b\n    } else { c }\n}",
            "fn f() {\n    if a {\n        b\n    } else {\n        c\n    }\n}\n",
        ),
        (
            "fn f() {\n    if a { b } else if c { d; e } else { }\n}",
            "fn f() {\n    if a {\n        b\n    } else if c {\n        d\n        e\n    } else { }\n}\n",
        ),
        (
            "fn f() {\n    if a { b }  // c\n    else {\n        d\n    }\n}",
            "fn f() {\n    if a {\n        b\n    }  // c\n    else {\n        d\n    }\n}\n",
        ),
    ]);
    let long = name(90);
    gives(&[(
        format!("fn f() {{\n    if a {{ b }}  // c\n    else {{ {long} }}\n}}"),
        format!(
            "fn f() {{\n    if a {{\n        b\n    }}  // c\n    else {{\n        {long}\n    }}\n}}\n"
        ),
    )]);
}

#[test]
fn a_line_is_broken_after_the_arrow_of_an_arm_as_the_last_resort() {
    let (a, long) = (name(60), name(90));
    gives(&[
        (
            &format!("fn f() {{\n    match x {{\n        {a} => {a}\n    }}\n}}"),
            &format!("fn f() {{\n    match x {{\n        {a} =>\n            {a}\n    }}\n}}\n"),
        ),
        (
            &format!("fn f() {{\n    match x {{\n        A => \"{long}\"\n    }}\n}}"),
            &format!(
                "fn f() {{\n    match x {{\n        A =>\n            \"{long}\"\n    }}\n}}\n"
            ),
        ),
        (
            &format!("fn f() {{\n    match x {{\n        A => g({long})\n    }}\n}}"),
            &format!(
                "fn f() {{\n    match x {{\n        A => g(\n            {long},\n        )\n    }}\n}}\n"
            ),
        ),
    ]);
}

#[test]
fn empty_lines_between_entries_of_a_broken_list_stay() {
    let (a, b, c) = (name(50), name(49), name(48));
    gives(&[(
        format!("const C: T = [\n\n    {a},\n\n\n\n    {b},\n    {c},\n\n]"),
        format!("const C: T = [\n    {a},\n\n    {b},\n    {c},\n]\n"),
    )]);
    keeps(&["const C: T = [\n    a,\n\n    // x\n\n    b,  // y\n\n    c,\n]\n"]);
    gives(&[("const C: T = [a,\n\n b]", "const C: T = [a, b]\n")]);
}

#[test]
fn empty_lines_between_type_lines_and_functions_without_a_body_stay() {
    keeps(&[
        "trait T {\n    type A\n    type B\n\n    type C\n    fn f()\n\n    fn g()\n    type D\n}\n",
        "impl T for S {\n    type A = Int\n    type B = Int\n\n    type C = Int\n}\n",
    ]);
    gives(&[(
        "impl T for S {\n type A = Int\n fn f() {}\n}",
        "impl T for S {\n    type A = Int\n\n    fn f() { }\n}\n",
    )]);
    gives(&[("type A = Int\ntype B = Int", "type A = Int\n\ntype B = Int\n")]);
}

#[test]
fn no_empty_line_before_else_or_after_an_attribute() {
    gives(&[
        (
            "fn f() {\n    if a {\n        b\n    }\n\n    // c\n\n    else {\n        d\n    }\n}",
            "fn f() {\n    if a {\n        b\n    }\n    // c\n    else {\n        d\n    }\n}\n",
        ),
        ("@a\n\n// c\n\nfn f() {}", "@a\n// c\nfn f() { }\n"),
        ("struct S {\n @a\n\n // c\n\n x: Int\n}", "struct S {\n    @a\n    // c\n    x: Int\n}\n"),
    ]);
}

#[test]
fn the_rest_of_a_statement_that_a_comment_breaks_is_indented() {
    keeps(&[
        "fn f() {\n    let n = user\n        // c\n        .name()\n}\n",
        "fn f() {\n    let n = user  // c\n        .name()\n}\n",
        "fn f() {\n    let n =  // c\n        user.name()\n}\n",
        "fn f() {\n    let n =\n        // c\n        user.name()\n}\n",
        "fn f() {\n    let n = user  // c\n        .map(|x| {\n            x\n        })\n    n\n}\n",
        "fn f() {\n    let n = (a  // c\n    )\n}\n",
        "type A = [T  // c\n]\n",
        "fn f() {\n    let n = user  // c\n        // d\n        .name()\n}\n",
    ]);
    let (a, b) = (name(50), name(49));
    gives(&[(
        format!("const C: T =  // c\n    {a} + {b}"),
        format!("const C: T =  // c\n    {a} +\n        {b}\n"),
    )]);
}

#[test]
fn the_brace_of_a_long_head_stands_under_its_first_line() {
    let (a, b, c) = (name(50), name(49), name(48));
    let head = |start: &str| format!("    {start}{a} and\n        {b} {{\n        x\n    }}");
    let joined = |start: &str| format!("    {start}{a} and {b} {{\n        x\n    }}");
    for start in ["if ", "while ", "for x in ", "match "] {
        let body = |head: String| match start {
            "match " => {
                format!("fn f() {{\n{}\n}}\n", head.replace("        x\n", "        _ => x\n"))
            }
            _ => format!("fn f() {{\n{head}\n}}\n"),
        };
        gives(&[(body(joined(start)), body(head(start)))]);
    }
    keeps(&[
        // Both blocks, and an `else if` with a long condition.
        &format!(
            "fn f() {{\n    if {a} and\n        {b} and\n        {c} {{\n        go()\n    }} else {{\n        stop()\n    }}\n}}\n"
        ),
        &format!(
            "fn f() {{\n    if a {{\n        x\n    }} else if {a} and\n        {b} {{\n        y\n    }} else {{\n        z\n    }}\n}}\n"
        ),
        // A long value.
        &format!("fn f() {{\n    if let {a} =\n        {b}{c} {{\n        x\n    }}\n}}\n"),
        &format!("fn f() {{\n    match {a} +\n        {b} {{\n        _ => x\n    }}\n}}\n"),
        // A comment or a broken chain.
        "fn f() {\n    while a and  // c\n        b {\n        x\n    }\n}\n",
        &format!(
            "fn f() {{\n    for x in items\n        .{a}()\n        .{b}() {{\n        x\n    }}\n}}\n"
        ),
        // Brackets that are opened in the head have the indentation of their line.
        "fn f() {\n    if a and  // c\n        b.any(|y| {\n            y\n        }) {\n        x\n    }\n}\n",
    ]);
}

#[test]
fn a_closure_whose_body_has_a_block_follows_the_rule_for_braces() {
    let long = name(80);
    let call = |closure: &str, body: &str, end: &str| {
        format!("fn f() {{\n    run(items, {closure}\n        {body}\n    {end})\n}}\n")
    };
    for (closure, body, end) in [
        ("|x| loop {", long.as_str(), "}"),
        ("|x| do {", &long, "}"),
        ("|x| unsafe {", &long, "}"),
        ("|x| |y| {", &long, "}"),
        ("|x| |y| loop {", &long, "}"),
        ("|x| if x {", &long, "}"),
        ("|x| match x {", &format!("A => {long}"), "}"),
        ("|x| |y| match y {", &format!("A => {long}"), "}"),
    ] {
        let wanted = call(closure, body, end);
        let one_line = format!("fn f() {{ run(items, {closure} {body} {end}) }}");
        gives(&[(&one_line, &wanted), (&wanted, &wanted)]);
    }
    // What stands before the content must fit.
    let (a, b) = (name(50), name(40));
    gives(&[(
        format!("const C: T = run(items, |y| if {a} and {b} {{ c }} else {{ d }})"),
        format!(
            "const C: T = run(\n    items,\n    |y| if {a} and\n        {b} {{\n        c\n    }} else {{\n        d\n    }},\n)\n"
        ),
    )]);
}

#[test]
fn no_empty_lines_between_names_in_braces() {
    let (a, b, c) = (name(50), name(49), name(48));
    gives(&[(
        format!("use s.{{\n    {a},\n\n    {b},\n    {c},\n}}"),
        format!("use s.{{\n    {c},\n    {b},\n    {a},\n}}\n"),
    )]);
    gives(&[
        ("use s.{b,\n\n a}", "use s.{a, b}\n"),
        ("use s.{\n b,\n\n // x\n\n a,\n}", "use s.{\n    b,\n    // x\n    a,\n}\n"),
    ]);
}

#[test]
fn a_layout_that_never_stays_is_reported() {
    let grows = |text: &str| Some(format!("{text}a"));
    let bug = Failure::Bug("formatting `a.icy` would never end".into());
    assert_eq!(crate::settle("a.icy", "a".into(), &grows), Err(bug));
    // A text that cannot be read again is left to the check of the result.
    for text in [String::from("fn f() {"), " ".repeat(MAX_FILE_SIZE + 1)] {
        assert_eq!(crate::again("a.icy", &text), None);
    }
}

/// The programs of the examples and of the code blocks in the documents, and one with every rule of the grammar.
fn samples() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = vec![("everything.icy".to_string(), EVERYTHING.to_string())];
    let mut paths = vec![root.join("README.md"), root.join("docs"), root.join("examples")];
    while let Some(path) = paths.pop() {
        let name = path.display().to_string();
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).expect("a readable folder");
            paths.extend(entries.map(|entry| entry.expect("a readable entry").path()));
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a sample is text").replace('\r', "");
        if name.ends_with(".icy") {
            found.push((name, text));
            continue;
        }
        for block in text.split("\n```ice").skip(1) {
            let (kind, rest) = block.split_once('\n').expect("a block has lines");
            let (source, _) = rest.split_once("\n```").expect("a block is closed");
            match kind {
                "" => found.push((name.clone(), format!("{source}\n"))),
                // Statements shown without their function.
                "-part" => found.push((name.clone(), format!("fn sample() {{\n{source}\n}}\n"))),
                _ => {}
            }
        }
    }
    found
}

/// The repetition of the layout is only a safety net.
#[test]
fn the_first_layout_of_every_sample_is_final() {
    let samples = samples();
    assert!(samples.len() > 20, "only {} samples", samples.len());
    for (name, source) in samples {
        let first = crate::again("a.icy", &source).expect("a sample has no mistake");
        assert_eq!(crate::again("a.icy", &first), Some(first), "{name}");
    }
}
