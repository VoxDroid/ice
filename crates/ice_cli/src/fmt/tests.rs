use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::{OUTPUT_FAILED, dispatch};

const UGLY: &str = "fn f() {a}";
const TIDY: &str = "fn f() { a }\n";

/// An empty folder that is deleted at the end.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("ice-fmt-{}-{number}", std::process::id()));
        fs::create_dir_all(&path).expect("the temporary folder can be made");
        Self(path)
    }

    fn file(&self, name: &str, content: impl AsRef<[u8]>) -> String {
        let path = self.0.join(name);
        fs::write(&path, content).expect("the file can be written");
        path.to_string_lossy().into_owned()
    }

    fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(&self.0).expect("the folder can be read");
        let name = |entry: io::Result<fs::DirEntry>| {
            entry.expect("a readable entry").file_name().to_string_lossy().into_owned()
        };
        let mut names: Vec<String> = entries.map(name).collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // A folder that stays behind harms nothing.
        _ = fs::remove_dir_all(&self.0);
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(path).expect("the file can be read")
}

/// Runs `ice fmt` with these arguments.
fn ice_fmt(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = ["fmt"].iter().chain(args).map(ToString::to_string).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = dispatch(&args, &mut io::empty(), &mut out, &mut err).expect("memory works");
    let text = |bytes| String::from_utf8(bytes).expect("output is UTF-8");
    (code, text(out), text(err))
}

#[test]
fn files_are_laid_out_and_nothing_is_printed() {
    let folder = Folder::new();
    let first = folder.file("a.icy", UGLY);
    let second = folder.file("b.icy", "fn g() {\r\n}\r\n");
    assert_eq!(ice_fmt(&[&first, &second]), (0, String::new(), String::new()));
    assert_eq!((read(&first), read(&second)), (TIDY.to_string(), "fn g() {\n}\n".to_string()));
    assert_eq!(folder.names(), ["a.icy", "b.icy"]);
}

#[test]
fn a_file_with_nothing_to_change_is_not_written() {
    let folder = Folder::new();
    let path = folder.file("a.icy", TIDY);
    let written = || fs::metadata(&path).and_then(|data| data.modified()).expect("a file time");
    let before = written();
    assert_eq!(ice_fmt(&[&path]), (0, String::new(), String::new()));
    assert_eq!(ice_fmt(&["--check", &path]), (0, String::new(), String::new()));
    assert_eq!(written(), before);
}

#[test]
fn check_names_the_files_that_would_change_and_changes_nothing() {
    let folder = Folder::new();
    let first = folder.file("a.icy", UGLY);
    let second = folder.file("b.icy", TIDY);
    let third = folder.file("c.icy", UGLY);
    let names = format!("{first}\n{third}\n").replace('\\', "/");
    assert_eq!(ice_fmt(&[&first, &second, "--check", &third]), (1, names, String::new()));
    assert_eq!(read(&first), UGLY);
}

#[test]
fn a_file_with_a_mistake_stays_and_the_others_are_done() {
    let folder = Folder::new();
    let bad = folder.file("a.icy", "fn f( {");
    let good = folder.file("b.icy", UGLY);
    let (code, out, err) = ice_fmt(&[&bad, &good]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("error[E0101]: expected a name, found `{`\n"), "{err}");
    assert_eq!((read(&bad), read(&good)), ("fn f( {".to_string(), TIDY.to_string()));
}

#[test]
fn a_file_that_cannot_be_used_is_reported() {
    let folder = Folder::new();
    let binary = folder.file("a.icy", [0xFF]);
    let missing = folder.0.join("none.icy").to_string_lossy().into_owned();
    let (code, _, err) = ice_fmt(&[&missing, &binary]);
    assert_eq!(code, 1);
    assert!(err.starts_with("error[E0701]: cannot read `"), "{err}");
    assert!(err.contains("error[E0007]: `"), "{err}");
    assert!(!err.contains('\\'), "{err}");
}

#[test]
fn a_file_that_cannot_be_written_is_reported_and_stays() {
    let folder = Folder::new();
    let path = folder.file("a.icy", UGLY);
    // A folder stands where the new content would go first.
    let target = fs::canonicalize(&path).expect("the file exists");
    fs::create_dir(temporary_name(&target)).expect("the folder can be made");
    let (code, _, err) = ice_fmt(&[&path]);
    assert_eq!(code, 1);
    assert!(err.starts_with("error[E0702]: cannot write `"), "{err}");
    assert_eq!(read(&path), UGLY);
}

#[test]
fn nothing_is_left_behind_if_the_new_file_cannot_take_the_name() {
    let folder = Folder::new();
    let inside = folder.0.join("a.icy");
    fs::create_dir(&inside).expect("the folder can be made");
    assert!(replace(&inside, b"x").is_err());
    assert!(replace(&folder.0.join("none"), b"x").is_err());
    assert_eq!(folder.names(), ["a.icy"]);
}

#[test]
fn a_byte_order_mark_stays() {
    let folder = Folder::new();
    let path = folder.file("a.icy", format!("\u{FEFF}{UGLY}"));
    assert_eq!(ice_fmt(&[&path]).0, 0);
    assert_eq!(read(&path), format!("\u{FEFF}{TIDY}"));
    assert_eq!(ice_fmt(&["--check", &path]), (0, String::new(), String::new()));
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link_and_permissions_stay() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let folder = Folder::new();
    let path = folder.file("a.icy", UGLY);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).expect("permissions are set");
    let link = folder.0.join("b.icy");
    symlink(&path, &link).expect("a link can be made");
    assert_eq!(ice_fmt(&[&link.to_string_lossy()]).0, 0);
    assert!(fs::symlink_metadata(&link).expect("the link exists").is_symlink());
    assert_eq!(read(&path), TIDY);
    let mode = fs::metadata(&path).expect("the file exists").permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
}

#[test]
fn wrong_arguments_are_usage_errors() {
    let unknown = "error: unknown option `--chek`\nhelp: run `ice help`\n";
    assert_eq!(ice_fmt(&["--chek", "a.icy"]), (USAGE, String::new(), unknown.to_string()));
    let none = "error: no file is named\nhelp: run `ice fmt PATHS`\n";
    assert_eq!(ice_fmt(&["--check"]), (USAGE, String::new(), none.to_string()));
}

#[test]
fn a_mistake_of_the_formatter_is_a_compiler_bug() {
    let failure = Failure::Bug("formatting `a.icy` would lose a comment".to_string());
    let report =
        Report { name: "a.icy".to_string(), files: FileTable::default(), changed: Err(failure) };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(tell(report, false, &mut out, &mut err).expect("memory works"), BUG);
    let wanted = "compiler bug: formatting `a.icy` would lose a comment\n\
                  help: please report it, with the file that shows it\n";
    assert_eq!(String::from_utf8(err).expect("output is UTF-8"), wanted);
}

#[test]
fn a_closed_output_is_reported_as_failure() {
    let folder = Folder::new();
    let path = folder.file("a.icy", UGLY);
    for args in [&["--check", &path][..], &["--nothing"]] {
        let args: Vec<String> = ["fmt"].iter().chain(args).map(ToString::to_string).collect();
        let mut closed: &mut [u8] = &mut [];
        let mut also_closed: &mut [u8] = &mut [];
        let code = crate::run(&args, &mut io::empty(), &mut closed, &mut also_closed);
        assert_eq!(code, std::process::ExitCode::from(OUTPUT_FAILED));
    }
}

#[test]
fn programs_are_formatted_for_the_comparison() {
    assert_eq!(program(UGLY.as_bytes()), format!("ok\n{TIDY}"));
    assert!(program(b"fn").starts_with("error\nErrors("));
}
