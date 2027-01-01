//! Runs the real `ice` program.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn the_program_prints_its_version_and_exit_codes() {
    let run =
        |arg: &str| Command::new(env!("CARGO_BIN_EXE_ice")).arg(arg).output().expect("ice starts");
    let version = run("version");
    assert_eq!(version.status.code(), Some(0));
    assert!(version.stdout.starts_with(b"ice "));
    assert_eq!(run("melt").status.code(), Some(2));
}

/// Runs `ice` in a folder. Returns the exit code, the output and the error output.
fn ice(folder: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ice"));
    let output = command.args(args).current_dir(folder).output().expect("ice starts");
    let text = |bytes| String::from_utf8(bytes).expect("output is UTF-8");
    (output.status.code(), text(output.stdout), text(output.stderr))
}

#[test]
fn a_project_is_checked_from_any_folder_in_it() {
    let project = std::env::temp_dir().join(format!("ice-command-{}", std::process::id()));
    let deep = project.join("src").join("deep");
    fs::create_dir_all(&deep).expect("folders can be made");

    let (code, out, err) = ice(&deep, &["check"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(err.starts_with("error[E0701]: cannot read `ice.toml`: "), "{err}");
    assert!(err.contains("\nhelp: run it in a folder with an `ice.toml`"), "{err}");

    fs::write(project.join("ice.toml"), "").expect("files can be written");
    assert_eq!(ice(&project, &["check"]), (Some(0), "ok\n".to_string(), String::new()));

    // As deep as reference.md allows, in the debug build.
    let nested = format!("fn f() {{ {}a{} }}\n", "(".repeat(255), ")".repeat(255));
    fs::write(deep.join("nested.icy"), nested).expect("files can be written");
    assert_eq!(ice(&deep, &["check"]), (Some(0), "ok\n".to_string(), String::new()));

    // 60 files with one mistake each: people see 50, tools see all.
    for number in 0..60 {
        let path = deep.join(format!("f{number:02}.icy"));
        fs::write(path, "fn f() { a b }\n").expect("files can be written");
    }
    let (code, out, err) = ice(&deep, &["check"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert_eq!(err.matches("error[E0101]").count(), 50);
    assert!(err.contains("  --> src/deep/f00.icy:1:12\n"), "{err}");
    assert!(err.ends_with("\n\nand 10 more\n"), "{err}");
    let (code, out, err) = ice(&deep, &["check", "--json"]);
    assert_eq!((code, out.as_str(), err.lines().count()), (Some(1), "", 60));
    assert!(err.lines().all(|line| line.starts_with('{') && line.ends_with('}')), "{err}");
    let _ = fs::remove_dir_all(&project);
}
