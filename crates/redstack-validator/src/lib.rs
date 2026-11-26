#![forbid(unsafe_code)]

use std::{
    collections::{BTreeMap, BTreeSet},
    net::Ipv4Addr,
};

use redstack_ir::{EdgeKind, IrGraph, Mode, NodeKind, Scenario, TopologyNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: String,
    pub entity: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|item| item.severity == Severity::Error)
    }

    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|item| item.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics.len() - self.error_count()
    }
}

pub fn validate(graph: &IrGraph) -> ValidationReport {
    let mut diagnostics = Vec::new();
    let nodes = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect::<BTreeMap<_, _>>();

    for edge in &graph.edges {
        if !nodes.contains_key(edge.from.as_str()) {
            diagnostics.push(error(
                "E_EDGE_SOURCE",
                format!("edge:{}->{}", edge.from, edge.to),
                format!("source node '{}' does not exist", edge.from),
            ));
        }
        if !nodes.contains_key(edge.to.as_str()) {
            diagnostics.push(error(
                "E_EDGE_TARGET",
                format!("edge:{}->{}", edge.from, edge.to),
                format!("target node '{}' does not exist", edge.to),
            ));
        }
        validate_edge_semantics(
            edge.kind,
            nodes.get(edge.from.as_str()),
            nodes.get(edge.to.as_str()),
            &mut diagnostics,
        );
    }

    for node in &graph.nodes {
        validate_mode(graph.mode, node, &mut diagnostics);
        validate_node(graph, node, &mut diagnostics);
    }
    validate_cidr_overlaps(graph, &mut diagnostics);
    validate_greko_invariants(graph, &mut diagnostics);

    diagnostics.sort_by(|left, right| {
        severity_rank(left.severity)
            .cmp(&severity_rank(right.severity))
            .then_with(|| left.entity.cmp(&right.entity))
            .then_with(|| left.code.cmp(&right.code))
    });
    ValidationReport { diagnostics }
}

fn validate_greko_invariants(graph: &IrGraph, diagnostics: &mut Vec<Diagnostic>) {
    let nodes = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect::<BTreeMap<_, _>>();

    for node in &graph.nodes {
        if matches!(
            node.kind,
            NodeKind::VisionAnalytics | NodeKind::BehavioralAuth
        ) {
            if node.props.output_mode.as_deref() != Some("weak_feature") {
                diagnostics.push(error(
                    "E_WEAK_FEATURE_MODE",
                    node.id.clone(),
                    "vision and behavioral analysis must output weak_feature, never a verdict"
                        .into(),
                ));
            }
            if node.props.authority_role.as_deref() == Some("verdict") {
                diagnostics.push(error(
                    "E_WEAK_FEATURE_AUTHORITY",
                    node.id.clone(),
                    "weak-feature observers cannot hold verdict authority".into(),
                ));
            }
        }

        if node.kind == NodeKind::BackupVault {
            let tested = graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::RestoreTest
                    && edge.from == node.id
                    && nodes
                        .get(edge.to.as_str())
                        .is_some_and(|target| target.kind == NodeKind::RecoveryTestEnvironment)
            });
            if !tested {
                diagnostics.push(warning(
                    "W_BACKUP_UNTESTED",
                    node.id.clone(),
                    "backup has no restore_test edge to a recovery test environment".into(),
                ));
            }
        }

        if node.kind == NodeKind::EventStream && node.props.topics.is_empty() {
            diagnostics.push(warning(
                "W_EVENT_TOPICS",
                node.id.clone(),
                "event stream has no modeled topics".into(),
            ));
        }
        if node.kind == NodeKind::MessageBroker
            && node.props.plane.as_deref() == Some("event")
            && node.props.queues.is_empty()
        {
            diagnostics.push(warning(
                "W_EVENT_QUEUES",
                node.id.clone(),
                "event-plane message broker has no modeled queues".into(),
            ));
        }
        if node.kind == NodeKind::MasterState
            && node
                .props
                .canonical_state
                .as_deref()
                .is_none_or(str::is_empty)
        {
            diagnostics.push(error(
                "E_MASTER_STATE_CONTRACT",
                node.id.clone(),
                "master state requires a canonical_state contract reference".into(),
            ));
        }
        if node.kind == NodeKind::DriftEngine
            && !graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::ComparesAgainst
                    && edge.from == node.id
                    && nodes
                        .get(edge.to.as_str())
                        .is_some_and(|target| target.kind == NodeKind::MasterState)
            })
        {
            diagnostics.push(error(
                "E_DRIFT_AUTHORITY",
                node.id.clone(),
                "drift engine must compare against a modeled master-state authority".into(),
            ));
        }
    }

    for edge in &graph.edges {
        if edge.kind == EdgeKind::IrreversibleAction {
            if nodes.get(edge.from.as_str()).is_some_and(|node| {
                node.props.output_mode.as_deref() == Some("weak_feature")
                    || matches!(
                        node.kind,
                        NodeKind::VisionAnalytics | NodeKind::BehavioralAuth
                    )
            }) {
                diagnostics.push(error(
                    "E_WEAK_FEATURE_ACTION",
                    format!("edge:{}->{}", edge.from, edge.to),
                    "weak features cannot directly trigger irreversible actions".into(),
                ));
            }
            let human_authorized = graph.edges.iter().any(|authorization| {
                authorization.kind == EdgeKind::Authorizes
                    && authorization.to == edge.to
                    && nodes
                        .get(authorization.from.as_str())
                        .is_some_and(|node| node.kind == NodeKind::QaReview)
            });
            if !human_authorized {
                diagnostics.push(error(
                    "E_IRREVERSIBLE_AUTHORIZATION",
                    format!("edge:{}->{}", edge.from, edge.to),
                    "irreversible action requires an authorizes edge from QA review".into(),
                ));
            }
        }
    }

    validate_quorum(graph, &nodes, diagnostics);
    validate_control_plane_isolation(graph, diagnostics);
}

fn validate_quorum(
    graph: &IrGraph,
    nodes: &BTreeMap<&str, &TopologyNode>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut groups = BTreeMap::<&str, Vec<&TopologyNode>>::new();
    for node in graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::QuorumMember)
    {
        let Some(group) = node.props.quorum_group.as_deref() else {
            diagnostics.push(error(
                "E_QUORUM_GROUP",
                node.id.clone(),
                "quorum member requires quorum_group".into(),
            ));
            continue;
        };
        groups.entry(group).or_default().push(node);
        let peers = graph
            .edges
            .iter()
            .filter(|edge| {
                edge.kind == EdgeKind::QuorumMember && (edge.from == node.id || edge.to == node.id)
            })
            .count();
        if peers < 2 {
            diagnostics.push(error(
                "E_QUORUM_CONNECTIVITY",
                node.id.clone(),
                "three-member quorum nodes must connect to at least two peers".into(),
            ));
        }
        let fenced = graph.edges.iter().any(|edge| {
            edge.kind == EdgeKind::Fences
                && edge.to == node.id
                && nodes
                    .get(edge.from.as_str())
                    .is_some_and(|source| source.kind == NodeKind::FencingGateway)
        });
        if !fenced {
            diagnostics.push(error(
                "E_QUORUM_FENCING",
                node.id.clone(),
                "quorum member requires external fencing from a fencing gateway".into(),
            ));
        }
    }
    for (group, members) in groups {
        if members.len() < 3 {
            diagnostics.push(error(
                "E_QUORUM_SIZE",
                format!("quorum:{group}"),
                format!(
                    "quorum group has {} members; at least three are required",
                    members.len()
                ),
            ));
        } else if members.len() % 2 == 0 {
            diagnostics.push(warning(
                "W_QUORUM_EVEN",
                format!("quorum:{group}"),
                "quorum group has an even member count; use an odd count for useful fault tolerance"
                    .into(),
            ));
        }
    }
}

fn validate_control_plane_isolation(graph: &IrGraph, diagnostics: &mut Vec<Diagnostic>) {
    let control = graph
        .nodes
        .iter()
        .filter(|node| is_control_plane(node))
        .collect::<Vec<_>>();
    let business = graph
        .nodes
        .iter()
        .filter(|node| !is_control_plane(node))
        .collect::<Vec<_>>();
    for node in control {
        let Some(cidr) = node.props.cidr.as_deref() else {
            diagnostics.push(warning(
                "W_CONTROL_PLANE_SEGMENT",
                node.id.clone(),
                "identity/control-plane node has no dedicated CIDR recorded".into(),
            ));
            continue;
        };
        if business
            .iter()
            .any(|candidate| candidate.props.cidr.as_deref() == Some(cidr))
        {
            diagnostics.push(error(
                "E_CONTROL_PLANE_ISOLATION",
                node.id.clone(),
                format!("control-plane CIDR '{cidr}' is also used by a business-plane node"),
            ));
        }
        if node.props.trust_domain.as_deref().is_none_or(str::is_empty) {
            diagnostics.push(warning(
                "W_CONTROL_TRUST_DOMAIN",
                node.id.clone(),
                "control-plane node has no independent trust_domain recorded".into(),
            ));
        }
    }
}

fn is_control_plane(node: &TopologyNode) -> bool {
    node.props.plane.as_deref() == Some("identity_control")
        || matches!(
            node.kind,
            NodeKind::MasterState
                | NodeKind::DriftEngine
                | NodeKind::QaReview
                | NodeKind::QuorumMember
                | NodeKind::FencingGateway
                | NodeKind::Pki
        )
}

/// Validate referential integrity and contracts across the scenario and topology IR layers.
pub fn validate_scenario(graph: &IrGraph, scenario: &Scenario) -> ValidationReport {
    let mut diagnostics = Vec::new();
    let nodes = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect::<BTreeMap<_, _>>();
    if scenario.version != 1 {
        diagnostics.push(error(
            "E_SCENARIO_VERSION",
            scenario.id.clone(),
            format!("scenario version {} is not supported", scenario.version),
        ));
    }
    if scenario.id.trim().is_empty() {
        diagnostics.push(error(
            "E_SCENARIO_ID",
            "scenario".into(),
            "scenario id cannot be empty".into(),
        ));
    }
    let mut step_ids = BTreeSet::new();
    for step in &scenario.steps {
        let entity = format!("scenario:{}:step:{}", scenario.id, step.id);
        if step.id.trim().is_empty() || !step_ids.insert(step.id.as_str()) {
            diagnostics.push(error(
                "E_SCENARIO_STEP_ID",
                entity.clone(),
                "scenario step IDs must be non-empty and unique".into(),
            ));
        }
        if !step.technique.starts_with('T') {
            diagnostics.push(error(
                "E_SCENARIO_TECHNIQUE",
                entity.clone(),
                format!("'{}' is not an ATT&CK technique ID", step.technique),
            ));
        }
        if step.targets.is_empty() {
            diagnostics.push(error(
                "E_SCENARIO_TARGETS",
                entity.clone(),
                "scenario step must reference at least one topology target".into(),
            ));
        }
        for target in &step.targets {
            let Some(node) = nodes.get(target.as_str()) else {
                diagnostics.push(error(
                    "E_SCENARIO_TARGET_REF",
                    format!("{entity}:target:{target}"),
                    format!("target node '{target}' does not exist in the topology"),
                ));
                continue;
            };
            if !step.requires.node_kinds.is_empty()
                && !step.requires.node_kinds.contains(&node.kind)
            {
                diagnostics.push(error(
                    "E_SCENARIO_TARGET_KIND",
                    format!("{entity}:target:{target}"),
                    format!(
                        "target kind {:?} does not satisfy this step's node_kinds",
                        node.kind
                    ),
                ));
            }
        }
        for required in &step.requires.node_kinds {
            if !graph.nodes.iter().any(|node| node.kind == *required) {
                diagnostics.push(error(
                    "E_SCENARIO_REQUIRED_KIND",
                    entity.clone(),
                    format!("required node kind {required:?} is not present in the topology"),
                ));
            }
        }
        for path in &step.requires.network_paths {
            validate_scenario_path(graph, path, &entity, &nodes, &mut diagnostics);
        }
        if step.telemetry.is_empty() {
            diagnostics.push(warning(
                "W_SCENARIO_TELEMETRY",
                entity.clone(),
                "step has no expected telemetry and therefore no observable oracle".into(),
            ));
        }
        if step.detection.as_deref().is_none_or(str::is_empty) {
            diagnostics.push(warning(
                "W_SCENARIO_DETECTION",
                entity,
                "step has no detection artifact reference".into(),
            ));
        }
    }
    diagnostics.sort_by(|left, right| {
        severity_rank(left.severity)
            .cmp(&severity_rank(right.severity))
            .then_with(|| left.entity.cmp(&right.entity))
            .then_with(|| left.code.cmp(&right.code))
    });
    ValidationReport { diagnostics }
}

fn validate_scenario_path(
    graph: &IrGraph,
    path: &[String],
    entity: &str,
    nodes: &BTreeMap<&str, &TopologyNode>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if path.len() < 2 {
        diagnostics.push(error(
            "E_SCENARIO_PATH_LENGTH",
            entity.into(),
            "network path must contain at least two topology node IDs".into(),
        ));
        return;
    }
    for id in path {
        if !nodes.contains_key(id.as_str()) {
            diagnostics.push(error(
                "E_SCENARIO_PATH_REF",
                format!("{entity}:path:{id}"),
                format!("network path references missing node '{id}'"),
            ));
        }
    }
    for pair in path.windows(2) {
        if nodes.contains_key(pair[0].as_str())
            && nodes.contains_key(pair[1].as_str())
            && !graph.edges.iter().any(|edge| {
                (edge.from == pair[0] && edge.to == pair[1])
                    || (edge.from == pair[1] && edge.to == pair[0])
            })
        {
            diagnostics.push(error(
                "E_SCENARIO_PATH_EDGE",
                format!("{entity}:path:{}->{}", pair[0], pair[1]),
                "required path hop has no modeled topology edge".into(),
            ));
        }
    }
}

fn validate_mode(mode: Mode, node: &TopologyNode, diagnostics: &mut Vec<Diagnostic>) {
    if mode == Mode::Defense && node.kind.is_offense() {
        diagnostics.push(error(
            "E_MODE_KIND",
            node.id.clone(),
            format!("{:?} is not valid in defense mode", node.kind),
        ));
    }
    if mode == Mode::Offense && node.kind.is_defense() {
        diagnostics.push(error(
            "E_MODE_KIND",
            node.id.clone(),
            format!("{:?} is not valid in offense mode", node.kind),
        ));
    }
}

fn validate_node(graph: &IrGraph, node: &TopologyNode, diagnostics: &mut Vec<Diagnostic>) {
    if node
        .props
        .validation_status
        .as_deref()
        .is_some_and(|status| {
            !matches!(
                status,
                "needs_validation" | "in_review" | "validated" | "disputed"
            )
        })
    {
        diagnostics.push(error(
            "E_VALIDATION_STATUS",
            node.id.clone(),
            "validation_status must be needs_validation, in_review, validated, or disputed".into(),
        ));
    }
    if let Some(cidr) = &node.props.cidr {
        match parse_cidr(cidr) {
            Some((address, prefix)) => {
                let mask = prefix_mask(prefix);
                if address & mask != address {
                    diagnostics.push(warning(
                        "W_CIDR_BASE",
                        node.id.clone(),
                        format!("CIDR '{cidr}' has host bits set; use the network base address"),
                    ));
                }
                if let Some(count) = node.props.instance_count {
                    let addresses = 1_u64 << (32 - prefix);
                    let usable = if prefix <= 30 {
                        addresses.saturating_sub(2)
                    } else {
                        addresses
                    };
                    if u64::from(count) > usable {
                        diagnostics.push(error(
                            "E_CIDR_CAPACITY",
                            node.id.clone(),
                            format!(
                                "{count} instances exceed the approximately {usable} usable addresses in {cidr}"
                            ),
                        ));
                    }
                }
            }
            None => diagnostics.push(error(
                "E_CIDR_FORMAT",
                node.id.clone(),
                format!("'{cidr}' is not a valid IPv4 CIDR"),
            )),
        }
    }
    if matches!(
        node.kind,
        NodeKind::KubernetesCluster | NodeKind::KubernetesNamespace | NodeKind::KubernetesWorkload
    ) && !is_kubernetes_name(&node.id)
    {
        diagnostics.push(error(
            "E_K8S_NAME",
            node.id.clone(),
            "Kubernetes node IDs must be DNS labels using lowercase letters, digits, and hyphens"
                .into(),
        ));
    }
    match node.kind {
        NodeKind::Redirector => {
            if node.props.domain.as_deref().is_none_or(str::is_empty) {
                diagnostics.push(error(
                    "E_REDIRECTOR_DOMAIN",
                    node.id.clone(),
                    "redirector requires a domain for planning validation".into(),
                ));
            }
            diagnostics.push(warning(
                "W_PLANNING_ONLY",
                node.id.clone(),
                "redirector emission is disabled; this node is planning-only".into(),
            ));
        }
        NodeKind::Teamserver => diagnostics.push(warning(
            "W_PLANNING_ONLY",
            node.id.clone(),
            "teamserver emission is disabled; this node is planning-only".into(),
        )),
        NodeKind::Jumpbox => {
            let access_mode = node.props.access_mode.as_deref().unwrap_or("public");
            if matches!(access_mode, "wireguard" | "openvpn") && node.props.operators.is_empty() {
                diagnostics.push(error(
                    "E_VPN_OPERATORS",
                    node.id.clone(),
                    format!("{access_mode} access requires at least one operator handle"),
                ));
            }
            if access_mode == "public" {
                diagnostics.push(warning(
                    "W_PUBLIC_ACCESS",
                    node.id.clone(),
                    "public access is not a safe default; prefer an authorized VPN boundary".into(),
                ));
            }
        }
        NodeKind::DomainController => {
            let joined = graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::DomainJoin && (edge.from == node.id || edge.to == node.id)
            });
            if !joined {
                diagnostics.push(warning(
                    "W_EMPTY_DOMAIN",
                    node.id.clone(),
                    "domain controller has no domain-joined member or workstation".into(),
                ));
            }
        }
        NodeKind::KubernetesCluster => {
            let has_namespace = graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::Contains
                    && edge.from == node.id
                    && graph.nodes.iter().any(|candidate| {
                        candidate.id == edge.to && candidate.kind == NodeKind::KubernetesNamespace
                    })
            });
            if !has_namespace {
                diagnostics.push(warning(
                    "W_EMPTY_CLUSTER",
                    node.id.clone(),
                    "Kubernetes cluster has no contained namespace".into(),
                ));
            }
        }
        NodeKind::KubernetesNamespace => {
            let attached = graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::Contains
                    && edge.to == node.id
                    && graph.nodes.iter().any(|candidate| {
                        candidate.id == edge.from && candidate.kind == NodeKind::KubernetesCluster
                    })
            });
            if !attached {
                diagnostics.push(error(
                    "E_NAMESPACE_CLUSTER",
                    node.id.clone(),
                    "Kubernetes namespace must be contained by a cluster".into(),
                ));
            }
        }
        NodeKind::KubernetesWorkload => {
            let attached = graph.edges.iter().any(|edge| {
                edge.kind == EdgeKind::Contains
                    && edge.to == node.id
                    && graph.nodes.iter().any(|candidate| {
                        candidate.id == edge.from && candidate.kind == NodeKind::KubernetesNamespace
                    })
            });
            if !attached {
                diagnostics.push(error(
                    "E_WORKLOAD_NAMESPACE",
                    node.id.clone(),
                    "Kubernetes workload must be contained by a namespace".into(),
                ));
            }
        }
        _ => {}
    }
}

fn validate_cidr_overlaps(graph: &IrGraph, diagnostics: &mut Vec<Diagnostic>) {
    let blocks = graph
        .nodes
        .iter()
        .filter_map(|node| {
            let cidr = node.props.cidr.as_deref()?;
            let (address, prefix) = parse_cidr(cidr)?;
            let start = address & prefix_mask(prefix);
            let end = start | !prefix_mask(prefix);
            Some((node.id.as_str(), cidr, start, end))
        })
        .collect::<Vec<_>>();
    for (index, left) in blocks.iter().enumerate() {
        for right in blocks.iter().skip(index + 1) {
            if left.2 <= right.3 && right.2 <= left.3 {
                diagnostics.push(warning(
                    "W_CIDR_OVERLAP",
                    format!("{}:{}", left.0, right.0),
                    format!("modeled CIDRs '{}' and '{}' overlap", left.1, right.1),
                ));
            }
        }
    }
}

fn parse_cidr(value: &str) -> Option<(u32, u8)> {
    let (address, prefix) = value.trim().split_once('/')?;
    let address = address.parse::<Ipv4Addr>().ok()?;
    let prefix = prefix.parse::<u8>().ok()?;
    (prefix <= 32).then_some((u32::from(address), prefix))
}

fn prefix_mask(prefix: u8) -> u32 {
    if prefix == 0 {
        0
    } else {
        u32::MAX << (32 - prefix)
    }
}

fn is_kubernetes_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && value
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
}

fn validate_edge_semantics(
    kind: EdgeKind,
    from: Option<&&TopologyNode>,
    to: Option<&&TopologyNode>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (Some(from), Some(to)) = (from, to) else {
        return;
    };
    match kind {
        EdgeKind::ParentChildTrust | EdgeKind::CrossForestTrust => {
            if from.kind != NodeKind::DomainController || to.kind != NodeKind::DomainController {
                diagnostics.push(error(
                    "E_TRUST_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "trust edges must connect two domain controllers".into(),
                ));
            }
        }
        EdgeKind::DomainJoin => {
            let kinds = BTreeSet::from([from.kind, to.kind]);
            if !kinds.contains(&NodeKind::DomainController)
                || !(kinds.contains(&NodeKind::MemberServer)
                    || kinds.contains(&NodeKind::Workstation))
            {
                diagnostics.push(error(
                    "E_DOMAIN_JOIN",
                    format!("edge:{}->{}", from.id, to.id),
                    "domain_join must connect a domain controller to a member or workstation"
                        .into(),
                ));
            }
        }
        EdgeKind::Contains => {
            let valid = matches!(
                (from.kind, to.kind),
                (NodeKind::KubernetesCluster, NodeKind::KubernetesNamespace)
                    | (NodeKind::KubernetesNamespace, NodeKind::KubernetesWorkload)
            );
            if !valid {
                diagnostics.push(error(
                    "E_CONTAINS_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "contains must connect cluster → namespace or namespace → workload".into(),
                ));
            }
        }
        EdgeKind::Subscribes => {
            if !matches!(
                from.kind,
                NodeKind::VisionAnalytics | NodeKind::BehavioralAuth | NodeKind::EventConsumer
            ) || to.kind != NodeKind::EventStream
            {
                diagnostics.push(error(
                    "E_SUBSCRIPTION_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "subscribes must connect an observer or consumer to an event stream".into(),
                ));
            }
        }
        EdgeKind::QuorumMember => {
            if from.kind != NodeKind::QuorumMember || to.kind != NodeKind::QuorumMember {
                diagnostics.push(error(
                    "E_QUORUM_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "quorum_member edges must connect two quorum members".into(),
                ));
            }
        }
        EdgeKind::Fences => {
            if from.kind != NodeKind::FencingGateway || to.kind != NodeKind::QuorumMember {
                diagnostics.push(error(
                    "E_FENCING_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "fences must connect an external fencing gateway to a quorum member".into(),
                ));
            }
        }
        EdgeKind::RestoreTest => {
            if from.kind != NodeKind::BackupVault || to.kind != NodeKind::RecoveryTestEnvironment {
                diagnostics.push(error(
                    "E_RESTORE_TEST_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "restore_test must connect a backup vault to a recovery test environment"
                        .into(),
                ));
            }
        }
        EdgeKind::ComparesAgainst => {
            if from.kind != NodeKind::DriftEngine || to.kind != NodeKind::MasterState {
                diagnostics.push(error(
                    "E_DRIFT_COMPARISON_ENDPOINT",
                    format!("edge:{}->{}", from.id, to.id),
                    "compares_against must connect a drift engine to master state".into(),
                ));
            }
        }
        EdgeKind::Authorizes if from.kind != NodeKind::QaReview => diagnostics.push(error(
            "E_AUTHORIZATION_ENDPOINT",
            format!("edge:{}->{}", from.id, to.id),
            "authorizes edges must originate at a QA review boundary".into(),
        )),
        _ => {}
    }
}

fn error(code: &'static str, entity: String, message: String) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        code: code.into(),
        entity,
        message,
    }
}

fn warning(code: &'static str, entity: String, message: String) -> Diagnostic {
    Diagnostic {
        severity: Severity::Warning,
        code: code.into(),
        entity,
        message,
    }
}

fn severity_rank(severity: Severity) -> u8 {
    match severity {
        Severity::Error => 0,
        Severity::Warning => 1,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use redstack_ir::{
        CanvasPoint, KillChainStage, NodeProps, Provider, Scenario, ScenarioRequirements,
        ScenarioStep, TopologyEdge,
    };

    use super::*;

    #[test]
    fn catches_missing_edges_and_empty_domain() {
        let graph = IrGraph {
            version: 1,
            name: "test".into(),
            mode: Mode::Offense,
            provider: Provider::Aws,
            nodes: vec![TopologyNode {
                id: "redirector-1".into(),
                kind: NodeKind::Redirector,
                props: NodeProps::default(),
                position: CanvasPoint::default(),
                provider_overrides: BTreeMap::new(),
            }],
            edges: vec![TopologyEdge {
                from: "missing".into(),
                to: "redirector-1".into(),
                kind: EdgeKind::Manages,
            }],
            metadata: BTreeMap::new(),
        };
        let report = validate(&graph);
        assert!(report.has_errors());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|item| item.code == "E_REDIRECTOR_DOMAIN")
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|item| item.code == "E_EDGE_SOURCE")
        );
    }

    #[test]
    fn scenario_validation_binds_errors_to_step_and_target() {
        let graph = IrGraph {
            version: 1,
            name: "test".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: vec![TopologyNode {
                id: "workstation-1".into(),
                kind: NodeKind::Workstation,
                props: NodeProps::default(),
                position: CanvasPoint::default(),
                provider_overrides: BTreeMap::new(),
            }],
            edges: Vec::new(),
            metadata: BTreeMap::new(),
        };
        let scenario = Scenario {
            version: 1,
            id: "identity-review".into(),
            name: "Identity review".into(),
            target_range: "test".into(),
            steps: vec![ScenarioStep {
                id: "directory-step".into(),
                stage: KillChainStage::Recon,
                technique: "T1087.002".into(),
                targets: vec!["missing-dc".into()],
                action: None,
                requires: ScenarioRequirements {
                    node_kinds: vec![NodeKind::DomainController],
                    network_paths: vec![vec!["workstation-1".into(), "missing-dc".into()]],
                    capabilities: Vec::new(),
                },
                telemetry: Vec::new(),
                detection: None,
                notes: None,
            }],
            metadata: BTreeMap::new(),
        };
        let report = validate_scenario(&graph, &scenario);
        assert!(report.has_errors());
        assert!(report.diagnostics.iter().any(|item| {
            item.code == "E_SCENARIO_TARGET_REF" && item.entity.contains("directory-step")
        }));
        assert!(
            report
                .diagnostics
                .iter()
                .any(|item| item.code == "E_SCENARIO_REQUIRED_KIND")
        );
    }

    #[test]
    fn weak_feature_cannot_directly_trigger_irreversible_action() {
        let graph = IrGraph {
            version: 1,
            name: "weak-feature-guardrail".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: vec![
                TopologyNode {
                    id: "vision-1".into(),
                    kind: NodeKind::VisionAnalytics,
                    props: NodeProps {
                        output_mode: Some("weak_feature".into()),
                        ..NodeProps::default()
                    },
                    position: CanvasPoint::default(),
                    provider_overrides: BTreeMap::new(),
                },
                TopologyNode {
                    id: "account-control".into(),
                    kind: NodeKind::FinancialSettlement,
                    props: NodeProps::default(),
                    position: CanvasPoint::default(),
                    provider_overrides: BTreeMap::new(),
                },
            ],
            edges: vec![TopologyEdge {
                from: "vision-1".into(),
                to: "account-control".into(),
                kind: EdgeKind::IrreversibleAction,
            }],
            metadata: BTreeMap::new(),
        };

        let report = validate(&graph);
        assert!(report.has_errors());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|item| item.code == "E_WEAK_FEATURE_ACTION")
        );
    }

    #[test]
    fn backup_without_restore_test_is_visible() {
        let graph = IrGraph {
            version: 1,
            name: "restore-proof".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: vec![TopologyNode {
                id: "backup-vault".into(),
                kind: NodeKind::BackupVault,
                props: NodeProps::default(),
                position: CanvasPoint::default(),
                provider_overrides: BTreeMap::new(),
            }],
            edges: Vec::new(),
            metadata: BTreeMap::new(),
        };

        let report = validate(&graph);
        assert!(!report.has_errors());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|item| item.code == "W_BACKUP_UNTESTED")
        );
    }
}
