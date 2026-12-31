//! Snapshot tests: compares what `ice` writes to the error output with files in `tests/ui`.
//!
//! - `NAME.icy` is a program. It is checked with `ice check NAME.icy`.
//! - `NAME.args` holds command-line arguments, one on each line.
//! - `NAME.stderr` is the expected error output.
//!
//! To write the expected files again: `ICE_UPDATE=1 cargo test -p ice_cli --test ui`. Then read the difference.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs};

/// Runs `ice` with arguments in a folder and returns the error output.
type Run<'a> = &'a dyn Fn(&[String], &Path) -> Vec<u8>;

/// An empty folder that is deleted at the end.
struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!("ice-ui-{}-{number}", std::process::id()));
        fs::create_dir_all(&path).expect("the temporary folder can be made");
        Self(path)
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        // A folder that stays behind harms nothing, and a panic here would hide the real failure.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Whether to write the expected files. Never allowed in CI, where nobody would read the difference.
fn update_wanted(ci: Option<OsString>, update: Option<OsString>) -> Result<bool, String> {
    match (ci, update) {
        (Some(_), Some(_)) => Err("ICE_UPDATE must not be set in CI".to_string()),
        (_, update) => Ok(update.is_some_and(|value| value == "1")),
    }
}

/// All files below a folder, sorted, so that the order is the same on every system.
fn files_below(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("the test folder can be read") {
        let path = entry.expect("the test folder can be read").path();
        if path.is_dir() {
            files.extend(files_below(&path));
        } else {
            files.push(path);
        }
    }
    files.sort();
    files
}

/// Whether an exit code is one that `ice` gives on purpose. A crash has none, or a strange one.
fn ended_normally(code: Option<i32>) -> bool {
    code.is_some_and(|code| (0..=2).contains(&code))
}

/// Makes the output the same on every system and in every folder.
fn normalise(output: &[u8], folder: &Path) -> String {
    let mut text = String::from_utf8_lossy(output).replace("\r\n", "\n");
    // The same folder may have a longer name on macOS and Windows. Windows writes `\\?\` before it.
    let long = fs::canonicalize(folder).expect("the folder exists").to_string_lossy().to_string();
    let short = folder.to_string_lossy().to_string();
    let plain = long.strip_prefix(r"\\?\").unwrap_or(&long).to_string();
    for name in [&long, &plain, &short] {
        text = text.replace(name, "$DIR").replace(&name.replace('\\', "/"), "$DIR");
    }
    // What follows the folder is the rest of a path.
    let mut parts = text.split("$DIR");
    let mut result = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let end = part.find(char::is_whitespace).unwrap_or(part.len());
        result += "$DIR";
        result += &part[..end].replace('\\', "/");
        result += &part[end..];
    }
    result
}

/// Runs one test and returns the output.
fn run_case(case: &Path, run: Run) -> String {
    let folder = TempFolder::new();
    let args: Vec<String> = if case.extension().is_some_and(|extension| extension == "icy") {
        let name = case.file_name().expect("a file has a name").to_string_lossy().to_string();
        fs::copy(case, folder.0.join(&name)).expect("the test can be copied");
        vec!["check".to_string(), name]
    } else {
        let bytes = fs::read(case).expect("the test can be read");
        String::from_utf8_lossy(&bytes).lines().map(str::to_string).collect()
    };
    normalise(&run(&args, &folder.0), &folder.0)
}

/// Runs every test below a folder. Returns how many ran and what is wrong.
fn run_folder(folder: &Path, update: bool, run: Run) -> (usize, Vec<String>) {
    let (mut count, mut problems) = (0, Vec::new());
    for file in files_below(folder) {
        let name = file.strip_prefix(folder).expect("the file is in the folder").display();
        if file.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.')) {
            continue; // such as .DS_Store, which macOS makes by itself
        }
        let is = |wanted: &str| file.extension().is_some_and(|extension| extension == wanted);
        if is("stderr") {
            if !file.with_extension("icy").exists() && !file.with_extension("args").exists() {
                problems.push(format!("{name}: no test belongs to this file"));
            }
        } else if is("icy") || is("args") {
            count += 1;
            if is("args") && file.with_extension("icy").exists() {
                problems.push(format!("{name}: an .icy file has the same name"));
                continue;
            }
            let expected_file = file.with_extension("stderr");
            let actual = run_case(&file, run);
            if update {
                fs::write(&expected_file, actual).expect("the expected file can be written");
                continue;
            }
            let expected = fs::read(&expected_file).map(|bytes| normalise(&bytes, folder));
            match expected {
                Ok(expected) if expected == actual => {}
                Ok(expected) => problems.push(format!(
                    "{name}: different\n--- expected\n{expected}--- actual\n{actual}"
                )),
                Err(_) => problems.push(format!("{name}: its .stderr file is missing\n{actual}")),
            }
        } else {
            problems.push(format!("{name}: unknown kind of file"));
        }
    }
    (count, problems)
}

#[test]
fn snapshots_match() {
    let update =
        update_wanted(env::var_os("CI"), env::var_os("ICE_UPDATE")).expect("a safe setting");
    let run = |args: &[String], folder: &Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ice"));
        let output = command.args(args).current_dir(folder).output().expect("ice starts");
        assert!(ended_normally(output.status.code()), "ice {args:?} ended with {}", output.status);
        output.stderr
    };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ui");
    let (count, problems) = run_folder(&folder, update, &run);
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
    assert!(count > 0, "no test ran");
}

/// Makes a folder with the given files and runs it with an `ice` that repeats its arguments.
fn try_folder(files: &[(&str, &str)], update: bool) -> (TempFolder, usize, Vec<String>) {
    let folder = TempFolder::new();
    for (name, text) in files {
        let path = folder.0.join(name);
        fs::create_dir_all(path.parent().expect("a file has a folder"))
            .expect("folders can be made");
        fs::write(path, text).expect("files can be written");
    }
    let repeat = |args: &[String], place: &Path| {
        format!("{}\r\nin {}\n", args.join(" "), place.display()).into_bytes()
    };
    let (count, problems) = run_folder(&folder.0, update, &repeat);
    (folder, count, problems)
}

#[test]
fn matching_output_passes() {
    let files = [
        ("a.args", "one\ntwo words\n"),
        ("a.stderr", "one two words\nin $DIR\n"),
        (".DS_Store", ""),
        ("deep/b.icy", "fn main() { }\n"),
        ("deep/b.stderr", "check b.icy\r\nin $DIR\r\n"),
    ];
    let (_folder, count, problems) = try_folder(&files, false);
    assert_eq!((count, problems), (2, vec![]));
}

#[test]
fn every_mistake_is_reported() {
    let files = [
        ("different.args", "x\n"),
        ("different.stderr", "y\n"),
        ("leftover.stderr", ""),
        ("missing.args", "x\n"),
        ("notes.txt", ""),
        ("twice.args", ""),
        ("twice.icy", ""),
        ("twice.stderr", "check twice.icy\nin $DIR\n"),
    ];
    let (_folder, count, problems) = try_folder(&files, false);
    assert_eq!(count, 4);
    assert_eq!(
        problems,
        [
            "different.args: different\n--- expected\ny\n--- actual\nx\nin $DIR\n",
            "leftover.stderr: no test belongs to this file",
            "missing.args: its .stderr file is missing\nx\nin $DIR\n",
            "notes.txt: unknown kind of file",
            "twice.args: an .icy file has the same name",
        ]
    );
}

#[test]
fn updating_writes_the_expected_files() {
    let (folder, count, problems) = try_folder(&[("a.args", "x\n"), ("a.stderr", "old\n")], true);
    assert_eq!((count, problems), (1, vec![]));
    let written = fs::read_to_string(folder.0.join("a.stderr")).expect("the file was written");
    assert_eq!(written, "x\nin $DIR\n");
}

#[test]
fn updating_is_refused_in_ci() {
    let set = |text: &str| Some(OsString::from(text));
    assert_eq!(update_wanted(None, None), Ok(false));
    assert_eq!(update_wanted(set("true"), None), Ok(false));
    assert_eq!(update_wanted(None, set("1")), Ok(true));
    assert_eq!(update_wanted(None, set("0")), Ok(false));
    assert!(update_wanted(set("true"), set("1")).is_err());
}

#[test]
fn the_real_settings_are_used() {
    // This program again, as CI would run it by mistake.
    let mut command = Command::new(env::current_exe().expect("this program has a path"));
    command.args(["--exact", "snapshots_match"]).env("CI", "true").env("ICE_UPDATE", "1");
    let output = command.output().expect("this program starts");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("must not be set in CI"));
}

#[test]
fn every_name_of_the_folder_is_replaced() {
    let folder = TempFolder::new();
    let long = fs::canonicalize(&folder.0).expect("the folder exists").display().to_string();
    let short = folder.0.display().to_string();
    for name in [&long, &short, long.trim_start_matches(r"\\?\")] {
        for form in [name.to_string(), name.replace('\\', "/")] {
            assert_eq!(normalise(form.as_bytes(), &folder.0), "$DIR");
        }
    }
}

#[test]
fn a_program_that_is_not_utf_8_can_be_tested() {
    let folder = TempFolder::new();
    fs::write(folder.0.join("bad.icy"), [0xFF]).expect("files can be written");
    fs::write(folder.0.join("bad.stderr"), "1 byte\n").expect("files can be written");
    let run = |args: &[String], place: &Path| {
        let bytes = fs::read(place.join(&args[1])).expect("the program was copied");
        format!("{} byte\n", bytes.len()).into_bytes()
    };
    assert_eq!(run_folder(&folder.0, false, &run), (1, vec![]));
}

#[test]
fn paths_in_the_folder_use_slashes() {
    let folder = TempFolder::new();
    let path = folder.0.join("a").join("b.icy");
    let output = format!("at {} \\n and {}", path.display(), path.display());
    assert_eq!(normalise(output.as_bytes(), &folder.0), "at $DIR/a/b.icy \\n and $DIR/a/b.icy");
}

#[test]
fn a_crash_is_not_a_normal_end() {
    assert!([0, 1, 2].iter().all(|&code| ended_normally(Some(code))));
    assert!(
        [None, Some(-1_073_740_791), Some(101), Some(3)].iter().all(|&code| !ended_normally(code))
    );
}
