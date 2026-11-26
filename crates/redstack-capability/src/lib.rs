#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use redstack_ir::{Capability, IrGraph, NodeKind, Scenario, ScenarioStep, TopologyNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapabilitySeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityDiagnostic {
    pub severity: CapabilitySeverity,
    pub code: String,
    pub entity: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityBinding {
    pub step_id: String,
    pub capability: Capability,
    pub adapter_id: String,
    pub node_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenderedArtifact {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationCheck {
    pub step_id: String,
    pub capability: Capability,
    pub adapter_id: String,
    pub expectation: String,
    pub live_query_executed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityResolution {
    pub bindings: Vec<CapabilityBinding>,
    pub diagnostics: Vec<CapabilityDiagnostic>,
    pub artifacts: Vec<RenderedArtifact>,
    pub verification_plan: Vec<VerificationCheck>,
}

impl CapabilityResolution {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|item| item.severity == CapabilitySeverity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|item| item.severity == CapabilitySeverity::Error)
            .count()
    }
}

pub struct AdapterContext<'a> {
    pub graph: &'a IrGraph,
    pub scenario: &'a Scenario,
    pub step: &'a ScenarioStep,
    pub node: &'a TopologyNode,
    pub capability: Capability,
}

/// Capability adapters render review artifacts and verification contracts only.
/// They never receive credentials or a network client.
pub trait WildcardAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn supports(&self, capability: Capability) -> bool;
    fn matches(&self, node: &TopologyNode) -> bool;
    fn render(&self, context: &AdapterContext<'_>) -> Vec<RenderedArtifact>;
    fn verify(&self, context: &AdapterContext<'_>) -> Vec<VerificationCheck>;
}

struct SentinelAdapter;
struct PanOsAdapter;
struct FalconAdapter;

impl WildcardAdapter for SentinelAdapter {
    fn id(&self) -> &'static str {
        "sentinel"
    }

    fn supports(&self, capability: Capability) -> bool {
        matches!(
            capability,
            Capability::DetectionAnalytics | Capability::SoarAutomation
        )
    }

    fn matches(&self, node: &TopologyNode) -> bool {
        node.props.adapter_id.as_deref() == Some(self.id())
            || (node.kind == NodeKind::Siem
                && contains_any(node, &["sentinel", "microsoft sentinel"]))
    }

    fn render(&self, context: &AdapterContext<'_>) -> Vec<RenderedArtifact> {
        vec![json_artifact(
            format!(
                "integrations/sentinel/{}-{}.json",
                safe_name(&context.step.id),
                capability_name(context.capability)
            ),
            context,
            "Microsoft Sentinel analytics/SOAR registration plan",
        )]
    }

    fn verify(&self, context: &AdapterContext<'_>) -> Vec<VerificationCheck> {
        vec![verification(
            context,
            "Confirm expected telemetry and reviewed analytics are present in the bound workspace",
        )]
    }
}

impl WildcardAdapter for PanOsAdapter {
    fn id(&self) -> &'static str {
        "panos"
    }

    fn supports(&self, capability: Capability) -> bool {
        capability == Capability::NetworkPolicy
    }

    fn matches(&self, node: &TopologyNode) -> bool {
        node.props.adapter_id.as_deref() == Some(self.id())
            || (node.kind == NodeKind::Firewall
                && contains_any(node, &["palo alto", "pan-os", "panos"]))
    }

    fn render(&self, context: &AdapterContext<'_>) -> Vec<RenderedArtifact> {
        vec![yaml_artifact(
            format!(
                "integrations/panos/{}-network-policy.yml",
                safe_name(&context.step.id)
            ),
            context,
            "PAN-OS policy review plan",
        )]
    }

    fn verify(&self, context: &AdapterContext<'_>) -> Vec<VerificationCheck> {
        vec![verification(
            context,
            "Compare the approved policy export with modeled network-path requirements",
        )]
    }
}

impl WildcardAdapter for FalconAdapter {
    fn id(&self) -> &'static str {
        "falcon"
    }

    fn supports(&self, capability: Capability) -> bool {
        capability == Capability::EndpointTelemetry
    }

    fn matches(&self, node: &TopologyNode) -> bool {
        node.props.adapter_id.as_deref() == Some(self.id())
            || (node.kind == NodeKind::Edr && contains_any(node, &["crowdstrike", "falcon"]))
    }

    fn render(&self, context: &AdapterContext<'_>) -> Vec<RenderedArtifact> {
        vec![yaml_artifact(
            format!(
                "integrations/falcon/{}-endpoint-telemetry.yml",
                safe_name(&context.step.id)
            ),
            context,
            "Falcon sensor and policy review plan",
        )]
    }

    fn verify(&self, context: &AdapterContext<'_>) -> Vec<VerificationCheck> {
        vec![verification(
            context,
            "Confirm modeled endpoints report telemetry and the approved policy mode matches the scenario oracle",
        )]
    }
}

pub fn resolve(graph: &IrGraph, scenario: &Scenario) -> CapabilityResolution {
    let adapters: Vec<Box<dyn WildcardAdapter>> = vec![
        Box::new(SentinelAdapter),
        Box::new(PanOsAdapter),
        Box::new(FalconAdapter),
    ];
    let mut resolution = CapabilityResolution::default();
    let mut artifact_paths = BTreeSet::new();

    for step in &scenario.steps {
        for requirement in &step.requires.capabilities {
            let candidates = adapters
                .iter()
                .filter(|adapter| {
                    adapter.supports(requirement.capability)
                        && requirement
                            .adapter
                            .as_deref()
                            .is_none_or(|hint| adapter.id() == hint)
                })
                .flat_map(|adapter| {
                    graph
                        .nodes
                        .iter()
                        .filter(|node| adapter.matches(node))
                        .map(move |node| (adapter.as_ref(), node))
                })
                .collect::<Vec<_>>();

            match candidates.as_slice() {
                [] => resolution.diagnostics.push(CapabilityDiagnostic {
                    severity: if requirement.required {
                        CapabilitySeverity::Error
                    } else {
                        CapabilitySeverity::Warning
                    },
                    code: if requirement.required {
                        "E_CAPABILITY_UNBOUND"
                    } else {
                        "W_CAPABILITY_UNBOUND"
                    }
                    .into(),
                    entity: format!("scenario:{}:step:{}", scenario.id, step.id),
                    message: format!(
                        "no modeled adapter provides {:?}; output will record the omission",
                        requirement.capability
                    ),
                }),
                [(adapter, node)] => {
                    let context = AdapterContext {
                        graph,
                        scenario,
                        step,
                        node,
                        capability: requirement.capability,
                    };
                    resolution.bindings.push(CapabilityBinding {
                        step_id: step.id.clone(),
                        capability: requirement.capability,
                        adapter_id: adapter.id().into(),
                        node_id: node.id.clone(),
                    });
                    for artifact in adapter.render(&context) {
                        if artifact_paths.insert(artifact.path.clone()) {
                            resolution.artifacts.push(artifact);
                        }
                    }
                    resolution.verification_plan.extend(adapter.verify(&context));
                }
                _ => resolution.diagnostics.push(CapabilityDiagnostic {
                    severity: CapabilitySeverity::Error,
                    code: "E_CAPABILITY_AMBIGUOUS".into(),
                    entity: format!("scenario:{}:step:{}", scenario.id, step.id),
                    message: format!(
                        "multiple modeled adapters provide {:?}; set requires.capabilities[].adapter",
                        requirement.capability
                    ),
                }),
            }
        }
    }
    resolution.bindings.sort_by(|left, right| {
        (
            &left.step_id,
            left.capability,
            &left.adapter_id,
            &left.node_id,
        )
            .cmp(&(
                &right.step_id,
                right.capability,
                &right.adapter_id,
                &right.node_id,
            ))
    });
    resolution
        .artifacts
        .sort_by(|left, right| left.path.cmp(&right.path));
    resolution.verification_plan.sort_by(|left, right| {
        (&left.step_id, left.capability, &left.adapter_id).cmp(&(
            &right.step_id,
            right.capability,
            &right.adapter_id,
        ))
    });
    resolution
}

fn contains_any(node: &TopologyNode, needles: &[&str]) -> bool {
    let haystack = format!(
        "{} {} {} {}",
        node.props.vendor.as_deref().unwrap_or_default(),
        node.props.product.as_deref().unwrap_or_default(),
        node.props.model.as_deref().unwrap_or_default(),
        node.props.label.as_deref().unwrap_or_default()
    )
    .to_ascii_lowercase();
    needles.iter().any(|needle| haystack.contains(needle))
}

fn json_artifact(
    path: String,
    context: &AdapterContext<'_>,
    description: &str,
) -> RenderedArtifact {
    let content = serde_json::to_string_pretty(&serde_json::json!({
        "review_only": true,
        "adapter": adapter_for_capability(context.capability),
        "description": description,
        "scenario": context.scenario.id,
        "step": context.step.id,
        "technique": context.step.technique,
        "capability": context.capability,
        "bound_node": context.node.id,
        "live_action": false
    }))
    .expect("capability artifact is serializable");
    RenderedArtifact {
        path,
        content: format!("{content}\n"),
    }
}

fn yaml_artifact(
    path: String,
    context: &AdapterContext<'_>,
    description: &str,
) -> RenderedArtifact {
    RenderedArtifact {
        path,
        content: format!(
            "---\nreview_only: true\ndescription: {}\nscenario: {}\nstep: {}\ntechnique: {}\ncapability: {}\nbound_node: {}\nlive_action: false\n",
            yaml(description),
            yaml(&context.scenario.id),
            yaml(&context.step.id),
            yaml(&context.step.technique),
            yaml(capability_name(context.capability)),
            yaml(&context.node.id)
        ),
    }
}

fn verification(context: &AdapterContext<'_>, expectation: &str) -> VerificationCheck {
    VerificationCheck {
        step_id: context.step.id.clone(),
        capability: context.capability,
        adapter_id: adapter_for_capability(context.capability).into(),
        expectation: expectation.into(),
        live_query_executed: false,
    }
}

fn adapter_for_capability(capability: Capability) -> &'static str {
    match capability {
        Capability::DetectionAnalytics | Capability::SoarAutomation => "sentinel",
        Capability::NetworkPolicy => "panos",
        Capability::EndpointTelemetry => "falcon",
        Capability::NetworkSegmentation => "network-fabric-unimplemented",
        Capability::OntologyIngest => "palantir-unimplemented",
        Capability::DataLake => "microsoft-fabric-unimplemented",
    }
}

fn capability_name(capability: Capability) -> &'static str {
    match capability {
        Capability::NetworkPolicy => "network_policy",
        Capability::NetworkSegmentation => "network_segmentation",
        Capability::EndpointTelemetry => "endpoint_telemetry",
        Capability::DetectionAnalytics => "detection_analytics",
        Capability::SoarAutomation => "soar_automation",
        Capability::OntologyIngest => "ontology_ingest",
        Capability::DataLake => "data_lake",
    }
}

fn safe_name(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}

fn yaml(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn adapter_catalog() -> BTreeMap<&'static str, Vec<Capability>> {
    BTreeMap::from([
        (
            "sentinel",
            vec![Capability::DetectionAnalytics, Capability::SoarAutomation],
        ),
        ("panos", vec![Capability::NetworkPolicy]),
        ("falcon", vec![Capability::EndpointTelemetry]),
        ("palantir", Vec::new()),
        ("microsoft-fabric", Vec::new()),
        ("network-fabric", Vec::new()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph() -> IrGraph {
        serde_json::from_str(
            r#"{
              "version":1,"name":"SOC","mode":"defense","provider":"aws",
              "nodes":[
                {"id":"sentinel","kind":"siem","props":{"product":"Microsoft Sentinel","adapter_id":"sentinel"},"position":{"x":0,"y":0}},
                {"id":"target","kind":"workstation","props":{},"position":{"x":0,"y":0}}
              ],"edges":[],"metadata":{}
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn binds_claimed_capability_and_warns_for_honest_stub() {
        let scenario: Scenario = serde_json::from_str(
            r#"{
              "version":1,"id":"test","name":"test","target_range":"soc","steps":[{
                "id":"step","stage":"recon","technique":"T1046","targets":["target"],
                "requires":{"node_kinds":["workstation"],"network_paths":[],"capabilities":[
                  {"capability":"detection_analytics","required":true},
                  {"capability":"ontology_ingest","required":false,"adapter":"palantir"}
                ]},"telemetry":["test"],"detection":"test.yml"
              }],"metadata":{}
            }"#,
        )
        .unwrap();
        let resolution = resolve(&graph(), &scenario);
        assert!(!resolution.has_errors());
        assert_eq!(resolution.bindings.len(), 1);
        assert_eq!(resolution.bindings[0].adapter_id, "sentinel");
        assert!(resolution.diagnostics.iter().any(|item| {
            item.code == "W_CAPABILITY_UNBOUND" && item.message.contains("OntologyIngest")
        }));
        assert!(
            resolution
                .verification_plan
                .iter()
                .all(|item| !item.live_query_executed)
        );
    }
}
