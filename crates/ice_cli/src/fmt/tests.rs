use std::ffi::OsString;
use std::sync::atomic::{AtomicU32, Ordering};

use ice_base::Format;

use super::*;
use crate::{ERRORS, OUTPUT_FAILED, USAGE, dispatch};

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
    ice_fmt_in(&Surroundings::default(), args)
}

fn ice_fmt_in(surroundings: &Surroundings, args: &[&str]) -> (u8, String, String) {
    let args: Vec<OsString> = ["fmt"].iter().chain(args).map(OsString::from).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code =
        dispatch(&args, surroundings, &mut io::empty(), &mut out, &mut err).expect("memory works");
    let text = |bytes| String::from_utf8(bytes).expect("output is UTF-8");
    (code, text(out), text(err))
}

#[test]
fn files_are_laid_out_and_nothing_is_printed() {
    let folder = Folder::new();
    let first = folder.file("a.icy", UGLY);
    let second = folder.file("b.icy", "fn g() {\r\n}\r\n");
    assert_eq!(ice_fmt(&[&first, &second]), (0, String::new(), String::new()));
    assert_eq!((read(&first), read(&second)), (TIDY.to_string(), "fn g() { }\n".to_string()));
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
    assert!(err.contains("error[E0701]: cannot read `"), "{err}");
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

/// Windows keeps only whether a file is read-only, and does not let another file take the name of such a file.
#[cfg(windows)]
#[test]
fn a_read_only_file_stays_as_it_is() {
    let folder = Folder::new();
    let path = folder.file("a.icy", UGLY);
    let mut permissions = fs::metadata(&path).expect("the file exists").permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).expect("permissions are set");
    let (code, _, err) = ice_fmt(&[&path]);
    assert_eq!(code, ERRORS);
    assert!(err.starts_with("error[E0702]: cannot write `"), "{err}");
    assert_eq!(read(&path), UGLY);
    assert!(fs::metadata(&path).expect("the file exists").permissions().readonly());
    assert_eq!(folder.names(), ["a.icy"]);
    // Or the folder cannot be deleted.
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).expect("permissions are set");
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
fn wrong_options_are_usage_errors() {
    let unknown = "error: unknown option `--chek`\nhelp: run `ice help`\n";
    assert_eq!(ice_fmt(&["--chek", "a.icy"]), (USAGE, String::new(), unknown.to_string()));
}

#[test]
fn a_folder_stands_for_the_icy_files_below_it() {
    let folder = Folder::new();
    fs::create_dir(folder.0.join("deep")).expect("the folder can be made");
    let first = folder.file("b.icy", UGLY);
    let second = folder.file("deep/a.icy", UGLY);
    let other = folder.file("notes.txt", UGLY);
    let named = folder.0.to_string_lossy().replace('\\', "/");
    let names = format!("{named}/b.icy\n{named}/deep/a.icy\n");
    let slash = format!("{named}/");
    for path in [&named, &slash] {
        assert_eq!(ice_fmt(&["--check", path]), (1, names.clone(), String::new()));
    }
    assert_eq!(ice_fmt(&[&named]), (0, String::new(), String::new()));
    assert_eq!(
        (read(&first), read(&second), read(&other)),
        (TIDY.into(), TIDY.into(), UGLY.into())
    );
}

#[test]
fn without_a_path_the_project_is_laid_out() {
    let folder = Folder::new();
    let surroundings = Surroundings { folder: folder.0.clone(), ..Surroundings::default() };
    let (code, out, err) = ice_fmt_in(&surroundings, &[]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("error[E0701]: cannot read `ice.toml`: "), "{err}");
    assert!(err.contains("or name a file: `ice fmt FILE.icy`"), "{err}");

    folder.file("ice.toml", "");
    fs::create_dir(folder.0.join("src")).expect("the folder can be made");
    let inside = folder.file("src/a.icy", UGLY);
    let outside = folder.file("b.icy", UGLY);
    let listed = (1, "src/a.icy\n".to_string(), String::new());
    assert_eq!(ice_fmt_in(&surroundings, &["--check"]), listed);
    assert_eq!(ice_fmt_in(&surroundings, &[]), (0, String::new(), String::new()));
    assert_eq!((read(&inside), read(&outside)), (TIDY.into(), UGLY.into()));
}

#[test]
fn json_and_quiet_leave_only_messages() {
    let folder = Folder::new();
    let ugly = folder.file("a.icy", UGLY);
    let bad = folder.file("b.icy", "fn f() { a b }\n");
    let silent = (1, String::new(), String::new());
    for option in ["--json", "--quiet"] {
        assert_eq!(ice_fmt(&["--check", option, &ugly]), silent);
    }
    assert_eq!(ice_fmt(&["--check", "--verbose", &ugly]).1, format!("{ugly}\n").replace('\\', "/"));
    let shown = |terminal, no_color, options: &[&str]| {
        let surroundings = Surroundings { terminal, no_color, ..Surroundings::default() };
        let mut args = options.to_vec();
        args.push(&bad);
        let (code, out, err) = ice_fmt_in(&surroundings, &args);
        assert_eq!((code, out.as_str()), (1, ""));
        err
    };
    let plain = shown(false, false, &["--quiet"]);
    assert!(plain.starts_with("error[E0101]: "), "{plain}");
    assert!(shown(true, false, &[]).starts_with("\x1b[1;31merror"));
    assert_eq!(shown(true, true, &[]), plain);
    assert!(shown(true, false, &["--json"]).starts_with(r#"{"code":"E0101","#));
}

#[test]
fn the_messages_of_all_files_are_written_together() {
    let folder = Folder::new();
    for number in 0..60 {
        folder.file(&format!("f{number:02}.icy"), "fn f() { a b }\n");
    }
    let (code, _, err) = ice_fmt(&[&folder.0.to_string_lossy()]);
    assert_eq!((code, err.matches("error[E0101]").count()), (1, 50));
    assert!(err.ends_with("\n\nand 10 more\n"), "{err}");
}

#[test]
fn a_mistake_of_the_formatter_is_a_compiler_bug() {
    let mut outcome = Outcome::default();
    outcome.fail(Failure::Bug("formatting `a.icy` would lose a comment".to_string()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = tell(outcome, false, false, Format::Plain, &mut out, &mut err);
    assert_eq!(code.expect("memory works"), BUG);
    let wanted = "compiler bug: formatting `a.icy` would lose a comment\n\
                  help: please report it, with the file that shows it\n";
    assert_eq!(String::from_utf8(err).expect("output is UTF-8"), wanted);
}

#[test]
fn output_that_cannot_be_written_is_a_failure() {
    let folder = Folder::new();
    let ugly = folder.file("a.icy", UGLY);
    let bad = folder.file("b.icy", "x");
    let run = |args: &[&str]| {
        let args: Vec<OsString> = ["fmt"].iter().chain(args).map(OsString::from).collect();
        let mut closed: &mut [u8] = &mut [];
        let mut also_closed: &mut [u8] = &mut [];
        let nowhere = Surroundings::default();
        crate::run(&args, &nowhere, &mut io::empty(), &mut closed, &mut also_closed)
    };
    let failed = std::process::ExitCode::from(OUTPUT_FAILED);
    for args in [&["--check", &ugly][..], &[&bad], &["--nothing"]] {
        assert_eq!(run(args), failed);
    }
    let bugs = vec!["x".to_string()];
    let outcome = Outcome { bugs, ..Outcome::default() };
    let mut closed: &mut [u8] = &mut [];
    assert!(tell(outcome, false, false, Format::Plain, &mut Vec::new(), &mut closed).is_err());
}

#[test]
fn programs_are_formatted_for_the_comparison() {
    assert_eq!(program(UGLY.as_bytes()), format!("ok\n{TIDY}"));
    assert!(program(b"fn").starts_with("error\nErrors("));
}
