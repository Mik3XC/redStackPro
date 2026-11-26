#![forbid(unsafe_code)]

use std::{fs, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use redstack_compiler::{
    compile, compile_scenario, validate_topology, write_output, write_scenario_output,
};
use redstack_ir::{Scenario, Topology};

#[derive(Parser)]
#[command(
    name = "redstackpro",
    version,
    about = "Visual range compiler — no deployment execution"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Normalize and validate a topology without generating files.
    Validate { topology: PathBuf },
    /// Compile a topology into reviewable Terraform/Ansible/Salt files.
    Compile {
        topology: PathBuf,
        #[arg(short, long, default_value = "export")]
        output: PathBuf,
    },
    /// Validate topology/scenario references and contracts without emitting files.
    ValidateScenario {
        topology: PathBuf,
        scenario: PathBuf,
    },
    /// Compile a topology plus a separate review-only purple-team scenario layer.
    CompileScenario {
        topology: PathBuf,
        scenario: PathBuf,
        #[arg(short, long, default_value = "export")]
        output: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("redstackpro: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Validate { topology } => {
            let topology = read_topology(&topology)?;
            let (graph, report) = validate_topology(topology)?;
            println!(
                "{}: {} node(s), {} edge(s)",
                graph.name,
                graph.nodes.len(),
                graph.edges.len()
            );
            for diagnostic in &report.diagnostics {
                println!(
                    "{:?} {} [{}]: {}",
                    diagnostic.severity, diagnostic.code, diagnostic.entity, diagnostic.message
                );
            }
            if report.has_errors() {
                return Err(
                    format!("validation failed with {} error(s)", report.error_count()).into(),
                );
            }
            println!(
                "validation passed with {} warning(s)",
                report.warning_count()
            );
        }
        Command::Compile { topology, output } => {
            let output_bundle = compile(read_topology(&topology)?)?;
            write_output(&output_bundle, &output)?;
            println!(
                "compiled {} file(s) into {}",
                output_bundle.files.len(),
                output.display()
            );
            println!("deployment was not executed");
        }
        Command::ValidateScenario { topology, scenario } => {
            let topology = read_topology(&topology)?;
            let scenario = read_scenario(&scenario)?;
            let output = compile_scenario(topology, scenario)?;
            println!(
                "{}: {} step(s), {} warning(s)",
                output.scenario.id,
                output.scenario.steps.len(),
                output.scenario_validation.warning_count()
            );
            println!("scenario validation passed; no actions were executed");
        }
        Command::CompileScenario {
            topology,
            scenario,
            output,
        } => {
            let output_bundle =
                compile_scenario(read_topology(&topology)?, read_scenario(&scenario)?)?;
            write_scenario_output(&output_bundle, &output)?;
            println!(
                "compiled {} topology + scenario file(s) into {}",
                output_bundle.files.len(),
                output.display()
            );
            println!("scenario runners and deployment were not executed");
        }
    }
    Ok(())
}

fn read_scenario(path: &PathBuf) -> Result<Scenario, Box<dyn std::error::Error>> {
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn read_topology(path: &PathBuf) -> Result<Topology, Box<dyn std::error::Error>> {
    let bytes = fs::read(path)?;
    Ok(serde_json::from_slice(&bytes)?)
}
