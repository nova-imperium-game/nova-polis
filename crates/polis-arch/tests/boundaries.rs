//! The boundaries between the crates (okf/architecture/system.md):
//! the rules know no framework, the simulation knows no server, and only the
//! server knows Laravel for Rust.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

/// The normal dependencies of every workspace crate, by name.
fn dependencies() -> BTreeMap<String, BTreeSet<String>> {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("cargo metadata runs");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).expect("cargo metadata answers JSON");
    json["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .map(|package| {
            let names = package["dependencies"]
                .as_array()
                .expect("dependencies")
                .iter()
                .filter(|dependency| dependency["kind"].is_null())
                .map(|dependency| dependency["name"].as_str().expect("name").to_owned())
                .collect();
            (package["name"].as_str().expect("name").to_owned(), names)
        })
        .collect()
}

fn allowed(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn assert_only(crate_name: &str, names: &[&str]) {
    let all = dependencies();
    let actual = &all[crate_name];
    let permitted = allowed(names);
    let extra: Vec<&String> = actual.difference(&permitted).collect();
    assert!(extra.is_empty(), "{crate_name} may not depend on {extra:?}");
}

#[test]
fn the_registry_depends_on_nothing_of_the_game() {
    assert_only("polis-config", &["serde", "thiserror"]);
}

#[test]
fn the_rules_know_no_framework_and_no_io() {
    assert_only("polis-core", &["polis-config", "serde", "thiserror"]);
}

#[test]
fn the_simulation_plays_against_the_rules_only() {
    assert_only(
        "polis-sim",
        &["polis-config", "polis-core", "serde", "serde_json", "thiserror", "toml"],
    );
}

#[test]
fn only_the_server_knows_laravel() {
    for (name, names) in dependencies() {
        if name != "polis-server" {
            assert!(!names.contains("laravel-rust"), "{name} depends on laravel-rust");
        }
    }
}

#[test]
fn nothing_depends_on_the_server() {
    for (name, names) in dependencies() {
        assert!(!names.contains("polis-server"), "{name} depends on the server");
    }
}
