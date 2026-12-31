//! The kinds of tokens. They are the quoted words and symbols of `docs/spec/grammar.lark`.

use ice_base::Span;

macro_rules! kinds {
    (words { $($word:ident $word_text:literal)* } symbols { $($symbol:ident $symbol_text:literal)* }) => {
        /// What a token is.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum TokenKind {
            $(#[doc = concat!("The reserved word `", $word_text, "`.")] $word,)*
            $(#[doc = concat!("The symbol `", $symbol_text, "`.")] $symbol,)*
            /// The pattern `_`.
            Underscore,
            /// A name.
            Name,
            /// An integer, such as `1_000`, `0xFF` or `7u8`.
            Int,
            /// A number with a decimal point.
            Float,
            /// Text in double quotes.
            Text,
            /// A character in single quotes.
            Char,
            /// Spaces and tabs.
            Space,
            /// One line break.
            Newline,
            /// A comment that starts with `//`.
            Comment,
            /// A comment that starts with `///`.
            DocComment,
            /// Something that is no token. It has already been reported.
            Error,
        }

        impl TokenKind {
            /// All reserved words with their text.
            pub const WORDS: &[(TokenKind, &str)] = &[$((TokenKind::$word, $word_text),)*];

            /// All symbols with their text.
            pub const SYMBOLS: &[(TokenKind, &str)] = &[$((TokenKind::$symbol, $symbol_text),)*];
        }
    };
}

kinds! {
    words {
        And "and" Arena "arena" Break "break" Const "const" Continue "continue" Copy "copy"
        Defer "defer" Do "do" Dyn "dyn" Each "each" Else "else" Enum "enum" Extern "extern"
        Fail "fail" False "false" Fn "fn" For "for" Freeze "freeze" From "from" Ice "ice"
        If "if" Impl "impl" In "in" Let "let" Loop "loop" Match "match" Maybe "maybe" Mut "mut"
        Not "not" Once "once" Or "or" Otherwise "otherwise" Par "par" Pub "pub" Return "return"
        SelfWord "self" Static "static" Struct "struct" Take "take" Tasks "tasks" Test "test"
        Thaw "thaw" Trait "trait" True "true" Type "type" Unsafe "unsafe" Use "use" Var "var"
        View "view" While "while" Yield "yield"
    }
    symbols {
        LeftParen "(" RightParen ")" LeftBracket "[" RightBracket "]" LeftBrace "{"
        RightBrace "}" Semicolon ";" Comma "," Colon ":" Dot "." DotDot ".." DotDotEqual "..="
        At "@" Question "?" Bang "!" Tilde "~" Arrow "->" FatArrow "=>" Equal "="
        EqualEqual "==" BangEqual "!=" Less "<" LessEqual "<=" Greater ">" GreaterEqual ">="
        ShiftLeft "<<" ShiftRight ">>" Plus "+" PlusPercent "+%" PlusBar "+|" Minus "-"
        MinusPercent "-%" MinusBar "-|" Star "*" StarPercent "*%" StarBar "*|" Slash "/"
        Percent "%" Ampersand "&" Bar "|" Caret "^" PlusEqual "+=" MinusEqual "-="
        StarEqual "*=" SlashEqual "/=" PercentEqual "%=" AmpersandEqual "&=" BarEqual "|="
        CaretEqual "^=" ShiftLeftEqual "<<=" ShiftRightEqual ">>="
    }
}

impl TokenKind {
    /// Whether the parser skips this token.
    #[must_use]
    pub fn is_trivia(self) -> bool {
        use TokenKind::{Comment, DocComment, Newline, Space};
        matches!(self, Space | Newline | Comment | DocComment)
    }

    /// Whether a statement can end with this token, so that a line break after it counts.
    pub(crate) fn may_end_statement(self) -> bool {
        use TokenKind::{
            Break, Char, Continue, Error, False, Float, Int, Name, Question, Return, RightBrace,
            RightBracket, RightParen, SelfWord, Text, True, Underscore,
        };
        matches!(
            self,
            Name | Underscore
                | Int
                | Float
                | Text
                | Char
                | True
                | False
                | SelfWord
                | Return
                | Break
                | Continue
                | RightParen
                | RightBracket
                | RightBrace
                | Question
                | Error
        )
    }
}

/// A piece of source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    /// What it is.
    pub kind: TokenKind,
    /// Where it is. Only a `;` that a line break made is empty.
    pub span: Span,
}
