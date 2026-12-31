use super::*;

/// Lexes a text. Returns the tokens with their text, and the errors as `CODE@start..end`.
fn run(text: &str) -> (Vec<(TokenKind, String)>, Vec<String>) {
    let mut files = FileTable::default();
    let file = files.add("a.icy", text.as_bytes().to_vec()).expect("a good file");
    let mut sink = Sink::default();
    let tokens = lex(&files, file, &mut sink);
    let mut end = 0;
    for token in &tokens {
        assert_eq!(token.span.start, end, "tokens cover the text without gaps: {text:?}");
        let inserted = token.kind == TokenKind::Semicolon && token.span.end == end;
        assert!(token.span.end > end || inserted, "only an inserted `;` is empty: {text:?}");
        end = token.span.end;
    }
    assert_eq!(end as usize, text.len());
    let part = |span: Span| text[span.start as usize..span.end as usize].to_string();
    let tokens = tokens.into_iter().map(|token| (token.kind, part(token.span))).collect();
    let error = |diagnostic: Diagnostic| {
        let span = diagnostic.place.expect("every error has a place").span;
        format!("{}@{}..{} {}", diagnostic.code.number(), span.start, span.end, diagnostic.message)
    };
    (tokens, sink.finish().into_iter().map(error).collect())
}

/// The kinds of all tokens that are not skipped, for a text without errors.
fn kinds(text: &str) -> Vec<TokenKind> {
    let (tokens, errors) = run(text);
    assert_eq!(errors, Vec::<String>::new(), "{text:?}");
    tokens.into_iter().map(|(kind, _)| kind).filter(|kind| !kind.is_trivia()).collect()
}

fn errors(text: &str) -> Vec<String> {
    run(text).1
}

/// The text with a `;` where the newline rule adds one.
fn separated(text: &str) -> String {
    let show = |(kind, text): (TokenKind, String)| {
        if kind == TokenKind::Semicolon && text.is_empty() { ";".to_string() } else { text }
    };
    run(text).0.into_iter().map(show).collect()
}

#[test]
fn every_word_and_symbol_is_one_token() {
    for &(kind, text) in TokenKind::WORDS.iter().chain(TokenKind::SYMBOLS) {
        assert_eq!(kinds(text), [kind], "{text}");
    }
}

#[test]
fn the_words_and_symbols_are_those_of_the_grammar() {
    let path = format!("{}/../../docs/spec/grammar.lark", env!("CARGO_MANIFEST_DIR"));
    let grammar = std::fs::read_to_string(path).expect("the grammar exists");
    let mut wanted: Vec<&str> = grammar
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(rule, _)| rule))
        .filter(|line| !line.contains(": /"))
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .filter(|text| *text != "_")
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    let known = TokenKind::WORDS.iter().chain(TokenKind::SYMBOLS);
    let mut actual: Vec<&str> = known.map(|&(_, text)| text).collect();
    actual.sort_unstable();
    assert_eq!(actual, wanted);
}

#[test]
fn the_longest_symbol_wins() {
    let symbols = TokenKind::SYMBOLS;
    for &(first, first_text) in symbols {
        for &(second, second_text) in symbols {
            let both = format!("{first_text}{second_text}");
            // Some other symbol starts with the first and goes on with the start of the second.
            let longer = |&&(_, text): &&(TokenKind, &str)| {
                text.len() > first_text.len() && both.starts_with(text)
            };
            if both.contains("//") || symbols.iter().any(|symbol| longer(&symbol)) {
                continue;
            }
            assert_eq!(kinds(&both), [first, second], "{both}");
        }
    }
    use TokenKind::{DotDotEqual, Int, Name, PlusPercent};
    assert_eq!(kinds("a..=b+%1"), [Name, DotDotEqual, Name, PlusPercent, Int]);
}

#[test]
fn names_are_not_words() {
    use TokenKind::{Fn, Name, Underscore};
    assert_eq!(kinds("fn fnord _ __ _a a1 Fn"), [Fn, Name, Underscore, Name, Name, Name, Name]);
}

#[test]
fn numbers_end_where_they_should() {
    use TokenKind::{Dot, DotDot, Float, Int, Minus, Name};
    for text in [
        "0", "007", "1_000", "1_", "1__0", "7u8", "7i64", "0xFF", "0x_f", "0b1010", "0xFFu8",
        "0b1i16",
    ] {
        assert_eq!(kinds(text), [Int], "{text}");
    }
    for text in ["1.5", "1_0.0_1", "2.0e3", "2.0E-3", "2.0e+3", "1.5f32", "1.5e3f64"] {
        assert_eq!(kinds(text), [Float], "{text}");
    }
    assert_eq!(kinds("1..2"), [Int, DotDot, Int]);
    assert_eq!(kinds("1.max"), [Int, Dot, Name]);
    assert_eq!(kinds("1.5.2"), [Float, Dot, Int]);
    assert_eq!(kinds("t.0.1"), [Name, Dot, Float]);
    assert_eq!(kinds("1-2"), [Int, Minus, Int]);
}

#[test]
fn bad_numbers_are_one_error() {
    let no_digits = "number has no digits after its prefix";
    for text in ["0x", "0b", "0x_", "0xG", "0b2", "0xu8"] {
        assert_eq!(errors(text), [format!("E0005@0..{} {no_digits}", text.len())]);
    }
    for (text, start, ending) in [
        ("12abc", 2, "abc"),
        ("0b12", 3, "2"),
        ("1e5", 1, "e5"),
        ("1f32", 1, "f32"),
        ("1.5x", 3, "x"),
        ("1.5u8", 3, "u8"),
        ("1.5e", 3, "e"),
        ("1.5e1_0", 5, "_0"),
        ("7u9", 1, "u9"),
        ("0xFFg", 4, "g"),
    ] {
        let wanted = format!("E0006@{start}..{} unknown number ending `{ending}`", text.len());
        assert_eq!(errors(text), [wanted], "{text}");
        assert_eq!(run(text).0.len(), 1, "{text}");
    }
    assert_eq!(errors("1.5e+"), ["E0006@3..4 unknown number ending `e`"]);
}

#[test]
fn escapes_have_values() {
    let text = r#""a\n\r\t\0\\\"\'\$\x7F\x00\u{2744}\u{10FFFF}é$""#;
    assert_eq!(kinds(text), [TokenKind::Text]);
    assert_eq!(text_value(text), "a\n\r\t\0\\\"'$\u{7F}\0\u{2744}\u{10FFFF}é$");
    for (text, value) in
        [(r"'\''", "'"), ("'\"'", "\""), ("'❄'", "❄"), (r"'\u{e9}'", "é"), (r"'\\'", "\\")]
    {
        assert_eq!(kinds(text), [TokenKind::Char], "{text}");
        assert_eq!(text_value(text), value);
    }
    assert_eq!(text_value("\"\""), "");
    // The function is only for good tokens, but it must not fail on others.
    assert_eq!(text_value(r#""\q""#), "\\q");
}

#[test]
fn bad_escapes_are_shown() {
    for bad in [
        r"\q",
        r"\é",
        r"\x8",
        r"\x80",
        r"\x",
        r"\u",
        r"\u{}",
        r"\u{110000}",
        r"\u{D800}",
        r"\u{0000041}",
    ] {
        let text = format!("\"{bad} b\"");
        let wanted = format!("E0003@1..{} unknown escape `{bad}`", 1 + bad.len());
        assert_eq!(errors(&text), [wanted], "{text}");
        assert_eq!(run(&text).0.len(), 1);
    }
    assert_eq!(errors(r#""\u{12 b""#), [r"E0003@1..6 unknown escape `\u{12`"]);
    assert_eq!(errors(r#""\xG""#), [r"E0003@1..3 unknown escape `\x`"]);
    assert_eq!(errors(r#""\q\z""#).len(), 2);
    assert_eq!(errors(r"'\q'"), [r"E0003@1..3 unknown escape `\q`"]);
}

#[test]
fn quotes_need_a_partner_on_their_line() {
    let message = "text is not closed";
    assert_eq!(errors("\"ab"), [format!("E0002@0..3 {message}")]);
    assert_eq!(
        errors("\"ab\r\nc\""),
        [format!("E0002@0..3 {message}"), format!("E0002@6..7 {message}")]
    );
    assert_eq!(errors("'a\n"), [format!("E0002@0..2 {message}")]);
    assert_eq!(errors("\"a\\"), [format!("E0002@0..3 {message}")]);
    assert_eq!(
        errors("\"a\\\n\""),
        [format!("E0002@0..3 {message}"), format!("E0002@4..5 {message}")]
    );
    assert_eq!(errors("\"").len(), 1);
}

#[test]
fn a_character_is_exactly_one() {
    let message = "character literal must hold exactly one character";
    assert_eq!(errors("''"), [format!("E0004@0..2 {message}")]);
    assert_eq!(errors("'ab'"), [format!("E0004@0..4 {message}")]);
    assert_eq!(errors(r"'\n\n'"), [format!("E0004@0..6 {message}")]);
}

#[test]
fn unknown_characters_are_reported_one_by_one() {
    assert_eq!(
        errors("#é"),
        ["E0001@0..1 unexpected character `#`", "E0001@1..3 unexpected character `é`"]
    );
    assert_eq!(errors("a\0"), ["E0001@1..2 unexpected character `\0`"]);
    assert_eq!(errors("a\u{FEFF}").len(), 1);
}

#[test]
fn hidden_characters_are_refused_everywhere() {
    for hidden in ['\u{202A}', '\u{202E}', '\u{2066}', '\u{2069}'] {
        for text in [
            format!("{hidden}"),
            format!("// a{hidden}"),
            format!("\"{hidden}\""),
            format!("\"\\{hidden}\""),
        ] {
            let found = errors(&text);
            assert_eq!(found.len(), 1, "{text:?}");
            assert!(found[0].starts_with("E0008") && found[0].ends_with("is not allowed"));
        }
    }
    assert_eq!(errors("\"\u{2029}\u{202F}\u{2065}\u{206A}\""), Vec::<String>::new());
}

#[test]
fn comments_and_spaces_are_kept() {
    use TokenKind::{Comment, DocComment, Name, Newline, Slash, Space};
    let all = |text| run(text).0.into_iter().map(|(kind, _)| kind).collect::<Vec<_>>();
    assert_eq!(all("a // b\r\n/// c"), [Name, Space, Comment, Newline, DocComment]);
    assert_eq!(all(" \t\r a"), [Space, Name]);
    assert_eq!(all(" \r\n\n"), [Space, Newline, Newline]);
    assert_eq!(all("a/ b"), [Name, Slash, Space, Name]);
    assert_eq!(all(""), []);
}

#[test]
fn a_line_break_ends_a_statement() {
    for word in [
        "a", "_", "1", "1.5", "\"t\"", "'c'", "true", "false", "self", "return", "break",
        "continue", "f()", "a[1]", "{}", "a?",
    ] {
        assert_eq!(separated(&format!("{word}\nb")), format!("{word};\nb"), "{word}");
    }
    for word in ["a +", "a,", "let", "loop", "take", "{", "a:", "->", "=", "a and"] {
        assert_eq!(separated(&format!("{word}\nb")), format!("{word}\nb"), "{word}");
    }
}

#[test]
fn some_lines_continue_the_last_one() {
    for text in
        ["a\n.b", "a\n..b", "a\n  // c\n\n  .b", "{}\nelse", "a\notherwise", "a\n", "a\n\n// end"]
    {
        assert_eq!(separated(text), text);
    }
    assert_eq!(separated("a\nelse_b"), "a;\nelse_b");
}

#[test]
fn one_semicolon_stands_at_the_first_line_break() {
    assert_eq!(separated("a // c\r\n\n// d\nb"), "a // c;\r\n\n// d\nb");
    assert_eq!(separated("a;\nb"), "a;\nb");
}

#[test]
fn brackets_decide_whether_line_breaks_count() {
    assert_eq!(separated("f(a\nb)"), "f(a\nb)");
    assert_eq!(separated("x[a\nb]"), "x[a\nb]");
    assert_eq!(separated("{a\nb}"), "{a;\nb}");
    assert_eq!(separated("f(|| {a\nb\n}\n)\nc"), "f(|| {a;\nb;\n}\n);\nc");
    assert_eq!(separated("(a)\n)\nb"), "(a);\n);\nb");
}

#[test]
fn every_token_can_stand_beside_every_symbol() {
    let words = TokenKind::WORDS.iter().map(|&(kind, text)| (kind, text));
    let others = [
        (TokenKind::Name, "a1"),
        (TokenKind::Underscore, "_"),
        (TokenKind::Int, "7u8"),
        (TokenKind::Int, "0xF"),
        (TokenKind::Float, "1.5"),
        (TokenKind::Text, "\"t\""),
        (TokenKind::Char, "'c'"),
    ];
    for (kind, text) in words.chain(others) {
        for &(symbol, symbol_text) in TokenKind::SYMBOLS {
            assert_eq!(
                kinds(&format!("{text}{symbol_text}")),
                [kind, symbol],
                "{text}{symbol_text}"
            );
            assert_eq!(
                kinds(&format!("{symbol_text}{text}")),
                [symbol, kind],
                "{symbol_text}{text}"
            );
        }
    }
}

/// Each line is searched for its end only once. That takes well under a second, and otherwise about 17.
#[test]
fn many_texts_on_one_line_are_fast() {
    let text = "\"a\",".repeat(400_000);
    let start = std::time::Instant::now();
    assert_eq!(kinds(&text).len(), 800_000);
    assert!(start.elapsed().as_secs() < 8, "{:?}", start.elapsed());
}
