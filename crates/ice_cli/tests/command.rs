//! Runs the real `ice` program.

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
