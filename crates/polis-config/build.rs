//! Generates the typed `Param` enum and the `SPECS` table from `params.toml`.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

#[derive(serde::Deserialize)]
struct Raw {
    label: String,
    system: String,
    unit: String,
    min: i64,
    max: i64,
    default: i64,
    live: bool,
}

fn variant(key: &str) -> String {
    key.split(['.', '_'])
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
        })
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=params.toml");
    let text = fs::read_to_string("params.toml")?;
    let groups: BTreeMap<String, BTreeMap<String, Raw>> = toml::from_str(&text)?;
    let mut params = Vec::new();
    for (group, entries) in groups {
        for (name, raw) in entries {
            let key = format!("{group}.{name}");
            if !(raw.min <= raw.default && raw.default <= raw.max) {
                return Err(format!("{key}: default {} outside {}..={}", raw.default, raw.min, raw.max).into());
            }
            params.push((key, raw));
        }
    }
    let mut out = String::from("/// A tunable number of the game, generated from `params.toml`.\n");
    out.push_str(
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]\n",
    );
    out.push_str("pub enum Param {\n");
    for (key, _) in &params {
        writeln!(
            out,
            "    /// `{key}`\n    #[serde(rename = \"{key}\")]\n    {},",
            variant(key)
        )?;
    }
    out.push_str("}\n\n/// The specs of every parameter, in the order of `Param::ALL`.\n#[allow(clippy::unreadable_literal, reason = \"generated from params.toml\")]\npub static SPECS: &[Spec] = &[\n");
    for (key, raw) in &params {
        writeln!(
            out,
            "    Spec {{ code: {key:?}, label: {:?}, system: {:?}, unit: {:?}, lowest: {}, highest: {}, default: {}, live: {} }},",
            raw.label, raw.system, raw.unit, raw.min, raw.max, raw.default, raw.live
        )?;
    }
    out.push_str("];\n\nimpl Param {\n    /// Every parameter, in a fixed order.\n    pub const ALL: &[Param] = &[\n");
    for (key, _) in &params {
        writeln!(out, "        Param::{},", variant(key))?;
    }
    out.push_str("    ];\n}\n");
    let dest = PathBuf::from(env::var("OUT_DIR")?).join("params.rs");
    fs::write(dest, out)?;
    Ok(())
}
