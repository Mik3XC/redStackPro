#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Offense,
    Defense,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Aws,
    Gcp,
    Azure,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Network,
    InternetEndpoint,
    NatGateway,
    Dmz,
    Firewall,
    SecurityFabric,
    NetworkFabric,
    Site,
    LoadBalancer,
    Dns,
    Waf,
    VpnGateway,
    ApiGateway,
    Application,
    MessageBroker,
    Database,
    Cache,
    ObjectStorage,
    StorageArray,
    IdentityProvider,
    SecretsVault,
    Siem,
    Edr,
    OntologyPlatform,
    DataLake,
    PhysicalEventSource,
    DeviceController,
    MqttGateway,
    EventStream,
    EventConsumer,
    FinancialSettlement,
    VisionAnalytics,
    BehavioralAuth,
    MasterState,
    DriftEngine,
    QaReview,
    QuorumMember,
    FencingGateway,
    Pki,
    BackupVault,
    RecoveryTestEnvironment,
    ContainerRegistry,
    TriageFinding,
    KubernetesCluster,
    KubernetesNamespace,
    KubernetesWorkload,
    Jumpbox,
    Redirector,
    Teamserver,
    Collector,
    Operator,
    DomainController,
    MemberServer,
    Workstation,
}

impl NodeKind {
    pub fn is_offense(self) -> bool {
        matches!(
            self,
            Self::Jumpbox | Self::Redirector | Self::Teamserver | Self::Collector | Self::Operator
        )
    }

    pub fn is_defense(self) -> bool {
        matches!(
            self,
            Self::DomainController | Self::MemberServer | Self::Workstation
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    Manages,
    NetworkReachability,
    DomainJoin,
    ParentChildTrust,
    CrossForestTrust,
    Contains,
    Observes,
    RoutesTo,
    DependsOn,
    PotentialPath,
    HostedIn,
    MapsTo,
    Telemetry,
    Mqtt,
    Amqp,
    Bridge,
    Consume,
    Transaction,
    Subscribes,
    QuorumMember,
    Fences,
    OffsiteBackup,
    RestoreTest,
    IrreversibleAction,
    Authorizes,
    ComparesAgainst,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CanvasPoint {
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
}

impl Default for CanvasPoint {
    fn default() -> Self {
        Self { x: 80.0, y: 80.0 }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct NodeProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operators: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exposure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criticality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mitre_techniques: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill_chain_phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cidr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nat_mapping: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub availability_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ha_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replication_role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub topics: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queues: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authority_role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quorum_group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_domain: Option<String>,
    #[serde(default, flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TopologyNode {
    pub id: String,
    pub kind: NodeKind,
    #[serde(default)]
    pub props: NodeProps,
    #[serde(default)]
    pub position: CanvasPoint,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub provider_overrides: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TopologyEdge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Topology {
    pub version: u32,
    pub name: String,
    pub mode: Mode,
    pub provider: Provider,
    #[serde(default)]
    pub nodes: Vec<TopologyNode>,
    #[serde(default)]
    pub edges: Vec<TopologyEdge>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

impl Default for Topology {
    fn default() -> Self {
        Self {
            version: 1,
            name: "Untitled Range".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: Vec::new(),
            edges: Vec::new(),
            metadata: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IrGraph {
    pub version: u32,
    pub name: String,
    pub mode: Mode,
    pub provider: Provider,
    pub nodes: Vec<TopologyNode>,
    pub edges: Vec<TopologyEdge>,
    pub metadata: BTreeMap<String, Value>,
}

/// A scenario is a separate IR layer. It references topology IDs but never owns or mutates nodes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scenario {
    pub version: u32,
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub target_range: String,
    #[serde(default)]
    pub steps: Vec<ScenarioStep>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KillChainStage {
    Recon,
    Weaponization,
    Delivery,
    Exploitation,
    Installation,
    CommandAndControl,
    ActionsOnObjectives,
    Detection,
    Containment,
    HumanReview,
    Recovery,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScenarioAction {
    /// Declarative runner name retained for an external, separately authorized harness.
    pub runner: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScenarioRequirements {
    #[serde(default)]
    pub node_kinds: Vec<NodeKind>,
    #[serde(default)]
    pub network_paths: Vec<Vec<String>>,
    #[serde(default)]
    pub capabilities: Vec<CapabilityRequirement>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    NetworkPolicy,
    NetworkSegmentation,
    EndpointTelemetry,
    DetectionAnalytics,
    SoarAutomation,
    OntologyIngest,
    DataLake,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapabilityRequirement {
    pub capability: Capability,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScenarioStep {
    pub id: String,
    pub stage: KillChainStage,
    pub technique: String,
    #[serde(default)]
    pub targets: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<ScenarioAction>,
    #[serde(default)]
    pub requires: ScenarioRequirements,
    #[serde(default)]
    pub telemetry: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detection: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum NormalizeError {
    #[error("topology version {0} is not supported")]
    UnsupportedVersion(u32),
    #[error("topology name cannot be empty")]
    EmptyName,
    #[error("node id cannot be empty")]
    EmptyNodeId,
    #[error("duplicate node id: {0}")]
    DuplicateNodeId(String),
}

pub fn normalize(mut topology: Topology) -> Result<IrGraph, NormalizeError> {
    if topology.version != 1 {
        return Err(NormalizeError::UnsupportedVersion(topology.version));
    }
    topology.name = topology.name.trim().to_owned();
    if topology.name.is_empty() {
        return Err(NormalizeError::EmptyName);
    }

    let mut ids = BTreeSet::new();
    for node in &mut topology.nodes {
        node.id = node.id.trim().to_lowercase().replace(' ', "-");
        if node.id.is_empty() {
            return Err(NormalizeError::EmptyNodeId);
        }
        if !ids.insert(node.id.clone()) {
            return Err(NormalizeError::DuplicateNodeId(node.id.clone()));
        }
        if let Some(label) = &mut node.props.label {
            *label = label.trim().to_owned();
        }
        node.props.operators.sort();
        node.props.operators.dedup();
        node.props.ports.sort_unstable();
        node.props.ports.dedup();
        node.props.mitre_techniques.sort();
        node.props.mitre_techniques.dedup();
        node.props.topics.sort();
        node.props.topics.dedup();
        node.props.queues.sort();
        node.props.queues.dedup();
        // rSP intentionally models evidence and validation status, not subjective confidence.
        node.props.extra.remove("confidence");
        node.props.extra.remove("confidence_ceiling");
    }
    topology.nodes.sort_by(|left, right| left.id.cmp(&right.id));
    topology.edges.sort_by(|left, right| {
        (&left.from, &left.to, edge_rank(left.kind)).cmp(&(
            &right.from,
            &right.to,
            edge_rank(right.kind),
        ))
    });
    topology.edges.dedup();

    Ok(IrGraph {
        version: topology.version,
        name: topology.name,
        mode: topology.mode,
        provider: topology.provider,
        nodes: topology.nodes,
        edges: topology.edges,
        metadata: topology.metadata,
    })
}

fn edge_rank(kind: EdgeKind) -> u8 {
    match kind {
        EdgeKind::Manages => 0,
        EdgeKind::NetworkReachability => 1,
        EdgeKind::DomainJoin => 2,
        EdgeKind::ParentChildTrust => 3,
        EdgeKind::CrossForestTrust => 4,
        EdgeKind::Contains => 5,
        EdgeKind::Observes => 6,
        EdgeKind::RoutesTo => 7,
        EdgeKind::DependsOn => 8,
        EdgeKind::PotentialPath => 9,
        EdgeKind::HostedIn => 10,
        EdgeKind::MapsTo => 11,
        EdgeKind::Telemetry => 12,
        EdgeKind::Mqtt => 13,
        EdgeKind::Amqp => 14,
        EdgeKind::Bridge => 15,
        EdgeKind::Consume => 16,
        EdgeKind::Transaction => 17,
        EdgeKind::Subscribes => 18,
        EdgeKind::QuorumMember => 19,
        EdgeKind::Fences => 20,
        EdgeKind::OffsiteBackup => 21,
        EdgeKind::RestoreTest => 22,
        EdgeKind::IrreversibleAction => 23,
        EdgeKind::Authorizes => 24,
        EdgeKind::ComparesAgainst => 25,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_is_deterministic() {
        let topology = Topology {
            nodes: vec![
                TopologyNode {
                    id: "Node B".into(),
                    kind: NodeKind::Workstation,
                    props: NodeProps::default(),
                    position: CanvasPoint::default(),
                    provider_overrides: BTreeMap::new(),
                },
                TopologyNode {
                    id: "node-a".into(),
                    kind: NodeKind::DomainController,
                    props: NodeProps::default(),
                    position: CanvasPoint::default(),
                    provider_overrides: BTreeMap::new(),
                },
            ],
            ..Topology::default()
        };
        let graph = normalize(topology).unwrap();
        assert_eq!(graph.nodes[0].id, "node-a");
        assert_eq!(graph.nodes[1].id, "node-b");
    }

    #[test]
    fn legacy_confidence_fields_are_not_mapped_into_ir() {
        let source = r#"{
          "version": 1,
          "name": "Legacy finding",
          "mode": "defense",
          "provider": "aws",
          "nodes": [{
            "id": "finding",
            "kind": "triage_finding",
            "props": {"label": "Evidence", "confidence": "high", "confidence_ceiling": 0.9},
            "position": {"x": 0, "y": 0}
          }],
          "edges": []
        }"#;
        let topology: Topology = serde_json::from_str(source).unwrap();
        let graph = normalize(topology).unwrap();
        let serialized = serde_json::to_string(&graph).unwrap();
        assert!(!serialized.contains("confidence"));
    }
}
