//! The rules are deterministic (okf/architecture/system.md, „Determinism“):
//! no clock, no outside chance, no floating point, no unordered maps, no IO
//! in the production code of `polis-config` and `polis-core`.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: &[(&str, &str)] = &[
    ("SystemTime", "the wall clock; the game time is handed in"),
    ("Instant", "the wall clock; the game time is handed in"),
    ("HashMap", "an unordered map; use BTreeMap"),
    ("HashSet", "an unordered set; use BTreeSet"),
    ("f32", "floating point; use whole numbers (per mille)"),
    ("f64", "floating point; use whole numbers (per mille)"),
    ("std::fs", "IO"),
    ("std::net", "IO"),
    ("std::env", "the environment; settings are handed in"),
    ("thread_rng", "outside chance; use polis_core::rng"),
    ("tokio", "a runtime"),
    ("unsafe", "unsafe code"),
];

fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("source folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found
}

fn production(text: &str) -> String {
    let code = text.split("#[cfg(test)]").next().unwrap_or_default();
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn words(code: &str) -> Vec<&str> {
    code.split(|character: char| !(character.is_alphanumeric() || character == '_' || character == ':'))
        .filter(|word| !word.is_empty())
        .collect()
}

fn offends(word: &str, forbidden: &str) -> bool {
    word == forbidden
        || word.starts_with(&format!("{forbidden}::"))
        || word.ends_with(&format!("::{forbidden}"))
        || word.contains(&format!("::{forbidden}::"))
}

#[test]
fn the_rules_use_nothing_that_breaks_a_replay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut findings = Vec::new();
    for krate in ["polis-config", "polis-core"] {
        for file in sources(&root.join(krate).join("src")) {
            let code = production(&fs::read_to_string(&file).expect("readable"));
            for word in words(&code) {
                for (forbidden, why) in FORBIDDEN {
                    if offends(word, forbidden) {
                        findings.push(format!("{}: {forbidden} ({why})", file.display()));
                    }
                }
            }
        }
    }
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn the_check_finds_what_it_looks_for() {
    let code = production("use std::collections::HashMap;\n// f64 in a comment\n#[cfg(test)]\nlet x: f64;");
    let found: Vec<&str> = words(&code)
        .into_iter()
        .filter(|word| word.contains("HashMap") || *word == "f64")
        .collect();
    assert_eq!(found, ["std::collections::HashMap"]);
}
