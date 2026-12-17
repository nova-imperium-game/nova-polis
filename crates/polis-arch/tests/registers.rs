//! Shared registers name no system (owner, 2026-12-16, #173): a system
//! registers itself in its own file, and the register finds it by a scan of
//! its folder. Parallel threads that each add a system then touch no common
//! line, which was the most frequent cause of merge conflicts (#173 counts
//! 13 to 17 conflicts in each of these files).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The stems of the files of a folder with the given extension.
fn stems(folder: &str, extension: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join(folder))
        .expect("folder exists")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|found| found == extension))
        .filter_map(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .filter(|stem| stem != "mod")
        .collect();
    names.sort();
    names
}

/// The code of a register without its comments and its `mod` lines, which
/// stay one sorted line per file (rustfmt follows them).
fn code(file: &str) -> String {
    fs::read_to_string(root().join(file))
        .expect("register exists")
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .filter(|line| !line.trim_start().starts_with("pub mod ") && !line.trim_start().starts_with("mod "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_names_none(register: &str, systems: &[String], pattern: impl Fn(&str) -> String) {
    let text = code(register);
    let named: Vec<&String> = systems
        .iter()
        .filter(|system| text.contains(&pattern(system)))
        .collect();
    assert!(
        named.is_empty(),
        "{register} names the systems {named:?}: register them in their own file (okf/architecture/shell.md)"
    );
}

#[test]
fn the_window_register_names_no_system() {
    let systems = stems("server/src/game/windows", "rs");
    assert_names_none("server/src/game/windows/mod.rs", &systems, |system| {
        format!("{system}::")
    });
}

#[test]
fn the_notice_register_names_no_system() {
    let systems = stems("server/src/game/windows", "rs");
    assert_names_none("server/src/game/notices.rs", &systems, |system| {
        format!("{system}::notices")
    });
}

#[test]
fn the_seed_register_names_no_system() {
    let systems = stems("server/src/game/seeds", "rs");
    assert_names_none("server/src/game/seeds/mod.rs", &systems, |system| format!("{system}::"));
}

#[test]
fn the_window_register_of_the_browser_imports_no_system() {
    let systems = stems("server/resources/js/windows", "tsx");
    assert_names_none("server/resources/js/windows/registry.ts", &systems, |system| {
        format!("'./{system}'")
    });
}
