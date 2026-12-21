//! Generates the typed `Param` enum and the `SPECS` table from the files of
//! `params/`: every number of the game lives there, never as a literal in the
//! code (ratchets/magic-numbers.txt, okf/architecture/config.md). One file per
//! group, named after it (`params/trade.toml` holds `trade.*`), so systems
//! built in parallel touch no common file (#173). All values are whole
//! numbers: fractions are per mille (‰), times are ms of game time.
//! `live = true` may change during a running round; a change applies from the
//! game time it is made at, never backwards.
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
    // Not `params.toml`: Cargo reruns a build script on every build while a
    // watched path is missing. The test `no_params_toml_is_left` guards it.
    println!("cargo::rerun-if-changed=params");
    if fs::metadata("params.toml").is_ok() {
        return Err("params.toml is split into params/<group>.toml (#173): move its sections there".into());
    }
    let mut groups: BTreeMap<String, BTreeMap<String, Raw>> = BTreeMap::new();
    for entry in fs::read_dir("params")? {
        let path = entry?.path();
        if path.extension().is_none_or(|found| found != "toml") {
            continue;
        }
        let stem = path
            .file_stem()
            .map_or_default(|stem| stem.to_string_lossy().into_owned());
        let file: BTreeMap<String, BTreeMap<String, Raw>> = toml::from_str(&fs::read_to_string(&path)?)?;
        for (group, entries) in file {
            if group != stem {
                return Err(format!("params/{stem}.toml holds `{group}.*`: put it into params/{group}.toml").into());
            }
            groups.insert(group, entries);
        }
    }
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
    let mut out = String::from("/// A tunable number of the game, generated from `params/`.\n");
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
    out.push_str("}\n\n/// The specs of every parameter, in the order of `Param::ALL`.\n#[allow(clippy::unreadable_literal, reason = \"generated from params/\")]\npub static SPECS: &[Spec] = &[\n");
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
