//! `polis-sim [kpis.toml] [report.json]`: plays the rounds of the file, prints
//! one line per KPI and writes the results as JSON for scripts/red-list.ts.
//! The exit code is 0 even when a KPI fails: the red list judges.
//!
//! `polis-sim testrunde [playtests.toml] [dir]`: plays the focuses of a
//! play-test and writes `bericht.md` and `bericht.json` into `dir` (#182).

use std::process::ExitCode;
use std::{env, fs};

use polis_sim::kpi::{KpiFile, evaluate};
use polis_sim::playtest::{PlaytestFile, play_focuses, render};

fn main() -> ExitCode {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|first| first == "testrunde") {
        args.next();
        let input = args
            .next()
            .unwrap_or_else(|| "crates/polis-sim/playtests.toml".to_owned());
        let output = args.next().unwrap_or_else(|| "reports/testrunde".to_owned());
        return finish(playtest(&input, &output));
    }
    let input = args.next().unwrap_or_else(|| "crates/polis-sim/kpis.toml".to_owned());
    let output = args.next().unwrap_or_else(|| "reports/sim.json".to_owned());
    finish(execute(&input, &output))
}

fn finish(outcome: Result<(), Box<dyn std::error::Error>>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("polis-sim: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute(input: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file: KpiFile = toml::from_str(&fs::read_to_string(input)?)?;
    let results = evaluate(&file);
    for result in &results {
        let mark = if result.passed { "grün" } else { "rot " };
        eprintln!("{mark} {} - {} ({})", result.id, result.title, result.detail);
    }
    if let Some(parent) = std::path::Path::new(output).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, serde_json::to_string_pretty(&results)?)?;
    Ok(())
}

fn playtest(input: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file: PlaytestFile = toml::from_str(&fs::read_to_string(input)?)?;
    let report = play_focuses(&file);
    fs::create_dir_all(output)?;
    let folder = std::path::Path::new(output);
    fs::write(folder.join("bericht.json"), serde_json::to_string_pretty(&report)?)?;
    fs::write(folder.join("bericht.md"), render(&report))?;
    for focus in &report.focus {
        eprintln!("{}: {} Befunde", focus.id, focus.findings.len());
    }
    Ok(())
}
