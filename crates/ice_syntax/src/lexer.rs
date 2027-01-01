//! From source text to tokens. The rules are in `docs/spec/language.md` section 2.

use ice_base::{Code, Diagnostic, FileId, FileTable, Label, Sink, Span};

use crate::interpolate::find_dollar_brace;
use crate::{Token, TokenKind};

const NO_QUOTES: &str = "quotes and braces cannot stand inside `${...}`: give the value a name with `let`, and use the name here";

/// Splits a file into tokens. Together they are the whole text. Never fails: what is no token is
/// reported and becomes [`TokenKind::Error`].
pub fn lex(files: &FileTable, file: FileId, sink: &mut Sink) -> Vec<Token> {
    let text = files.get(file).text();
    let mut lexer = Lexer { file, text, at: 0, known_line_end: 0, endless_line: 0, sink };
    for (at, char) in text.char_indices().filter(|&(_, char)| is_hidden(char)) {
        let message = "hidden text-direction character is not allowed".to_string();
        lexer.report(Code::E0008, at, at + char.len_utf8(), message, None);
    }
    insert_semicolons(lexer.all_tokens(), text)
}

/// Splits a part of a file that lies within one line into tokens. Hidden characters in it are not reported, because
/// [`lex`] has done that for the whole file.
pub(crate) fn lex_part(text: &str, part: Span, sink: &mut Sink) -> Vec<Token> {
    let text = &text[..part.end as usize];
    let at = part.start as usize;
    let mut lexer = Lexer { file: part.file, text, at, known_line_end: 0, endless_line: 0, sink };
    lexer.all_tokens()
}

/// The value of a [`TokenKind::Text`] or [`TokenKind::Char`] token without `${...}`.
#[must_use]
pub fn text_value(token_text: &str) -> String {
    let mut rest = &token_text[1..token_text.len() - 1];
    let mut value = String::new();
    while let Some(char) = rest.chars().next() {
        let (char, length) = match char {
            '\\' => escape(rest).unwrap_or((char, 1)),
            _ => (char, char.len_utf8()),
        };
        value.push(char);
        rest = &rest[length..];
    }
    value
}

/// Characters that change the direction of text, so that code looks different from what it is.
fn is_hidden(char: char) -> bool {
    matches!(char, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// How many of the first bytes fit a condition.
fn count(text: &str, fits: impl Fn(&u8) -> bool) -> usize {
    text.bytes().take_while(fits).count()
}

/// Reads an escape at the start of a text. Returns the character and the length of the escape, or
/// only the length of what is wrong.
fn escape(text: &str) -> Result<(char, usize), usize> {
    let simple = |char| Ok((char, 2));
    let next = text[1..].chars().next().unwrap_or('\\');
    match next {
        'n' => simple('\n'),
        'r' => simple('\r'),
        't' => simple('\t'),
        '0' => simple('\0'),
        '\\' | '"' | '\'' | '$' => simple(next),
        'x' => {
            let length = 2 + count(&text[2..], u8::is_ascii_hexdigit).min(2);
            let number = u8::from_str_radix(&text[2..length], 16).ok();
            number
                .filter(|number| length == 4 && number.is_ascii())
                .map_or(Err(length), |number| Ok((char::from(number), length)))
        }
        'u' => {
            let Some(inner) = text[2..].strip_prefix('{') else { return Err(2) };
            let digits = count(inner, u8::is_ascii_hexdigit);
            if !inner[digits..].starts_with('}') {
                return Err(3 + digits);
            }
            let length = digits + 4;
            let number = u32::from_str_radix(&inner[..digits], 16).ok().filter(|_| digits <= 6);
            number.and_then(char::from_u32).map_or(Err(length), |char| Ok((char, length)))
        }
        _ => Err(1 + next.len_utf8()),
    }
}

/// A bracket that is open, and the line breaks directly in it that made no `;`.
struct Bracket {
    kind: TokenKind,
    line_breaks: Vec<(usize, Span)>,
}

/// Applies the newline rule: a line break ends a statement if no `(` or `[` is open, the last token
/// can end a statement, and the next one does not continue it. A `(` or `[` that is never closed does not count, so
/// that the mistakes after it can be found.
fn insert_semicolons(tokens: Vec<Token>, text: &str) -> Vec<Token> {
    use TokenKind::{
        Else, LeftBrace, LeftBracket, LeftParen, Newline, Otherwise, RightBrace, RightBracket,
        RightParen, Semicolon,
    };
    let mut open: Vec<Bracket> = Vec::new();
    // The places for a `;`: before which token, and where in the text.
    let mut semicolons: Vec<(usize, Span)> = Vec::new();
    let mut can_end = false;
    // Where a `;` belongs if the next token does not continue the statement.
    let mut place: Option<(usize, Span)> = None;
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.is_trivia() {
            if token.kind == Newline && can_end {
                place.get_or_insert((index, Span { end: token.span.start, ..token.span }));
            }
            continue;
        }
        let continues = text[token.span.start as usize..].starts_with('.')
            || matches!(token.kind, Else | Otherwise);
        if let Some(place) = place.take().filter(|_| !continues) {
            match open.last_mut() {
                Some(bracket) if bracket.kind != LeftBrace => bracket.line_breaks.push(place),
                _ => semicolons.push(place),
            }
        }
        match token.kind {
            LeftParen | LeftBracket | LeftBrace => {
                open.push(Bracket { kind: token.kind, line_breaks: Vec::new() });
            }
            RightParen | RightBracket => {
                _ = open.pop_if(|bracket| bracket.kind != LeftBrace);
            }
            RightBrace => {
                while let Some(bracket) = open.pop().filter(|bracket| bracket.kind != LeftBrace) {
                    semicolons.extend(bracket.line_breaks);
                }
            }
            _ => {}
        }
        can_end = token.kind.may_end_statement();
    }
    semicolons.extend(open.into_iter().flat_map(|bracket| bracket.line_breaks));
    semicolons.sort_unstable_by_key(|&(index, _)| index);
    let mut semicolons = semicolons.into_iter().peekable();
    let mut result = Vec::with_capacity(tokens.len() + semicolons.len());
    for (index, token) in tokens.into_iter().enumerate() {
        if let Some((_, span)) = semicolons.next_if(|&(before, _)| before == index) {
            result.push(Token { kind: Semicolon, span });
        }
        result.push(token);
    }
    result
}

struct Lexer<'a> {
    file: FileId,
    text: &'a str,
    /// The next byte to read.
    at: usize,
    /// The end of the line that was looked at last, so that each line is searched only once.
    known_line_end: usize,
    /// The end of the last line in which a text with quotes inside `${...}` had no clear end.
    endless_line: usize,
    sink: &'a mut Sink,
}

impl Lexer<'_> {
    fn span(&self, start: usize, end: usize) -> Span {
        let small = |at: usize| u32::try_from(at).expect("files are smaller than 4 GiB");
        Span { file: self.file, start: small(start), end: small(end) }
    }

    fn report(
        &mut self,
        code: Code,
        start: usize,
        end: usize,
        message: String,
        help: Option<&str>,
    ) {
        let place = Some(Label { span: self.span(start, end), message: String::new() });
        let help = help.map(str::to_string);
        self.sink.push(Diagnostic { place, code, message, labels: Vec::new(), help });
    }

    fn all_tokens(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while self.at < self.text.len() {
            let start = self.at;
            let kind = self.token();
            tokens.push(Token { kind, span: self.span(start, self.at) });
        }
        tokens
    }

    /// The text that is not read yet.
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    /// Reads one token. There must be text left.
    fn token(&mut self) -> TokenKind {
        let rest = self.rest();
        let first = rest.chars().next().unwrap_or(' ');
        let is_newline = |text: &str| text.starts_with('\n') || text.starts_with("\r\n");
        match first {
            _ if is_newline(rest) => {
                self.at += if first == '\r' { 2 } else { 1 };
                TokenKind::Newline
            }
            ' ' | '\t' | '\r' => {
                let blank = |&(at, char): &(usize, char)| {
                    matches!(char, ' ' | '\t' | '\r') && !is_newline(&rest[at..])
                };
                self.at += rest.char_indices().take_while(blank).count();
                TokenKind::Space
            }
            '/' if rest.starts_with("//") => {
                let kind = if rest.starts_with("///") {
                    TokenKind::DocComment
                } else {
                    TokenKind::Comment
                };
                self.at = self.line_end();
                kind
            }
            '"' | '\'' => self.quoted(first),
            '0'..='9' => self.number(),
            'a'..='z' | 'A'..='Z' | '_' => {
                let word = &rest[..count(rest, |&byte| is_word(byte))];
                let known = TokenKind::WORDS.iter().find(|(_, text)| *text == word);
                let kind = if word == "_" { TokenKind::Underscore } else { TokenKind::Name };
                let kind = known.map_or(kind, |&(kind, _)| kind);
                self.at += word.len();
                kind
            }
            _ => self.symbol(first),
        }
    }

    /// The end of this line, without its line break.
    fn line_end(&mut self) -> usize {
        if self.known_line_end <= self.at {
            let rest = self.rest();
            let line = rest
                .split_once('\n')
                .map_or(rest, |(line, _)| line.strip_suffix('\r').unwrap_or(line));
            self.known_line_end = self.at + line.len();
        }
        self.known_line_end
    }

    fn symbol(&mut self, first: char) -> TokenKind {
        let rest = self.rest();
        let fitting = TokenKind::SYMBOLS.iter().filter(|(_, text)| rest.starts_with(text));
        if let Some(&(kind, text)) = fitting.max_by_key(|(_, text)| text.len()) {
            self.at += text.len();
            return kind;
        }
        let start = self.at;
        self.at += first.len_utf8();
        if !is_hidden(first) {
            let message = format!("unexpected character `{first}`");
            self.report(Code::E0001, start, self.at, message, None);
        }
        TokenKind::Error
    }

    fn number(&mut self) -> TokenKind {
        const INT_ENDINGS: [&str; 9] = ["", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64"];
        let start = self.at;
        let rest = self.rest();
        let digits = |text: &str| count(text, |byte| byte.is_ascii_digit() || *byte == b'_');
        let mut kind = TokenKind::Int;
        let mut length;
        if rest.starts_with("0x") || rest.starts_with("0b") {
            let hex = rest.starts_with("0x");
            let is_digit = |byte: &u8| {
                if hex { byte.is_ascii_hexdigit() } else { matches!(byte, b'0' | b'1') }
            };
            length = 2 + count(&rest[2..], |byte| is_digit(byte) || *byte == b'_');
            if !rest[2..length].bytes().any(|byte| is_digit(&byte)) {
                self.at += count(rest, |&byte| is_word(byte));
                let message = "number has no digits after its prefix".to_string();
                self.report(Code::E0005, start, self.at, message, None);
                return TokenKind::Error;
            }
        } else {
            length = digits(rest);
            let fraction = rest[length..].strip_prefix('.').unwrap_or("");
            if fraction.starts_with(|char: char| char.is_ascii_digit()) {
                kind = TokenKind::Float;
                length += 1 + digits(fraction);
                let sign = |text: &str| usize::from(text.starts_with(['+', '-']));
                if let Some(exponent) = rest[length..].strip_prefix(['e', 'E']) {
                    let sign = sign(exponent);
                    let digits = count(&exponent[sign..], u8::is_ascii_digit);
                    length += if digits > 0 { 1 + sign + digits } else { 0 };
                }
            }
        }
        let ending = &rest[length..][..count(&rest[length..], |&byte| is_word(byte))];
        let endings = if kind == TokenKind::Int { &INT_ENDINGS[..] } else { &["", "f32", "f64"] };
        let known = endings.contains(&ending);
        let message = format!("unknown number ending `{ending}`");
        self.at += length + ending.len();
        if known {
            return kind;
        }
        self.report(Code::E0006, start + length, self.at, message, None);
        TokenKind::Error
    }

    /// Reads a text or a character with its quotes.
    fn quoted(&mut self, quote: char) -> TokenKind {
        let start = self.at;
        let line_end = self.line_end();
        let (mut characters, mut good) = (0, true);
        self.at += 1;
        while self.at < line_end {
            let next = self.rest().chars().next().unwrap_or(quote);
            if next == quote {
                self.at += 1;
                if quote == '\'' && characters != 1 {
                    let message = "character literal must hold exactly one character".to_string();
                    self.report(Code::E0004, start, self.at, message, None);
                    good = false;
                }
                if quote == '"' && !self.check_parts(start, line_end) {
                    return TokenKind::Error;
                }
                return match (good, quote) {
                    (false, _) => TokenKind::Error,
                    (true, '"') => TokenKind::Text,
                    (true, _) => TokenKind::Char,
                };
            }
            characters += 1;
            if next != '\\' {
                self.at += next.len_utf8();
                continue;
            }
            // A `\` at the end of the line escapes nothing, but only the missing quote is reported.
            let line = &self.text[self.at..line_end];
            match escape(line) {
                Ok((_, length)) => self.at += length,
                Err(length) => {
                    let bad = &line[..length];
                    // A hidden character has been reported already.
                    if !bad.contains(is_hidden) {
                        let message = format!("unknown escape `{bad}`");
                        self.report(Code::E0003, self.at, self.at + length, message, None);
                    }
                    self.at += length;
                    good = false;
                }
            }
        }
        self.at = line_end;
        self.report(Code::E0002, start, line_end, "text is not closed".to_string(), None);
        TokenKind::Error
    }

    /// Checks that each `${...}` in the text that was just read has a `}` before any quote or `{`. If not, reports it
    /// and goes on where the text was meant to end.
    fn check_parts(&mut self, start: usize, line_end: usize) -> bool {
        let quote = self.at - 1;
        let mut at = start + 1;
        while let Some(found) = find_dollar_brace(&self.text[at..quote]) {
            let hole = at + found as usize;
            let inside = hole + 2;
            let length = self.text[inside..=quote].find(['}', '{', '"', '\'']);
            let place = inside + length.expect("the text ends with a quote");
            let symbol = &self.text[place..=place];
            at = place + 1;
            if symbol == "}" {
                continue;
            }
            let is_known = self.endless_line == line_end;
            let meant = if is_known { None } else { meant_end(&self.text[start..line_end]) };
            let (from, to, detail) = if place == quote && meant.is_none() {
                (hole, inside, "`${` is not closed before the text ends".to_string())
            } else {
                (place, at, format!("`{symbol}` cannot stand inside `${{...}}`"))
            };
            self.sink.push(Diagnostic {
                place: Some(Label { span: self.span(from, to), message: detail }),
                code: Code::E0106,
                message: BAD_PART.to_string(),
                labels: Vec::new(),
                help: Some(NO_QUOTES.to_string()),
            });
            if let Some(meant) = meant {
                self.at = start + meant;
            } else if !is_known {
                self.endless_line = line_end;
                // With an odd number of quotes, the rest of the line is no code either.
                let quotes = self.text[self.at..line_end].matches('"').count();
                self.at = if quotes % 2 == 1 { line_end } else { self.at };
            }
            return false;
        }
        true
    }
}

/// The message of `E0106`. What is wrong stands at the place.
pub(crate) const BAD_PART: &str = "bad `${}` in text";

/// Where a text at the start of a line ends if texts and braces may stand inside its `${...}`.
fn meant_end(line: &str) -> Option<usize> {
    // The quotes and braces that are open here.
    let mut open = vec!['"'];
    let mut at = 1;
    while let Some(char) = line[at..].chars().next() {
        let in_text = open.last() == Some(&'"');
        let rest = &line[at..];
        at += match char {
            '\\' => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
            '$' if in_text && rest.starts_with("${") => {
                open.push('{');
                2
            }
            '"' if in_text => {
                open.pop();
                if open.is_empty() {
                    return Some(at + 1);
                }
                1
            }
            '"' => {
                open.push('"');
                1
            }
            '{' if !in_text => {
                open.push('{');
                1
            }
            '}' if !in_text => {
                open.pop();
                1
            }
            // A character such as `'"'`.
            '\'' if !in_text => {
                let inside = rest[1..]
                    .chars()
                    .next()
                    .map_or(0, |char| if char == '\\' { 2 } else { char.len_utf8() });
                if rest.get(1 + inside..).is_some_and(|rest| rest.starts_with('\'')) {
                    inside + 2
                } else {
                    1
                }
            }
            _ => char.len_utf8(),
        };
    }
    None
}

#[cfg(test)]
mod tests;
