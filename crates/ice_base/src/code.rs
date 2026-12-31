//! The number of every error and warning.

/// How serious a message is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The program cannot be used.
    Error,
    /// The program works, but something in it is probably a mistake.
    Warning,
}

macro_rules! codes {
    ($($code:ident)*) => {
        /// Every error and warning. The texts are in `docs/implementation/reference.md` section 2 and
        /// `docs/spec/memory.md` section 11.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[expect(missing_docs, reason = "the two documents describe each code")]
        pub enum Code {
            $($code,)*
        }

        impl Code {
            /// All codes in order.
            pub const ALL: &[Code] = &[$(Code::$code,)*];

            /// The code as users see it, such as `E0301`.
            #[must_use]
            pub fn number(self) -> &'static str {
                const NUMBERS: &[&str] = &[$(stringify!($code),)*];
                NUMBERS[self as usize]
            }
        }
    };
}

codes! {
    E0001 E0002 E0003 E0004 E0005 E0006 E0007 E0008 E0009
    E0101 E0102 E0103 E0104 E0105 E0106 E0110 E0111 E0112
    E0201 E0202 E0203 E0204 E0205 E0206 E0207 E0208 E0209 E0210 E0211 E0212 E0213 E0214 E0215 E0216
    E0217 E0218 E0219 E0220
    E0301 E0302 E0303 E0304 E0305 E0306 E0307 E0308 E0309 E0310 E0311 E0312 E0313 E0314
    E0401 E0402 E0403 E0404 E0405 E0406 E0407 E0408 E0409 E0410
    E0501 E0502 E0503 E0504
    E0601 E0602 E0603 E0604 E0605 E0606 E0607 E0608
    E0701 E0702 E0703 E0704 E0705 E0706
    W0001 W0002 W0003 W0004
}

impl Code {
    /// Whether this is an error or a warning.
    #[must_use]
    pub fn level(self) -> Level {
        if self.number().starts_with('W') { Level::Warning } else { Level::Error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The codes in the first column of a table in a document.
    fn documented(path: &str) -> Vec<String> {
        let path = format!("{}/../../docs/{path}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).expect("the document exists");
        text.lines()
            .filter_map(|line| line.strip_prefix("| `")?.split_once("` |"))
            .map(|(code, _)| code.to_string())
            .filter(|code| code.len() == 5 && code.starts_with(['E', 'W']))
            .filter(|code| code[1..].bytes().all(|byte| byte.is_ascii_digit()))
            .collect()
    }

    #[test]
    fn the_codes_are_the_documented_ones() {
        let mut wanted = documented("implementation/reference.md");
        assert!(wanted.len() > 50, "the table in reference.md was not found");
        let ownership = documented("spec/memory.md");
        assert!(ownership.len() > 10, "the table in memory.md was not found");
        wanted.extend(ownership);
        wanted.sort();
        let actual: Vec<&str> = Code::ALL.iter().map(|code| code.number()).collect();
        assert_eq!(actual, wanted);
    }

    #[test]
    fn the_first_letter_decides_the_level() {
        assert_eq!((Code::E0301.number(), Code::E0301.level()), ("E0301", Level::Error));
        assert_eq!((Code::W0001.number(), Code::W0001.level()), ("W0001", Level::Warning));
    }
}
