use std::path::Path;

use ice_base::{Code, Format, MAX_FILE_SIZE, render};

use super::*;

const GOOD: &str = "fn f() { }\n";
const BAD: &str = "fn f() { a b }\n";

/// A project in `/p` with the given files.
fn project(files: &[(&str, &str)]) -> Memory {
    let mut system = Memory::default();
    system.file("/p/ice.toml", "");
    system.folder("/p/src");
    for (path, text) in files {
        system.file(&format!("/p/{path}"), *text);
    }
    system
}

/// The output of a check of the project that holds `folder`.
fn checked_in(system: &dyn FileSystem, folder: &str, threads: usize) -> String {
    shown(&check(system, &Start::Folder(folder.into()), threads))
}

fn checked(system: &dyn FileSystem) -> String {
    checked_in(system, "/p", 4)
}

fn shown(checked: &Checked) -> String {
    let mut out = Vec::new();
    render(&checked.diagnostics, &checked.files, Format::Json, &mut out)
        .expect("memory can be written");
    String::from_utf8(out).expect("output is UTF-8")
}

/// The file of each message, or the message if there is no place.
fn places(checked: &Checked) -> Vec<String> {
    let place = |diagnostic: &Diagnostic| match &diagnostic.place {
        Some(label) => checked.files.get(label.span.file).path().to_string(),
        None => diagnostic.message.clone(),
    };
    checked.diagnostics.iter().map(place).collect()
}

fn error(kind: std::io::ErrorKind) -> String {
    std::io::Error::from(kind).to_string()
}

fn found(system: &dyn FileSystem) -> Checked {
    check(system, &Start::Folder("/p".into()), 2)
}

#[test]
fn only_icy_files_below_src_are_checked_in_byte_order() {
    let mut system = project(&[
        ("src/b.icy", BAD),
        ("src/a/z.icy", BAD),
        ("src/a.icy", BAD),
        ("src/B.icy", BAD),
        ("src/é.icy", BAD),
        ("src/notes.txt", BAD),
        ("src/c.ICY", BAD),
        ("src/d.icy/e.icy", BAD),
        ("other.icy", BAD),
        ("tests/t.icy", BAD),
    ]);
    system.folder("/p/src/empty");
    assert_eq!(
        places(&found(&system)),
        ["src/B.icy", "src/a.icy", "src/a/z.icy", "src/b.icy", "src/d.icy/e.icy", "src/é.icy"]
    );
}

#[test]
fn a_good_project_and_an_empty_src_have_no_errors() {
    assert_eq!(checked(&project(&[("src/main.icy", GOOD), ("src/a/b.icy", GOOD)])), "");
    let empty = found(&project(&[]));
    assert!(empty.diagnostics.is_empty());
}

#[test]
fn the_project_is_found_from_a_folder_below_it() {
    let mut system = project(&[("src/a/b/c.icy", BAD)]);
    let all = checked(&system);
    assert!(all.contains(r#""file":"src/a/b/c.icy""#), "{all}");
    assert_eq!(checked_in(&system, "/p/src/a/b", 1), all);
    system.folder("/p/docs/deep");
    assert_eq!(checked_in(&system, "/p/docs/deep", 1), all);
}

#[test]
fn the_nearest_project_wins() {
    let mut system = project(&[("src/outer.icy", BAD)]);
    system.file("/p/src/inner/ice.toml", "");
    system.file("/p/src/inner/src/in.icy", BAD);
    let inner = check(&system, &Start::Folder("/p/src/inner/src".into()), 2);
    assert_eq!(places(&inner), ["src/in.icy"]);
}

#[test]
fn no_project_is_reported() {
    let mut system = Memory::default();
    system.file("/q/src/a.icy", BAD);
    let result = check(&system, &Start::Folder("/q/src".into()), 1);
    let [diagnostic] = &result.diagnostics[..] else { panic!("{:?}", result.diagnostics) };
    assert_eq!(diagnostic.code, Code::E0701);
    let not_found = error(std::io::ErrorKind::NotFound);
    assert_eq!(diagnostic.message, format!("cannot read `ice.toml`: {not_found}"));
    assert!(diagnostic.help.as_deref().is_some_and(|help| help.contains("ice check FILE.icy")));
}

#[test]
fn an_ice_toml_that_cannot_be_read_stops_the_search() {
    let mut system = project(&[("src/a.icy", BAD)]);
    system.file("/p/src/ice.toml", "");
    system.deny("/p/src/ice.toml");
    let denied = error(std::io::ErrorKind::PermissionDenied);
    let result = check(&system, &Start::Folder("/p/src".into()), 1);
    assert_eq!(places(&result), [format!("cannot read `ice.toml`: {denied}")]);
}

#[test]
fn a_project_without_src_is_reported() {
    let mut system = Memory::default();
    system.file("/p/ice.toml", "");
    let not_found = error(std::io::ErrorKind::NotFound);
    assert_eq!(places(&found(&system)), [format!("cannot read `src`: {not_found}")]);
    system.file("/p/src", "");
    let no_folder = error(std::io::ErrorKind::NotADirectory);
    assert_eq!(places(&found(&system)), [format!("cannot read `src`: {no_folder}")]);
}

#[test]
fn what_cannot_be_read_is_reported_and_the_rest_is_checked() {
    let mut system = project(&[("src/a.icy", BAD), ("src/b.icy", BAD), ("src/c/d.icy", BAD)]);
    system.deny("/p/src/a.icy");
    system.deny("/p/src/c");
    system.link("/p/src/gone.icy", "/nowhere");
    system.link("/p/src/gone.txt", "/nowhere");
    let denied = error(std::io::ErrorKind::PermissionDenied);
    let not_found = error(std::io::ErrorKind::NotFound);
    assert_eq!(
        places(&found(&system)),
        [
            format!("cannot read `src/a.icy`: {denied}"),
            format!("cannot read `src/c`: {denied}"),
            format!("cannot read `src/gone.icy`: {not_found}"),
            "src/b.icy".to_string(),
        ]
    );
}

#[test]
fn bad_files_are_reported() {
    let mut system = project(&[]);
    system.file("/p/src/bytes.icy", [0xFF]);
    system.file("/p/src/large.icy", vec![b' '; MAX_FILE_SIZE + 5]);
    system.file("/p/src/full.icy", vec![b' '; MAX_FILE_SIZE]);
    assert_eq!(
        places(&found(&system)),
        ["`src/bytes.icy` is not valid UTF-8", "`src/large.icy` is larger than 16 MiB"]
    );
}

#[test]
fn links_that_lead_in_a_circle_are_not_followed() {
    let mut system = project(&[("src/a/b.icy", BAD), ("shared/s.icy", BAD)]);
    system.link("/p/src/a/here", "/p/src/a");
    system.link("/p/src/a/up", "/p/src");
    system.link("/p/src/a/top", "/p");
    system.link("/p/src/shared", "/p/shared");
    system.link("/p/src/again", "/p/shared");
    // A link that is not in a circle gives its files a second name.
    assert_eq!(places(&found(&system)), ["src/a/b.icy", "src/again/s.icy", "src/shared/s.icy"]);
}

#[test]
fn a_link_cannot_lead_out_of_a_linked_folder() {
    let mut system = project(&[("libs/shared/s.icy", BAD), ("libs/other/o.icy", BAD)]);
    system.link("/p/src/shared", "/p/libs/shared");
    system.link("/p/libs/shared/up", "/p/libs");
    assert_eq!(places(&found(&system)), ["src/shared/s.icy"]);
}

/// A file system in which a folder vanishes after it was listed.
struct Vanishing(Memory);

impl FileSystem for Vanishing {
    fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        self.0.read(path)
    }

    fn list(&self, folder: &Path) -> std::io::Result<Vec<Entry>> {
        self.0.list(folder)
    }

    fn real_path(&self, path: &Path) -> std::io::Result<std::path::PathBuf> {
        if path.ends_with("gone") {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        self.0.real_path(path)
    }
}

#[test]
fn a_folder_that_vanishes_is_reported() {
    let system = Vanishing(project(&[("src/gone/a.icy", GOOD)]));
    let not_found = error(std::io::ErrorKind::NotFound);
    assert_eq!(places(&found(&system)), [format!("cannot read `src/gone`: {not_found}")]);
}

#[test]
fn a_hundred_files_give_the_same_bytes_with_any_number_of_threads() {
    let mut system = project(&[]);
    for number in 0..100 {
        // Different lengths, so that the files are not finished in the order they were started.
        let text = GOOD.repeat(number * 7 % 50) + BAD;
        system.file(&format!("/p/src/f{number:02}.icy"), text);
    }
    let one = checked_in(&system, "/p", 1);
    assert_eq!(one.lines().count(), 100);
    for (number, line) in one.lines().enumerate() {
        assert!(line.contains(&format!(r#""file":"src/f{number:02}.icy""#)), "{line}");
    }
    for threads in [0, 8, 1000] {
        assert_eq!(checked_in(&system, "/p", threads), one);
    }
}

#[test]
fn there_are_never_more_threads_than_files() {
    let cases = [((8, 0), 0), ((8, 3), 3), ((2, 100), 2), ((0, 5), 1), ((1, 1), 1)];
    for ((threads, files), wanted) in cases {
        assert_eq!(workers(threads, files), wanted);
    }
}

#[test]
fn deep_nesting_fits_on_the_stack_of_a_thread() {
    // The block is one level, so this is the most that is allowed.
    let nested =
        |levels: usize| format!("fn f() {{ {}a{} }}\n", "(".repeat(levels), ")".repeat(levels));
    assert_eq!(checked(&project(&[("src/a.icy", &nested(255))])), "");
    let deeper = checked(&project(&[("src/a.icy", &nested(100_000))]));
    assert!(deeper.contains(r#""code":"E0110""#), "{deeper}");
}

#[test]
fn one_file_needs_no_project() {
    let mut system = Memory::default();
    system.file("dir/a.icy", BAD);
    let path: std::path::PathBuf = ["dir", "a.icy"].iter().collect();
    let result = check(&system, &Start::File(path), 8);
    assert_eq!(places(&result), ["dir/a.icy"]);
    let missing = check(&system, &Start::File("b.icy".into()), 8);
    let not_found = error(std::io::ErrorKind::NotFound);
    assert_eq!(places(&missing), [format!("cannot read `b.icy`: {not_found}")]);
    let folder = check(&system, &Start::File("dir".into()), 8);
    let is_folder = error(std::io::ErrorKind::IsADirectory);
    assert_eq!(places(&folder), [format!("cannot read `dir`: {is_folder}")]);
}

#[test]
fn links_to_themselves_in_memory_are_an_error() {
    let mut system = Memory::default();
    system.link("a", "a");
    assert!(system.read(Path::new("a")).is_err());
}

#[test]
fn the_disk_is_read() {
    let folder = std::env::temp_dir().join(format!("ice-driver-{}", std::process::id()));
    let src = folder.join("src");
    std::fs::create_dir_all(src.join("sub")).expect("folders can be made");
    std::fs::write(folder.join("ice.toml"), "").expect("files can be written");
    std::fs::write(src.join("sub").join("a.icy"), BAD).expect("files can be written");
    let large = std::fs::File::create(src.join("large.icy")).expect("files can be made");
    large.set_len(MAX_FILE_SIZE as u64 + 100).expect("files can grow");
    drop(large);

    let result = check(&Disk, &Start::Folder(src.clone()), 2);
    assert_eq!(places(&result), ["`src/large.icy` is larger than 16 MiB", "src/sub/a.icy"]);
    let read = Disk.read(&src.join("large.icy")).expect("the file can be read");
    assert_eq!(read.len(), MAX_FILE_SIZE + 1);
    assert!(Disk.read(&src.join("no.icy")).is_err());
    assert!(Disk.list(&src.join("no")).is_err());
    assert!(Disk.real_path(&src.join("no")).is_err());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_named_path_is_a_file_or_the_files_below_a_folder() {
    let system = project(&[("src/b.icy", GOOD), ("src/a/c.icy", GOOD), ("src/d.txt", GOOD)]);
    let mut sink = Sink::default();
    let mut names = |path: &str| {
        let found = named(&system, Path::new(path), &mut sink);
        found.into_iter().map(|source| source.name).collect::<Vec<_>>()
    };
    for folder in ["/p/src", "/p/src/"] {
        assert_eq!(names(folder), ["/p/src/a/c.icy", "/p/src/b.icy"]);
    }
    // A file is taken whatever its name is, and so is what does not exist.
    assert_eq!(names("/p/src/d.txt"), ["/p/src/d.txt"]);
    assert_eq!(names("/p/none"), ["/p/none"]);
    assert!(sink.finish().is_empty());
}

#[test]
fn the_help_names_the_command() {
    let mut sink = Sink::default();
    assert!(project_sources(&Memory::default(), Path::new("/p"), "fmt", &mut sink).is_empty());
    let help = sink.finish().remove(0).help;
    assert!(help.is_some_and(|help| help.ends_with("`ice fmt FILE.icy`")));
}
