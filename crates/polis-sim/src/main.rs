//! `polis-sim [kpis.toml] [report.json]`: plays the rounds of the file, prints
//! one line per KPI and writes the results as JSON for scripts/red-list.ts.
//! The exit code is 0 even when a KPI fails: the red list judges.

use std::process::ExitCode;
use std::{env, fs};

use polis_sim::kpi::{KpiFile, evaluate};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let input = args.next().unwrap_or_else(|| "crates/polis-sim/kpis.toml".to_owned());
    let output = args.next().unwrap_or_else(|| "reports/sim.json".to_owned());
    match execute(&input, &output) {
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
