#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use redstack_ir::{EdgeKind, IrGraph, NodeKind, TopologyNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReconSeverity {
    Critical,
    High,
    Medium,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReconFinding {
    pub id: String,
    pub severity: ReconSeverity,
    pub node_id: String,
    pub title: String,
    pub evidence: String,
    pub hypothesis: String,
    pub defensive_action: String,
    pub mitre_techniques: Vec<String>,
    pub kill_chain_phase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReconPath {
    pub nodes: Vec<String>,
    pub destination: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReconReport {
    pub scope: String,
    pub analyzed_nodes: usize,
    pub cidr_blocks: usize,
    pub modeled_instances: u64,
    pub paths: Vec<ReconPath>,
    pub findings: Vec<ReconFinding>,
}

pub fn analyze(graph: &IrGraph) -> ReconReport {
    let adjacency = adjacency(graph);
    let starts = graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::InternetEndpoint)
        .map(|node| node.id.as_str())
        .collect::<Vec<_>>();
    let mut paths = Vec::new();
    let mut reachable = BTreeSet::new();
    for start in starts {
        walk(start, &adjacency, &mut reachable, &mut paths, graph);
    }

    let mut findings = Vec::new();
    for node in &graph.nodes {
        let modeled_public = matches!(node.props.exposure.as_deref(), Some("internet" | "public"));
        let internet_reachable = modeled_public || reachable.contains(&node.id);
        if matches!(node.kind, NodeKind::Database | NodeKind::MessageBroker) && internet_reachable {
            findings.push(finding("RSP-RECON-001", ReconSeverity::Critical, node,
                "Data service appears internet-reachable",
                format!("The modeled path reaches {} ({:?}).", node.id, node.kind),
                "This is an exposure hypothesis, not a confirmed vulnerability. Validate segmentation, authentication, and management-plane reachability.",
                "Confirm the route with the asset owner; restrict ingress to approved application tiers and separate management interfaces.",
                &["T1590.004", "T1595.001"]));
        }
        if matches!(node.kind, NodeKind::Database | NodeKind::MessageBroker)
            && node.props.ports.is_empty()
        {
            findings.push(finding("RSP-RECON-002", ReconSeverity::Medium, node,
                "Service inventory is incomplete", "No modeled listening ports are recorded.".into(),
                "The missing evidence prevents reliable exposure triage.",
                "Record approved service and management ports from configuration evidence or the CMDB.", &["T1590.004"]));
        }
        if node.kind == NodeKind::TriageFinding
            && node.props.notes.as_deref().is_none_or(str::is_empty)
        {
            findings.push(finding(
                "RSP-RECON-003",
                ReconSeverity::Info,
                node,
                "Finding needs evidence",
                "The notebook finding has no evidence note.".into(),
                "An unsupported hypothesis should not be treated as a confirmed issue.",
                "Add source, timestamp, owner, observation, and validation status before escalation.",
                &["T1590"],
            ));
        }
    }
    findings.sort_by(|a, b| a.node_id.cmp(&b.node_id).then(a.id.cmp(&b.id)));
    paths.sort_by(|a, b| a.nodes.cmp(&b.nodes));
    ReconReport {
        scope: "offline_topology_only".into(),
        analyzed_nodes: graph.nodes.len(),
        cidr_blocks: graph
            .nodes
            .iter()
            .filter(|node| node.props.cidr.is_some())
            .count(),
        modeled_instances: graph
            .nodes
            .iter()
            .map(|node| u64::from(node.props.instance_count.unwrap_or(1)))
            .sum(),
        paths,
        findings,
    }
}

fn adjacency(graph: &IrGraph) -> BTreeMap<&str, Vec<&str>> {
    let mut result = BTreeMap::<&str, Vec<&str>>::new();
    for edge in &graph.edges {
        if matches!(
            edge.kind,
            EdgeKind::RoutesTo
                | EdgeKind::NetworkReachability
                | EdgeKind::DependsOn
                | EdgeKind::PotentialPath
                | EdgeKind::MapsTo
        ) {
            result.entry(&edge.from).or_default().push(&edge.to);
        }
    }
    for targets in result.values_mut() {
        targets.sort_unstable();
        targets.dedup();
    }
    result
}

fn walk<'a>(
    start: &'a str,
    adjacency: &BTreeMap<&'a str, Vec<&'a str>>,
    reachable: &mut BTreeSet<String>,
    paths: &mut Vec<ReconPath>,
    graph: &IrGraph,
) {
    let mut queue = VecDeque::from([(start, vec![start.to_owned()])]);
    let mut visited = BTreeSet::from([start]);
    while let Some((current, path)) = queue.pop_front() {
        for next in adjacency.get(current).into_iter().flatten() {
            if !visited.insert(*next) {
                continue;
            }
            reachable.insert((*next).to_owned());
            let mut next_path = path.clone();
            next_path.push((*next).to_owned());
            if graph.nodes.iter().any(|node| {
                node.id == **next
                    && matches!(node.kind, NodeKind::Database | NodeKind::MessageBroker)
            }) {
                paths.push(ReconPath {
                    nodes: next_path.clone(),
                    destination: (*next).to_owned(),
                });
            }
            queue.push_back((next, next_path));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn finding(
    id: &str,
    severity: ReconSeverity,
    node: &TopologyNode,
    title: &str,
    evidence: String,
    hypothesis: &str,
    defensive_action: &str,
    techniques: &[&str],
) -> ReconFinding {
    ReconFinding {
        id: id.into(),
        severity,
        node_id: node.id.clone(),
        title: title.into(),
        evidence,
        hypothesis: hypothesis.into(),
        defensive_action: defensive_action.into(),
        mitre_techniques: techniques.iter().map(|item| (*item).into()).collect(),
        kill_chain_phase: "reconnaissance".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use redstack_ir::{CanvasPoint, Mode, NodeProps, Provider, TopologyEdge};
    use std::collections::BTreeMap;

    #[test]
    fn finds_modeled_public_broker_path_without_network_io() {
        let node = |id: &str, kind| TopologyNode {
            id: id.into(),
            kind,
            props: NodeProps::default(),
            position: CanvasPoint::default(),
            provider_overrides: BTreeMap::new(),
        };
        let graph = IrGraph {
            version: 1,
            name: "model".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: vec![
                node("internet", NodeKind::InternetEndpoint),
                node("rabbit", NodeKind::MessageBroker),
            ],
            edges: vec![TopologyEdge {
                from: "internet".into(),
                to: "rabbit".into(),
                kind: EdgeKind::RoutesTo,
            }],
            metadata: BTreeMap::new(),
        };
        let report = analyze(&graph);
        assert_eq!(report.scope, "offline_topology_only");
        assert_eq!(report.paths.len(), 1);
        assert!(
            report
                .findings
                .iter()
                .any(|item| item.id == "RSP-RECON-001")
        );
    }
}
