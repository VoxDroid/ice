//! Source files, and finding the line and column of a byte.

/// The largest source file, in bytes.
pub const MAX_FILE_SIZE: usize = 16 * 1024 * 1024;

const BYTE_ORDER_MARK: char = '\u{FEFF}';

/// A file, valid for the [`FileTable`] that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId(u32);

/// Why a file cannot be used as source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    /// The file is not valid UTF-8 (`E0007`).
    NotUtf8,
    /// The file is larger than [`MAX_FILE_SIZE`] (`E0009`).
    TooLarge,
}

/// A line and column. Both start at 1, and a column counts characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    /// The line.
    pub line: u32,
    /// The character in the line.
    pub column: u32,
}

/// One source file.
#[derive(Debug)]
pub struct File {
    path: String,
    text: String,
    /// The first byte of each line.
    line_starts: Vec<u32>,
    /// How many characters start before every [`STEP`]th byte, so that a column in a long line is found at once.
    characters: Vec<u32>,
}

const STEP: usize = 1024;

/// Counts the characters that start in these bytes.
fn count_characters(bytes: &[u8]) -> u32 {
    small(bytes.iter().filter(|&&byte| !(0x80..0xC0).contains(&byte)).count())
}

impl File {
    fn new(path: &str, bytes: Vec<u8>) -> Result<Self, FileError> {
        if bytes.len() > MAX_FILE_SIZE {
            return Err(FileError::TooLarge);
        }
        let mut text = String::from_utf8(bytes).map_err(|_| FileError::NotUtf8)?;
        if text.starts_with(BYTE_ORDER_MARK) {
            text.remove(0);
        }
        let after_breaks = text.match_indices('\n').map(|(at, _)| small(at + 1));
        let line_starts = std::iter::once(0).chain(after_breaks).collect();
        let mut before = 0;
        let characters = text.as_bytes().chunks(STEP).map(|chunk| {
            before += count_characters(chunk);
            before
        });
        let characters = std::iter::once(0).chain(characters).collect();
        Ok(Self { path: path.to_string(), text, line_starts, characters })
    }

    /// The path, as it was given to [`FileTable::add`].
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The whole text, without a byte order mark. Spans count its bytes.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// How many lines there are. An empty file has one, and so has the end after a last `\n`.
    #[must_use]
    pub fn line_count(&self) -> u32 {
        small(self.line_starts.len())
    }

    /// The text of a line, counted from 1, without its `\n` or `\r\n`.
    ///
    /// # Panics
    ///
    /// If there is no such line.
    #[must_use]
    pub fn line(&self, number: u32) -> &str {
        let start = self.line_starts[number as usize - 1] as usize;
        let rest = &self.text[start..];
        rest.split_once('\n').map_or(rest, |(line, _)| line.strip_suffix('\r').unwrap_or(line))
    }

    /// The line and column of a byte. A byte inside a character counts as the next one, a byte of a
    /// line break as the end of its line, and a byte after the text as the end of the text.
    #[must_use]
    pub fn position(&self, byte: u32) -> Position {
        let line = self.line_starts.partition_point(|&start| start <= byte);
        let start = self.line_starts[line - 1] as usize;
        let end = self.line_starts.get(line).map_or(self.text.len(), |&next| next as usize - 1);
        let has_return = line < self.line_starts.len() && self.text[start..end].ends_with('\r');
        let end = end - usize::from(has_return);
        let at = self.text.ceil_char_boundary((byte as usize).min(end));
        let column = self.characters_before(at) - self.characters_before(start) + 1;
        Position { line: small(line), column }
    }

    fn characters_before(&self, byte: usize) -> u32 {
        let step = byte / STEP;
        self.characters[step] + count_characters(&self.text.as_bytes()[step * STEP..byte])
    }
}

/// All files of one run of the compiler.
#[derive(Debug, Default)]
pub struct FileTable {
    files: Vec<File>,
}

impl FileTable {
    /// Adds a file. The path is only used for messages, which show it as it is given here. So it must be
    /// relative and use `/` on every system.
    ///
    /// # Errors
    ///
    /// If the content is too large or not UTF-8.
    pub fn add(&mut self, path: &str, bytes: Vec<u8>) -> Result<FileId, FileError> {
        let file = File::new(path, bytes)?;
        self.files.push(file);
        Ok(FileId(small(self.files.len() - 1)))
    }

    /// Returns a file.
    #[must_use]
    pub fn get(&self, id: FileId) -> &File {
        &self.files[id.0 as usize]
    }
}

/// Counts in a file fit in 32 bits, because of [`MAX_FILE_SIZE`].
fn small(number: usize) -> u32 {
    u32::try_from(number).expect("files are smaller than 4 GiB")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> File {
        File::new("a.icy", text.into()).expect("a good file")
    }

    /// The position of every byte, and of one after the end, as `line:column`.
    fn positions(text: &str) -> Vec<String> {
        let file = file(text);
        let ends = small(file.text().len());
        (0..=ends)
            .map(|byte| file.position(byte))
            .map(|position| format!("{}:{}", position.line, position.column))
            .collect()
    }

    #[test]
    fn columns_count_characters() {
        // Characters of 1, 2, 3 and 4 bytes. Bytes inside a character count as the next column.
        assert_eq!(positions("aé"), ["1:1", "1:2", "1:3", "1:3"]);
        assert_eq!(positions("雪b"), ["1:1", "1:2", "1:2", "1:2", "1:3"]);
        assert_eq!(positions("🧊b"), ["1:1", "1:2", "1:2", "1:2", "1:2", "1:3"]);
    }

    #[test]
    fn columns_in_long_lines_are_right_and_found_fast() {
        let text = format!("a\n{}\r\nb", "aé漢😀".repeat(200_000));
        let file = file(&text);
        let start = std::time::Instant::now();
        let characters = text[2..].char_indices().take_while(|&(_, char)| char != '\r');
        for (number, (at, _)) in characters.enumerate().step_by(37) {
            let column = small(number + 1);
            assert_eq!(file.position(small(at + 2)), Position { line: 2, column });
        }
        let column = 800_001;
        let end = text.find('\r').expect("there is one");
        for byte in [end, end + 1] {
            assert_eq!(file.position(small(byte)), Position { line: 2, column });
        }
        assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    }

    #[test]
    fn both_line_breaks_end_a_line() {
        assert_eq!(positions("a\nb"), ["1:1", "1:2", "2:1", "2:2"]);
        assert_eq!(positions("a\r\nb"), ["1:1", "1:2", "1:2", "2:1", "2:2"]);
        assert_eq!(positions("\n\n"), ["1:1", "2:1", "3:1"]);
        // A lone `\r` is an ordinary character.
        assert_eq!(positions("a\rb"), ["1:1", "1:2", "1:3", "1:4"]);
        assert_eq!(positions("a\r"), ["1:1", "1:2", "1:3"]);
    }

    #[test]
    fn lines_have_no_line_break() {
        let file = file("one\r\n\ntwo\rx\nlast");
        let lines: Vec<&str> = (1..=file.line_count()).map(|number| file.line(number)).collect();
        assert_eq!(lines, ["one", "", "two\rx", "last"]);
    }

    #[test]
    fn the_end_is_a_position() {
        assert_eq!(positions(""), ["1:1"]);
        assert_eq!((file("").line_count(), file("").line(1)), (1, ""));
        assert_eq!(file("a\n").line_count(), 2);
        assert_eq!(file("ab").position(u32::MAX), Position { line: 1, column: 3 });
    }

    #[test]
    fn one_byte_order_mark_is_removed() {
        assert_eq!(file("\u{FEFF}a\u{FEFF}").text(), "a\u{FEFF}");
        assert_eq!(positions("\u{FEFF}\u{FEFF}")[0], "1:1");
        assert_eq!(file("\u{FEFF}\u{FEFF}").text(), "\u{FEFF}");
    }

    #[test]
    fn bad_files_are_refused() {
        let mut files = FileTable::default();
        assert_eq!(files.add("a", vec![b'a', 0xFF]), Err(FileError::NotUtf8));
        assert_eq!(files.add("a", vec![0xE9, 0x9B]), Err(FileError::NotUtf8));
        assert_eq!(files.add("a", vec![b' '; MAX_FILE_SIZE + 1]), Err(FileError::TooLarge));
        assert!(files.add("a", vec![b' '; MAX_FILE_SIZE]).is_ok());
    }

    #[test]
    fn files_keep_their_order() {
        let mut files = FileTable::default();
        let first = files.add("src/a.icy", b"a".to_vec()).expect("a good file");
        let second = files.add("src/b.icy", b"b".to_vec()).expect("a good file");
        assert!(first < second);
        assert_eq!((files.get(first).path(), files.get(first).text()), ("src/a.icy", "a"));
        assert_eq!((files.get(second).path(), files.get(second).text()), ("src/b.icy", "b"));
    }
}
