use super::*;
use crate::{Code, FileId};

/// Files, and a function to make places in them.
struct Example {
    files: FileTable,
    ids: Vec<FileId>,
}

impl Example {
    fn new(texts: &[&str]) -> Self {
        let mut files = FileTable::default();
        let add = |(number, text): (usize, &&str)| {
            let path = format!("src/{}.icy", ["main", "b", "c"][number]);
            files.add(&path, text.as_bytes().to_vec()).expect("a good file")
        };
        let ids = texts.iter().enumerate().map(add).collect();
        Self { files, ids }
    }

    /// The first place where `text` stands after `from` bytes in a file.
    fn label(&self, file: usize, from: usize, text: &str, message: &str) -> Label {
        let whole = self.files.get(self.ids[file]).text();
        let start = from + whole[from..].find(text).expect("the text is there");
        let place = |byte: usize| u32::try_from(byte).expect("a small file");
        let span =
            Span { file: self.ids[file], start: place(start), end: place(start + text.len()) };
        Label { span, message: message.to_string() }
    }

    fn show(&self, diagnostics: &[Diagnostic], format: Format) -> String {
        let mut out = Vec::new();
        render(diagnostics, &self.files, format, &mut out).expect("memory can be written");
        String::from_utf8(out).expect("messages are UTF-8")
    }
}

fn error(place: Option<Label>) -> Diagnostic {
    Diagnostic { place, code: Code::E0301, message: "wrong".into(), labels: vec![], help: None }
}

fn moved(example: &Example) -> Diagnostic {
    Diagnostic {
        place: Some(example.label(0, 30, "name", "used here")),
        code: Code::E0301,
        message: "`name` was already moved".into(),
        labels: vec![example.label(0, 0, "name", "moved here")],
        help: Some("copy it first: `use_it_up(take name.clone())`".into()),
    }
}

const MOVED: &str = "\n\n\n\n\n    use_it_up(take name)\n    show(name)\n";

#[test]
fn the_example_in_the_reference_is_exact() {
    let path = format!("{}/../../docs/implementation/reference.md", env!("CARGO_MANIFEST_DIR"));
    let reference =
        std::fs::read_to_string(path).expect("the document exists").replace("\r\n", "\n");
    let after = reference.split_once("```text\nerror[E0301]").expect("the example is there").1;
    let wanted = format!("error[E0301]{}", after.split_once("```").expect("the example ends").0);

    let example = Example::new(&[MOVED]);
    assert_eq!(example.show(&[moved(&example)], Format::Plain), wanted);
}

#[test]
fn colours_are_where_the_reference_says() {
    let example = Example::new(&["ab\n"]);
    let mut diagnostic = error(Some(example.label(0, 0, "a", "here")));
    diagnostic.labels.push(example.label(0, 0, "b", ""));
    diagnostic.help = Some("do".into());
    let (red, yellow, cyan) = ("\x1b[1;31m", "\x1b[1;33m", "\x1b[1;36m");
    let blue = |text: &str| format!("\x1b[34m{text}\x1b[0m");
    let bar = blue("|");
    let wanted = format!(
        "{red}error\x1b[0m[E0301]: wrong\n  {} src/main.icy:1:1\n   {bar}\n {} {bar} ab\n\
         \x20  {bar} {red}^\x1b[0m here\n   {bar}  {}\n   {bar}\n{cyan}help\x1b[0m: do\n",
        blue("-->"),
        blue("1"),
        blue("-"),
    );
    assert_eq!(example.show(&[diagnostic.clone()], Format::Coloured), wanted);

    diagnostic.code = Code::W0001;
    let wanted = wanted.replace("error", "warning").replace(red, yellow).replace("E0301", "W0001");
    assert_eq!(example.show(&[diagnostic], Format::Coloured), wanted);
}

/// Shows one message and returns the lines after the `-->` line.
fn block(
    texts: &[&str],
    place: (usize, usize, &str),
    labels: &[(usize, usize, &str)],
) -> Vec<String> {
    let example = Example::new(texts);
    let label = |&(file, from, text): &(usize, usize, &str), message| {
        example.label(file, from, text, message)
    };
    let mut diagnostic = error(Some(label(&place, "main")));
    diagnostic.labels = labels.iter().map(|place| label(place, "other")).collect();
    let shown = example.show(&[diagnostic], Format::Plain);
    shown.lines().skip(2).map(str::to_string).collect()
}

#[test]
fn several_labels_on_one_line_go_from_left_to_right() {
    assert_eq!(
        block(&["f(a, b, c)"], (0, 0, "b"), &[(0, 0, "c"), (0, 0, "a")]),
        [
            "   |",
            " 1 | f(a, b, c)",
            "   |   - other",
            "   |      ^ main",
            "   |         - other",
            "   |"
        ]
    );
}

#[test]
fn lines_that_are_not_shown_are_marked() {
    let text = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\n";
    assert_eq!(
        block(&[text], (0, 0, "ten"), &[(0, 0, "nine"), (0, 0, "one")]),
        [
            "    |",
            "  1 | one",
            "    | --- other",
            "...",
            "  9 | nine",
            "    | ---- other",
            " 10 | ten",
            "    | ^^^ main",
            "    |",
        ]
    );
}

#[test]
fn a_place_over_several_lines_shows_its_first_and_last() {
    let text = "let x = [\n    1,\n    2,\n]\n";
    assert_eq!(
        block(&[text], (0, 0, "[\n    1,\n    2,\n]"), &[]),
        ["   |", " 1 | let x = [", "   |         ^", "...", " 4 | ]", "   | ^ main", "   |"]
    );
    assert_eq!(
        block(&["a\nb"], (0, 0, "\nb"), &[]),
        ["   |", " 1 | a", "   |  ^", " 2 | b", "   | ^ main", "   |"]
    );
}

#[test]
fn other_files_get_their_own_block() {
    assert_eq!(
        block(&["a", "b", "c"], (1, 0, "b"), &[(2, 0, "c"), (0, 0, "a"), (1, 0, "b")]),
        [
            "   |",
            " 1 | b",
            "   | ^ main",
            "   | - other",
            "   |",
            "  --> src/c.icy:1:1",
            "   |",
            " 1 | c",
            "   | - other",
            "   |",
            "  --> src/main.icy:1:1",
            "   |",
            " 1 | a",
            "   | - other",
            "   |",
        ]
    );
}

#[test]
fn odd_characters_keep_the_marks_in_place() {
    assert_eq!(
        block(&["\ta\tb"], (0, 0, "a\t"), &[(0, 0, "b")]),
        ["   |", " 1 |     a    b", "   |     ^^^^^ main", "   |          - other", "   |"]
    );
    assert_eq!(block(&["é雪🧊x"], (0, 0, "x"), &[])[1..3], [" 1 | é雪🧊x", "   |    ^ main"]);
    let hidden = "a\x1b[31mb";
    assert_eq!(
        block(&[hidden], (0, 0, "b"), &[])[1..3],
        [" 1 | a\u{FFFD}[31mb", "   |       ^ main"]
    );
}

#[test]
fn an_empty_place_has_one_mark() {
    assert_eq!(block(&["ab\n"], (0, 3, ""), &[]), ["   |", " 2 |", "   | ^ main", "   |"]);
    assert_eq!(block(&[""], (0, 0, ""), &[]), ["   |", " 1 |", "   | ^ main", "   |"]);
}

#[test]
fn messages_without_a_place_are_short() {
    let example = Example::new(&[]);
    let mut diagnostic = error(None);
    assert_eq!(example.show(&[diagnostic.clone()], Format::Plain), "error[E0301]: wrong\n");
    diagnostic.help = Some("install it".into());
    diagnostic.message = "bad \u{200B}\x1b\"'\\é".into();
    let wanted = "error[E0301]: bad \\u{200b}\\u{1b}\"'\\é\nhelp: install it\n";
    assert_eq!(example.show(&[diagnostic], Format::Plain), wanted);
}

#[test]
fn people_see_fifty_messages() {
    let example = Example::new(&[]);
    let show = |count| example.show(&vec![error(None); count], Format::Plain);
    assert_eq!(show(0), "");
    assert_eq!(show(2), "error[E0301]: wrong\n\nerror[E0301]: wrong\n");
    assert_eq!((show(50).matches("wrong").count(), show(50).contains("more")), (50, false));
    assert_eq!(show(53).matches("wrong").count(), 50);
    assert!(show(53).ends_with("wrong\n\nand 3 more\n"));
    assert_eq!(example.show(&vec![error(None); 53], Format::Json).lines().count(), 53);
}

/// A small JSON reader: turns a value into a readable form with keys in their order.
fn read_json(text: &mut std::str::Chars) -> String {
    let list = |text: &mut std::str::Chars, end: char, object: bool| {
        let mut parts = Vec::new();
        while !text.as_str().starts_with(end) {
            let mut part = read_json(text);
            if object {
                assert_eq!(text.next(), Some(':'));
                part = format!("{part}={}", read_json(text));
            }
            parts.push(part);
            if text.as_str().starts_with(',') {
                text.next();
            }
        }
        text.next();
        parts.join(" ")
    };
    match text.next().expect("a value") {
        '{' => format!("<{}>", list(text, '}', true)),
        '[' => format!("[{}]", list(text, ']', false)),
        '"' => {
            let mut out = String::new();
            loop {
                match text.next().expect("the text ends") {
                    '"' => return out,
                    '\\' => match text.next().expect("an escape") {
                        'u' => {
                            let digits: String = text.take(4).collect();
                            let number = u32::from_str_radix(&digits, 16).expect("four digits");
                            out.push(char::from_u32(number).expect("a character"));
                        }
                        char => out.push(char),
                    },
                    char => out.push(char),
                }
            }
        }
        first => {
            let rest = text.as_str();
            let end = rest.find([',', '}', ']']).expect("something follows");
            *text = rest[end..].chars();
            format!("{first}{}", &rest[..end])
        }
    }
}

#[test]
fn json_can_be_read_back() {
    let example = Example::new(&["one\ntwo \"é\" three\n", "b"]);
    let mut diagnostic = error(Some(example.label(0, 0, "one\ntwo", "not in JSON")));
    diagnostic.message = "a \"quote\", a \\, a \n and é\u{7f}".into();
    diagnostic.labels = vec![example.label(1, 0, "b", "b here"), example.label(0, 9, "three", "")];
    diagnostic.help = Some("do\tthis".into());
    let warning = Diagnostic { code: Code::W0004, ..error(None) };
    let shown = example.show(&[diagnostic, warning], Format::Json);
    assert!(!shown.contains('\x1b') && shown.ends_with('\n'));
    let read: Vec<String> = shown.lines().map(|line| read_json(&mut line.chars())).collect();
    assert_eq!(
        read,
        [
            "<code=E0301 level=error message=a \"quote\", a \\, a \\u{a} and é\\u{7f} file=src/main.icy \
             line=1 column=1 end_line=2 end_column=4 labels=[<message=b here file=src/b.icy line=1 column=1> \
             <message= file=src/main.icy line=2 column=9>] help=do\\u{9}this>",
            "<code=W0004 level=warning message=wrong file=null line=null column=null end_line=null \
             end_column=null labels=[] help=null>",
        ]
    );
}

#[test]
fn a_closed_output_is_an_error() {
    let mut full: &mut [u8] = &mut [];
    let result = render(&[error(None)], &FileTable::default(), Format::Plain, &mut full);
    assert!(result.is_err());
}

#[test]
fn hidden_characters_never_reach_the_terminal() {
    let hidden = "\u{202A}\u{202E}\u{2066}\u{2069}\u{200B}\u{200F}\u{2028}\u{FEFF}\u{7F}\u{1BCA0}";
    let example = Example::new(&[&format!("a{hidden}b")]);
    let mut diagnostic = error(Some(example.label(0, 1, "b", hidden)));
    diagnostic.message = hidden.to_string();
    diagnostic.help = Some(hidden.to_string());
    let json = example.show(&[diagnostic.clone()], Format::Json);
    assert!(json.chars().all(|char| char == '\n' || !hidden.contains(char)), "{json:?}");
    assert_eq!(json.matches("\\\\u{202e}").count(), 2);
    let shown = example.show(&[diagnostic], Format::Plain);
    assert!(shown.chars().all(|char| char == '\n' || !hidden.contains(char)), "{shown:?}");
    assert!(shown.contains(&format!(
        " 1 | a{}b\n   | {}^ ",
        "\u{FFFD}".repeat(10),
        " ".repeat(11)
    )));
    assert_eq!(shown.matches("\\u{202e}").count(), 3);

    let mut files = FileTable::default();
    let file = files.add("a\x1b[2J.icy", b"x".to_vec()).expect("a good file");
    let span = Span { file, start: 0, end: 1 };
    let mut out = Vec::new();
    let place = Some(Label { span, message: String::new() });
    render(&[error(place.clone())], &files, Format::Plain, &mut out)
        .expect("memory can be written");
    render(&[error(place)], &files, Format::Json, &mut out).expect("memory can be written");
    assert!(!out.contains(&0x1b));
}

#[test]
fn accents_stay_as_they_are() {
    let mut diagnostic = error(None);
    diagnostic.message = "cafe\u{301} \u{A0}".to_string();
    let shown = Example::new(&[]).show(&[diagnostic], Format::Plain);
    assert_eq!(shown, "error[E0301]: cafe\u{301} \\u{a0}\n");
}

#[test]
fn a_line_break_at_the_end_marks_nothing_more() {
    let wanted = ["   |", " 1 | ab", "   | ^^ main", "   |"];
    assert_eq!(block(&["ab\ncd\n"], (0, 0, "ab\n"), &[]), wanted);
    assert_eq!(block(&["ab\r\ncd\n"], (0, 0, "ab\r\n"), &[]), wanted);
    let two = block(&["ab\ncd\nef"], (0, 0, "b\ncd\n"), &[]);
    assert_eq!(two, ["   |", " 1 | ab", "   |  ^", " 2 | cd", "   | ^^ main", "   |"]);
}

#[test]
fn hidden_characters_in_a_path_keep_their_value_in_json() {
    let mut files = FileTable::default();
    let path = "a\u{202E}\u{0E0001}.icy";
    let file = files.add(path, Vec::new()).expect("a good file");
    let place = Some(Label { span: Span { file, start: 0, end: 0 }, message: String::new() });
    let mut out = Vec::new();
    render(&[error(place)], &files, Format::Json, &mut out).expect("memory can be written");
    let json = String::from_utf8(out).expect("messages are UTF-8");
    assert!(json.contains(r#""file":"a\u202e\udb40\udc01.icy""#), "{json}");
}

#[test]
fn a_place_after_the_text_is_shown_at_its_end() {
    let example = Example::new(&["ab"]);
    let mut place = example.label(0, 1, "b", "main");
    place.span.end = 10;
    let shown = example.show(&[error(Some(place))], Format::Plain);
    assert!(shown.ends_with(" 1 | ab\n   |  ^ main\n   |\n"), "{shown}");
}
