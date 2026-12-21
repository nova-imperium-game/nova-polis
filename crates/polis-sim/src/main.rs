//! `polis-sim [kpis.toml] [report.json]`: plays the rounds of the file, prints
//! one line per KPI and writes the results as JSON for scripts/red-list.ts.
//! The exit code is 0 even when a KPI fails: the red list judges.
//!
//! `polis-sim sterne [report.json] [seeds] [kpis.toml]`: plays `seeds` runs
//! (default `stars_seeds` of kpis.toml) with the effect of the star kinds off and on and compares the
//! longest Richtquarz reign of each (the daily complete run, #793).
//!
//! `polis-sim testrunde [playtests.toml] [dir]`: plays the focuses of a
//! play-test and writes `bericht.md` and `bericht.json` into `dir` (#182).

use std::process::ExitCode;
use std::{env, fs};

use polis_sim::kpi::{KpiFile, evaluate, median_days, stars_comparison};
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
    if args.peek().is_some_and(|first| first == "sterne") {
        args.next();
        let output = args.next().unwrap_or_else(|| "reports/sterne.json".to_owned());
        let seeds = args.next().map(|text| text.parse::<u64>());
        let input = args.next().unwrap_or_else(|| "crates/polis-sim/kpis.toml".to_owned());
        return finish(
            seeds
                .transpose()
                .map_err(Into::into)
                .and_then(|seeds| stars(seeds, &output, &input)),
        );
    }
    let input = args.next().unwrap_or_else(|| "crates/polis-sim/kpis.toml".to_owned());
    let output = args.next().unwrap_or_else(|| "reports/sim.json".to_owned());
    finish(execute(&input, &output))
}

/// The threads when the machine does not say how many it has.
const SINGLE_THREAD: usize = 1;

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

fn stars(seeds: Option<u64>, output: &str, input: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file: KpiFile = toml::from_str(&fs::read_to_string(input)?)?;
    let spec = file
        .kpi
        .get("richtquarz-concentration")
        .ok_or("richtquarz-concentration fehlt in kpis.toml")?;
    let share_max = *spec.limits.get("share_max").ok_or("share_max fehlt")?;
    let days_max = *spec.limits.get("days_max").ok_or("days_max fehlt")?;
    let wide = *spec.limits.get("stars_seeds").ok_or("stars_seeds fehlt")?;
    let seeds = seeds.unwrap_or(u64::try_from(wide)?);
    let threads = std::thread::available_parallelism().map_or(SINGLE_THREAD, usize::from);
    let runs = stars_comparison(&file.run, seeds, share_max, threads)?;
    let stars_off: Vec<_> = runs.iter().map(|result| result.stars_off).collect();
    let stars_on: Vec<_> = runs.iter().map(|result| result.stars_on).collect();
    let days = |days: &[Option<i64>]| {
        days.iter()
            .map(|length| length.map_or("-".to_owned(), |length| length.to_string()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    eprintln!(
        "Richtquarz, längste Vorherrschaft über {share_max} ‰ ({seeds} Läufe zu {} Runden, Grenze {days_max} Tage)",
        file.run.rounds
    );
    eprintln!(
        "Sterne aus: Median {:?}, je Lauf: {}",
        median_days(&stars_off),
        days(&stars_off)
    );
    eprintln!(
        "Sterne an : Median {:?}, je Lauf: {}",
        median_days(&stars_on),
        days(&stars_on)
    );
    if let Some(parent) = std::path::Path::new(output).parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, serde_json::to_string_pretty(&runs)?)?;
    Ok(())
}
