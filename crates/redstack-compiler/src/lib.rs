#![forbid(unsafe_code)]

use std::{fs, path::Path};

use redstack_capability::{CapabilityResolution, resolve};
use redstack_emit::{GeneratedFile, emit, emit_scenario};
use redstack_ir::{IrGraph, NormalizeError, Scenario, Topology, normalize};
use redstack_provider::{BoundGraph, adapter};
use redstack_validator::{ValidationReport, validate, validate_scenario};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileOutput {
    pub graph: IrGraph,
    pub validation: ValidationReport,
    pub bound: BoundGraph,
    pub files: Vec<GeneratedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioCompileOutput {
    pub graph: IrGraph,
    pub topology_validation: ValidationReport,
    pub scenario: Scenario,
    pub scenario_validation: ValidationReport,
    pub capability_resolution: CapabilityResolution,
    pub bound: BoundGraph,
    pub files: Vec<GeneratedFile>,
}

#[derive(Debug, Error)]
pub enum CompileError {
    #[error("normalization failed: {0}")]
    Normalize(#[from] NormalizeError),
    #[error("validation failed with {0} error(s)")]
    Validation(usize),
    #[error("scenario validation failed with {0} error(s)")]
    ScenarioValidation(usize),
    #[error("capability binding failed with {0} error(s)")]
    CapabilityBinding(usize),
    #[error("output I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("unsafe generated path: {0}")]
    UnsafePath(String),
}

pub fn validate_topology(topology: Topology) -> Result<(IrGraph, ValidationReport), CompileError> {
    let graph = normalize(topology)?;
    let report = validate(&graph);
    Ok((graph, report))
}

pub fn compile(topology: Topology) -> Result<CompileOutput, CompileError> {
    let (graph, validation) = validate_topology(topology)?;
    if validation.has_errors() {
        return Err(CompileError::Validation(validation.error_count()));
    }
    let bound = adapter(graph.provider).bind(&graph);
    let files = emit(&graph, &bound);
    Ok(CompileOutput {
        graph,
        validation,
        bound,
        files,
    })
}

pub fn compile_scenario(
    topology: Topology,
    scenario: Scenario,
) -> Result<ScenarioCompileOutput, CompileError> {
    let base = compile(topology)?;
    let scenario_validation = validate_scenario(&base.graph, &scenario);
    if scenario_validation.has_errors() {
        return Err(CompileError::ScenarioValidation(
            scenario_validation.error_count(),
        ));
    }
    let capability_resolution = resolve(&base.graph, &scenario);
    if capability_resolution.has_errors() {
        return Err(CompileError::CapabilityBinding(
            capability_resolution.error_count(),
        ));
    }
    let mut files = base.files;
    files.extend(emit_scenario(&base.graph, &scenario));
    files.extend(
        capability_resolution
            .artifacts
            .iter()
            .map(|artifact| GeneratedFile {
                path: artifact.path.clone(),
                content: artifact.content.clone(),
            }),
    );
    let capability_manifest = serde_json::to_string_pretty(&capability_resolution)
        .expect("capability resolution is serializable");
    files.push(GeneratedFile {
        path: "integrations/capability-resolution.json".into(),
        content: format!("{capability_manifest}\n"),
    });
    if let Some(briefing) = files
        .iter_mut()
        .find(|file| file.path == "PURPLE-BRIEFING.md")
    {
        briefing.content.push_str("\n## Capability bindings\n\n");
        for binding in &capability_resolution.bindings {
            briefing.content.push_str(&format!(
                "- `{}` → `{:?}` via `{}` on `{}`\n",
                binding.step_id, binding.capability, binding.adapter_id, binding.node_id
            ));
        }
        for diagnostic in &capability_resolution.diagnostics {
            briefing.content.push_str(&format!(
                "- **{:?}** `{}`: {}\n",
                diagnostic.severity, diagnostic.code, diagnostic.message
            ));
        }
        if capability_resolution.bindings.is_empty() && capability_resolution.diagnostics.is_empty()
        {
            briefing
                .content
                .push_str("- No capability requirements were declared.\n");
        }
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(ScenarioCompileOutput {
        graph: base.graph,
        topology_validation: base.validation,
        scenario,
        scenario_validation,
        capability_resolution,
        bound: base.bound,
        files,
    })
}

/// Explicit side-effect boundary used only by the headless CLI.
pub fn write_output(output: &CompileOutput, destination: &Path) -> Result<(), CompileError> {
    write_files(&output.files, destination)
}

pub fn write_scenario_output(
    output: &ScenarioCompileOutput,
    destination: &Path,
) -> Result<(), CompileError> {
    write_files(&output.files, destination)
}

fn write_files(files: &[GeneratedFile], destination: &Path) -> Result<(), CompileError> {
    fs::create_dir_all(destination)?;
    let canonical_root = destination.canonicalize()?;
    for generated in files {
        let relative = Path::new(&generated.path);
        if relative.is_absolute()
            || relative
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            return Err(CompileError::UnsafePath(generated.path.clone()));
        }
        let target = canonical_root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, generated.content.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use redstack_ir::{Mode, Provider, Topology};

    use super::*;

    #[test]
    fn empty_defense_topology_compiles_deterministically() {
        let topology = Topology {
            name: "Empty".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            ..Topology::default()
        };
        let first = compile(topology.clone()).unwrap();
        let second = compile(topology).unwrap();
        assert_eq!(first.files, second.files);
        assert_eq!(first.files.len(), 10);
    }
}
