use std::{fs, path::PathBuf};

use anyhow::Context;
use clap::{Parser, Subcommand};
use pqc_ct_core::{analyze, Samples};

#[derive(Debug, Parser)]
#[command(name = "pqc-ct-ci", version, about = "Defensive timing-distribution regression gate")]
struct Cli { #[command(subcommand)] command: Command }

#[derive(Debug, Subcommand)]
enum Command {
    /// Analyze two newline-separated sample files.
    Analyze { #[arg(long)] class_a: PathBuf, #[arg(long)] class_b: PathBuf, #[arg(long)] fail_on_high: bool },
    /// Run a deterministic demonstration.
    Demo,
}

fn main() -> anyhow::Result<()> {
    let (a, b, fail_on_high) = match Cli::parse().command {
        Command::Analyze { class_a, class_b, fail_on_high } => (read_samples(&class_a)?, read_samples(&class_b)?, fail_on_high),
        Command::Demo => (
            Samples::new(vec![100.0, 101.0, 99.0, 100.0, 102.0])?,
            Samples::new(vec![150.0, 151.0, 149.0, 152.0, 150.0])?,
            false,
        ),
    };
    let report = analyze(&a, &b);
    println!("{}", serde_json::to_string_pretty(&report)?);
    if fail_on_high && report.risk == pqc_ct_core::RiskLevel::High {
        anyhow::bail!("high timing-leakage risk detected");
    }
    Ok(())
}

fn read_samples(path: &PathBuf) -> anyhow::Result<Samples> {
    let text = fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let values = text.lines().filter(|line| !line.trim().is_empty()).map(|line| {
        line.trim().parse::<f64>().with_context(|| format!("invalid measurement in {}", path.display()))
    }).collect::<anyhow::Result<Vec<_>>>()?;
    Ok(Samples::new(values)?)
}
