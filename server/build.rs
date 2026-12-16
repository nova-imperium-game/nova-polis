//! Rebuilds when the migrations or the schema change, and writes the
//! registers of the systems from a scan of their folders (#173): a system
//! registers itself in its own file, so parallel work on two systems touches
//! no common line (crates/polis-arch/tests/registers.rs).
//!
//! - `src/game/windows/<system>.rs` with `pub const WINDOWS: WindowSystem`
//!   is registered as it is; one with `pub const KEYS` as `KEYS`, `view` and
//!   `action`. One with `pub fn notices(` is a source of notices.
//! - `src/game/seeds/<system>.rs` with `pub const SCENARIOS` seeds them with
//!   its `seed`.
//!
//! Each file is still declared once in its `mod.rs` (`pub mod <system>;`,
//! sorted), so rustfmt and clippy see it; a file without one fails the build.
#![allow(clippy::expect_used, clippy::panic, reason = "a build script fails loudly")]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let windows = scan("src/game/windows");
    let seeds = scan("src/game/seeds");
    write(&out.join("window_systems.rs"), &window_systems(&windows));
    write(&out.join("notice_sources.rs"), &notice_sources(&windows));
    write(&out.join("seed_scenarios.rs"), &seed_scenarios(&seeds));
}

/// The files of a folder (without `mod.rs`), sorted, with their text; every
/// one must be declared in the folder's `mod.rs`.
fn scan(folder: &str) -> Vec<(String, String)> {
    println!("cargo::rerun-if-changed={folder}");
    let declared = fs::read_to_string(Path::new(folder).join("mod.rs")).expect("mod.rs of the register");
    let mut files: Vec<(String, String)> = fs::read_dir(folder)
        .expect("folder of the register")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|found| found == "rs"))
        .filter_map(|path| {
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            (stem != "mod").then(|| (stem, fs::read_to_string(&path).expect("source")))
        })
        .collect();
    files.sort();
    for (stem, _) in &files {
        assert!(
            declared.lines().any(|line| line.trim() == format!("pub mod {stem};")),
            "{folder}/{stem}.rs is not declared: add `pub mod {stem};` to {folder}/mod.rs"
        );
    }
    files
}

fn write(path: &Path, text: &str) {
    // Unchanged output keeps its time stamp, so nothing rebuilds for it.
    if fs::read_to_string(path).ok().as_deref() != Some(text) {
        fs::write(path, text).expect("OUT_DIR is writable");
    }
}

fn window_systems(files: &[(String, String)]) -> String {
    let mut text = String::from(
        "/// Every window of the game: the frame (map, account), then every system\n\
         /// of `src/game/windows`, sorted by file (written by build.rs, #173).\n\
         pub const SYSTEMS: &[WindowSystem] = &[\n    crate::game::map::WINDOWS,\n    crate::game::account::WINDOWS,\n",
    );
    for (stem, source) in files {
        if source.contains("pub const WINDOWS: WindowSystem") {
            writeln!(text, "    {stem}::WINDOWS,").expect("string");
        } else if source.contains("pub const KEYS") {
            writeln!(
                text,
                "    WindowSystem {{ keys: {stem}::KEYS, view: {stem}::view, action: {stem}::action }},"
            )
            .expect("string");
        }
    }
    text.push_str("];\n");
    text
}

fn notice_sources(files: &[(String, String)]) -> String {
    let mut text = String::from(
        "/// Every system that has notices, sorted by file (written by build.rs, #173).\n\
         pub const SOURCES: &[SourceFn] = &[\n",
    );
    for (stem, source) in files {
        if source.contains("pub fn notices(") {
            writeln!(text, "    crate::game::windows::{stem}::notices,").expect("string");
        }
    }
    text.push_str("];\n");
    text
}

fn seed_scenarios(files: &[(String, String)]) -> String {
    let seeding: Vec<&String> = files
        .iter()
        .filter(|(_, source)| source.contains("pub const SCENARIOS"))
        .map(|(stem, _)| stem)
        .collect();
    let mut text = String::from(
        "/// The scenarios of every system, sorted by file (written by build.rs, #173).\n\
         pub const ALL_SCENARIOS: &[&[&str]] = &[\n",
    );
    for stem in &seeding {
        writeln!(text, "    {stem}::SCENARIOS,").expect("string");
    }
    text.push_str(
        "];\n\n\
         /// Seeds the scenario `id`; `None` when no system has it yet. Every arm\n\
         /// is boxed, as the world makes each seed future large.\n\
         pub async fn scenario(id: &str, seed: &Seed) -> Option<laravel::Result<()>> {\n    match id {\n",
    );
    for stem in &seeding {
        writeln!(
            text,
            "        id if {stem}::SCENARIOS.contains(&id) => Some(Box::pin({stem}::seed(id, seed)).await),"
        )
        .expect("string");
    }
    text.push_str("        _ => None,\n    }\n}\n");
    text
}
