#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use redstack_ir::{IrGraph, Mode, NodeKind, Provider, TopologyNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoundResource {
    pub logical_id: String,
    pub resource_type: String,
    pub enabled: bool,
    pub attributes: BTreeMap<String, String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoundGraph {
    pub provider: Provider,
    pub resources: Vec<BoundResource>,
}

pub trait ProviderAdapter: Send + Sync {
    fn provider(&self) -> Provider;
    fn compute_type(&self) -> &'static str;
    fn network_type(&self) -> &'static str;
    fn kubernetes_cluster_type(&self) -> &'static str;
    fn bind(&self, graph: &IrGraph) -> BoundGraph {
        let mut resources = graph
            .nodes
            .iter()
            .map(|node| self.bind_node(graph.mode, node))
            .collect::<Vec<_>>();
        resources.sort_by(|left, right| left.logical_id.cmp(&right.logical_id));
        BoundGraph {
            provider: self.provider(),
            resources,
        }
    }

    fn bind_node(&self, mode: Mode, node: &TopologyNode) -> BoundResource {
        let mut attributes = BTreeMap::new();
        attributes.insert("node_kind".into(), format!("{:?}", node.kind));
        attributes.insert(
            "display_name".into(),
            node.props.label.clone().unwrap_or_else(|| node.id.clone()),
        );
        if let Some(role) = &node.props.role {
            attributes.insert("role".into(), role.clone());
        }

        let planning_only = mode == Mode::Offense
            && matches!(node.kind, NodeKind::Redirector | NodeKind::Teamserver);
        let recon_only = matches!(
            node.kind,
            NodeKind::InternetEndpoint
                | NodeKind::NatGateway
                | NodeKind::Dmz
                | NodeKind::Firewall
                | NodeKind::SecurityFabric
                | NodeKind::NetworkFabric
                | NodeKind::Site
                | NodeKind::LoadBalancer
                | NodeKind::Dns
                | NodeKind::Waf
                | NodeKind::VpnGateway
                | NodeKind::ApiGateway
                | NodeKind::Application
                | NodeKind::MessageBroker
                | NodeKind::Database
                | NodeKind::Cache
                | NodeKind::ObjectStorage
                | NodeKind::StorageArray
                | NodeKind::IdentityProvider
                | NodeKind::SecretsVault
                | NodeKind::Siem
                | NodeKind::Edr
                | NodeKind::OntologyPlatform
                | NodeKind::DataLake
                | NodeKind::PhysicalEventSource
                | NodeKind::DeviceController
                | NodeKind::MqttGateway
                | NodeKind::EventStream
                | NodeKind::EventConsumer
                | NodeKind::FinancialSettlement
                | NodeKind::VisionAnalytics
                | NodeKind::BehavioralAuth
                | NodeKind::MasterState
                | NodeKind::DriftEngine
                | NodeKind::QaReview
                | NodeKind::QuorumMember
                | NodeKind::FencingGateway
                | NodeKind::Pki
                | NodeKind::BackupVault
                | NodeKind::RecoveryTestEnvironment
                | NodeKind::ContainerRegistry
                | NodeKind::TriageFinding
        );
        let (resource_type, note) = if planning_only {
            (
                "redstack_planning_placeholder".into(),
                Some("Operational emission intentionally disabled".into()),
            )
        } else if recon_only {
            (
                "redstack_recon_annotation".into(),
                Some("Offline topology notebook element; operational emission disabled".into()),
            )
        } else if node.kind == NodeKind::Network {
            (self.network_type().into(), None)
        } else if node.kind == NodeKind::KubernetesCluster {
            (self.kubernetes_cluster_type().into(), None)
        } else if node.kind == NodeKind::KubernetesNamespace {
            ("kubernetes_namespace_v1".into(), None)
        } else if node.kind == NodeKind::KubernetesWorkload {
            ("kubernetes_deployment_v1".into(), None)
        } else {
            (self.compute_type().into(), None)
        };

        BoundResource {
            logical_id: sanitize(&node.id),
            resource_type,
            enabled: !planning_only && !recon_only,
            attributes,
            note,
        }
    }
}

pub struct AwsAdapter;
pub struct GcpAdapter;
pub struct AzureAdapter;

impl ProviderAdapter for AwsAdapter {
    fn provider(&self) -> Provider {
        Provider::Aws
    }
    fn compute_type(&self) -> &'static str {
        "aws_instance"
    }
    fn network_type(&self) -> &'static str {
        "aws_vpc"
    }
    fn kubernetes_cluster_type(&self) -> &'static str {
        "aws_eks_cluster"
    }
}

impl ProviderAdapter for GcpAdapter {
    fn provider(&self) -> Provider {
        Provider::Gcp
    }
    fn compute_type(&self) -> &'static str {
        "google_compute_instance"
    }
    fn network_type(&self) -> &'static str {
        "google_compute_network"
    }
    fn kubernetes_cluster_type(&self) -> &'static str {
        "google_container_cluster"
    }
}

impl ProviderAdapter for AzureAdapter {
    fn provider(&self) -> Provider {
        Provider::Azure
    }
    fn compute_type(&self) -> &'static str {
        "azurerm_linux_virtual_machine"
    }
    fn network_type(&self) -> &'static str {
        "azurerm_virtual_network"
    }
    fn kubernetes_cluster_type(&self) -> &'static str {
        "azurerm_kubernetes_cluster"
    }
}

pub fn adapter(provider: Provider) -> Box<dyn ProviderAdapter> {
    match provider {
        Provider::Aws => Box::new(AwsAdapter),
        Provider::Gcp => Box::new(GcpAdapter),
        Provider::Azure => Box::new(AzureAdapter),
    }
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use redstack_ir::{CanvasPoint, NodeProps, TopologyNode};

    use super::*;

    #[test]
    fn teamserver_is_never_emitted_operationally() {
        let graph = IrGraph {
            version: 1,
            name: "plan".into(),
            mode: Mode::Offense,
            provider: Provider::Aws,
            nodes: vec![TopologyNode {
                id: "teamserver-1".into(),
                kind: NodeKind::Teamserver,
                props: NodeProps::default(),
                position: CanvasPoint::default(),
                provider_overrides: BTreeMap::new(),
            }],
            edges: Vec::new(),
            metadata: BTreeMap::new(),
        };
        let bound = adapter(Provider::Aws).bind(&graph);
        assert!(!bound.resources[0].enabled);
    }
}
