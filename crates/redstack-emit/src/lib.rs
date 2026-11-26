#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use redstack_ir::{EdgeKind, IrGraph, KillChainStage, Mode, NodeKind, Provider, Scenario};
use redstack_provider::{BoundGraph, BoundResource};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: String,
    pub content: String,
}

pub fn emit(graph: &IrGraph, bound: &BoundGraph) -> Vec<GeneratedFile> {
    let mut files = vec![
        file("terraform/providers.tf", terraform_provider(bound.provider)),
        file("terraform/main.tf", terraform_main(bound)),
        file("terraform/variables.tf", terraform_variables()),
        file("terraform/outputs.tf", terraform_outputs(bound)),
        file("ansible/inventory/hosts.yml", ansible_inventory(bound)),
        file("ansible/playbooks/configure.yml", ansible_playbook(graph)),
        file("salt/top.sls", salt_top(bound)),
        file("salt/templates/node.jinja", salt_template()),
        file(briefing_name(graph.mode), briefing(graph, bound)),
        file("MANIFEST.md", manifest(graph, bound)),
    ];
    if graph.nodes.iter().any(|node| {
        matches!(
            node.kind,
            NodeKind::KubernetesCluster
                | NodeKind::KubernetesNamespace
                | NodeKind::KubernetesWorkload
        )
    }) {
        files.push(file(
            "kubernetes/lab-resources.yaml",
            kubernetes_manifest(graph),
        ));
    }
    if graph.nodes.iter().any(|node| {
        matches!(
            node.kind,
            NodeKind::MasterState
                | NodeKind::DriftEngine
                | NodeKind::QuorumMember
                | NodeKind::VisionAnalytics
                | NodeKind::BehavioralAuth
        )
    }) {
        files.push(file("greko/FEDERATION.md", greko_federation(graph)));
        files.push(file(
            "greko/master-state-contract.json",
            greko_master_contract(graph),
        ));
        files.push(file(
            "greko/RECOVERY-CONTRACT.md",
            greko_recovery_contract(graph),
        ));
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    files
}

fn greko_federation(graph: &IrGraph) -> String {
    let planes = [
        ("Service", "service"),
        ("Event", "event"),
        ("Storage", "storage"),
        ("Recovery", "recovery"),
        ("Identity & Control", "identity_control"),
    ];
    let mut output = format!(
        "# GREKO Federation · {}\n\nThis is a compiled architecture contract, not an autonomous AI or deployment plan.\n",
        graph.name
    );
    for (label, key) in planes {
        output.push_str(&format!("\n## {label} Plane\n\n"));
        let members = graph
            .nodes
            .iter()
            .filter(|node| node.props.plane.as_deref() == Some(key))
            .collect::<Vec<_>>();
        if members.is_empty() {
            output.push_str("- No modeled members.\n");
        } else {
            for node in members {
                output.push_str(&format!(
                    "- `{}` · `{:?}` · {}\n",
                    node.id,
                    node.kind,
                    node.props.label.as_deref().unwrap_or("unlabeled component")
                ));
            }
        }
    }
    output.push_str("\n## Directed contracts\n\n");
    for edge in &graph.edges {
        if matches!(
            edge.kind,
            EdgeKind::Telemetry
                | EdgeKind::Mqtt
                | EdgeKind::Amqp
                | EdgeKind::Bridge
                | EdgeKind::Consume
                | EdgeKind::Transaction
                | EdgeKind::Subscribes
                | EdgeKind::QuorumMember
                | EdgeKind::Fences
                | EdgeKind::OffsiteBackup
                | EdgeKind::RestoreTest
                | EdgeKind::Authorizes
                | EdgeKind::ComparesAgainst
        ) {
            output.push_str(&format!(
                "- `{}` → `{}` (`{:?}`)\n",
                edge.from, edge.to, edge.kind
            ));
        }
    }
    output
}

fn greko_master_contract(graph: &IrGraph) -> String {
    let authorities = graph
        .nodes
        .iter()
        .filter(|node| {
            matches!(
                node.kind,
                NodeKind::MasterState
                    | NodeKind::DriftEngine
                    | NodeKind::QaReview
                    | NodeKind::FencingGateway
                    | NodeKind::Pki
            )
        })
        .map(|node| {
            serde_json::json!({
                "id": node.id,
                "kind": node.kind,
                "authority_role": node.props.authority_role,
                "canonical_state": node.props.canonical_state,
                "trust_domain": node.props.trust_domain,
                "review_only": true
            })
        })
        .collect::<Vec<_>>();
    let output = serde_json::json!({
        "topology": graph.name,
        "canonical_authorities": authorities,
        "live_comparison_performed": false,
        "fencing_performed": false
    });
    format!(
        "{}\n",
        serde_json::to_string_pretty(&output).expect("GREKO contract is serializable")
    )
}

fn greko_recovery_contract(graph: &IrGraph) -> String {
    let backups = graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::BackupVault)
        .collect::<Vec<_>>();
    let mut output = String::from(
        "# GREKO Recovery Contract\n\nNo backup, restore, fencing, or infrastructure action was executed.\n\n",
    );
    for backup in backups {
        let tests = graph
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::RestoreTest && edge.from == backup.id)
            .map(|edge| edge.to.as_str())
            .collect::<Vec<_>>();
        output.push_str(&format!(
            "- Backup `{}` · restore-test targets: `{}`\n",
            backup.id,
            if tests.is_empty() {
                "none".into()
            } else {
                tests.join("`, `")
            }
        ));
    }
    output
}

/// Emit reviewable purple-team contracts. No runner or live verification is executed.
pub fn emit_scenario(graph: &IrGraph, scenario: &Scenario) -> Vec<GeneratedFile> {
    let techniques = scenario
        .steps
        .iter()
        .map(|step| serde_json::json!({ "techniqueID": step.technique, "score": 1, "color": "#f4c95d", "comment": "Modeled by a review-only redStackPro scenario" }))
        .collect::<Vec<_>>();
    let navigator = serde_json::to_string_pretty(&serde_json::json!({
        "name": scenario.name,
        "description": format!("redStackPro scenario {} for {}", scenario.id, graph.name),
        "domain": "enterprise-attack",
        "versions": { "navigator": "5.1", "layer": "4.5" },
        "gradient": { "colors": ["#f4c95d", "#f4c95d"], "minValue": 0, "maxValue": 1 },
        "legendItems": [{ "label": "Modeled tabletop coverage", "color": "#f4c95d" }],
        "techniques": techniques,
    }))
    .expect("ATT&CK Navigator layer is serializable");

    let mut files = vec![
        file("attack-navigator.json", format!("{navigator}\n")),
        file("PURPLE-BRIEFING.md", scenario_briefing(graph, scenario)),
        file(
            "ansible/playbooks/scenario.yml",
            scenario_playbook(scenario),
        ),
        file("CYBER-KILL-CHAIN-FLOW.md", kill_chain_flow(graph, scenario)),
    ];
    for step in &scenario.steps {
        files.push(file(
            format!("detections/sigma/{}.yml", safe_name(&step.id)),
            detection_contract(&scenario.id, step),
        ));
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    files
}

fn kill_chain_flow(graph: &IrGraph, scenario: &Scenario) -> String {
    let mut steps = scenario.steps.iter().enumerate().collect::<Vec<_>>();
    steps.sort_by(|(left_index, left), (right_index, right)| {
        kill_chain_rank(left.stage)
            .cmp(&kill_chain_rank(right.stage))
            .then_with(|| left_index.cmp(right_index))
    });
    let mut output = format!(
        "# Cyber Kill Chain Flow · {}\n\nTarget range: `{}`  \nScenario: `{}`  \nExecution: **review-only; no actions performed**\n\n",
        scenario.name, graph.name, scenario.id
    );
    for (sequence, (_, step)) in steps.iter().enumerate() {
        output.push_str(&format!(
            "## Step {} — {}\n\n- ATT&CK: `{}`\n- Scenario step: `{}`\n- Targets: `{}`\n- Expected telemetry: {}\n- Detection contract: `{}`\n- Runner: `{}` (metadata only)\n\n{}\n\n",
            sequence + 1,
            kill_chain_label(step.stage),
            step.technique,
            step.id,
            step.targets.join("`, `"),
            if step.telemetry.is_empty() {
                "not specified".into()
            } else {
                step.telemetry.join(", ")
            },
            step.detection.as_deref().unwrap_or("not specified"),
            step.action
                .as_ref()
                .map(|action| action.runner.as_str())
                .unwrap_or("tabletop"),
            step.notes.as_deref().unwrap_or("No additional notes.")
        ));
    }
    output.push_str("## Defensive closure\n\nReview the ordered flow against the generated detection contracts, capability-resolution notices, human-authorization boundaries, and recovery evidence. Success is determined by reviewed evidence—not by RedStackPro executing a technique.\n");
    output
}

fn kill_chain_rank(stage: KillChainStage) -> u8 {
    match stage {
        KillChainStage::Recon => 0,
        KillChainStage::Weaponization => 1,
        KillChainStage::Delivery => 2,
        KillChainStage::Exploitation => 3,
        KillChainStage::Installation => 4,
        KillChainStage::CommandAndControl => 5,
        KillChainStage::ActionsOnObjectives => 6,
        KillChainStage::Detection => 7,
        KillChainStage::Containment => 8,
        KillChainStage::HumanReview => 9,
        KillChainStage::Recovery => 10,
    }
}

fn kill_chain_label(stage: KillChainStage) -> &'static str {
    match stage {
        KillChainStage::Recon => "Reconnaissance",
        KillChainStage::Weaponization => "Weaponization",
        KillChainStage::Delivery => "Delivery",
        KillChainStage::Exploitation => "Exploitation",
        KillChainStage::Installation => "Installation",
        KillChainStage::CommandAndControl => "Command and Control",
        KillChainStage::ActionsOnObjectives => "Actions on Objectives",
        KillChainStage::Detection => "Detection",
        KillChainStage::Containment => "Containment",
        KillChainStage::HumanReview => "Human Review",
        KillChainStage::Recovery => "Recovery",
    }
}

fn scenario_playbook(scenario: &Scenario) -> String {
    let mut output = String::from(
        "---\n# Review-only scenario plan. This playbook never invokes attack runners.\n- name: Review purple-team scenario contract\n  hosts: localhost\n  connection: local\n  gather_facts: false\n  tasks:\n",
    );
    for step in &scenario.steps {
        let runner = step
            .action
            .as_ref()
            .map(|action| action.runner.as_str())
            .unwrap_or("tabletop");
        output.push_str(&format!(
            "    - name: {} · {}\n      ansible.builtin.debug:\n        msg: {}\n",
            yaml_text(&step.id),
            yaml_text(&step.technique),
            yaml_text(&format!(
                "PLANNED ONLY: runner={runner}; targets={}; external authorization required",
                step.targets.join(",")
            ))
        ));
    }
    output
}

fn scenario_briefing(graph: &IrGraph, scenario: &Scenario) -> String {
    let mut output = format!(
        "# {}\n\n- Scenario: `{}`\n- Target range: `{}`\n- Compiled topology: `{}`\n- Steps: `{}`\n- Execution: **not performed**\n\n## Step contracts\n",
        if scenario.name.is_empty() {
            &scenario.id
        } else {
            &scenario.name
        },
        scenario.id,
        scenario.target_range,
        graph.name,
        scenario.steps.len()
    );
    for step in &scenario.steps {
        let runner = step
            .action
            .as_ref()
            .map(|action| action.runner.as_str())
            .unwrap_or("tabletop");
        output.push_str(&format!(
            "\n### {} · {}\n\n- Stage: `{:?}`\n- Targets: `{}`\n- Requested runner: `{}` (metadata only)\n- Telemetry: {}\n- Detection contract: `{}`\n",
            step.technique,
            step.id,
            step.stage,
            step.targets.join("`, `"),
            runner,
            if step.telemetry.is_empty() { "not specified".into() } else { step.telemetry.join(", ") },
            step.detection.as_deref().unwrap_or("not specified")
        ));
    }
    output.push_str("\n## Safety boundary\n\nGenerated scenario artifacts are review contracts and synthetic detection fixtures. RedStackPro does not run Atomic tests, authenticate to targets, scan networks, or query a SIEM.\n");
    output
}

fn detection_contract(scenario_id: &str, step: &redstack_ir::ScenarioStep) -> String {
    format!(
        "title: {}\nstatus: experimental\ndescription: {}\nreferences:\n  - https://attack.mitre.org/techniques/{}/\ntags:\n  - attack.{}\nlogsource:\n  category: application\n  product: redstackpro-simulation\ndetection:\n  selection:\n    redstackpro_scenario: {}\n    redstackpro_step: {}\n  condition: selection\nfalsepositives:\n  - Synthetic scenario events generated by an approved validation harness\nlevel: medium\n",
        yaml_text(&format!("{} detection contract", step.id)),
        yaml_text("Synthetic oracle contract; replace with an environment-specific reviewed rule"),
        step.technique.replace('.', "/"),
        step.technique.to_ascii_lowercase(),
        yaml_text(scenario_id),
        yaml_text(&step.id)
    )
}

fn yaml_text(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn safe_name(value: &str) -> String {
    let name = value
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    name.trim_matches('-').to_owned()
}

fn file(path: impl Into<String>, content: impl Into<String>) -> GeneratedFile {
    GeneratedFile {
        path: path.into(),
        content: content.into(),
    }
}

fn terraform_provider(provider: Provider) -> String {
    let (source, name) = match provider {
        Provider::Aws => ("hashicorp/aws", "aws"),
        Provider::Gcp => ("hashicorp/google", "google"),
        Provider::Azure => ("hashicorp/azurerm", "azurerm"),
    };
    format!(
        "# Generated by redStackPro. Review before use.\nterraform {{\n  required_version = \">= 1.6\"\n  required_providers {{\n    {name} = {{ source = \"{source}\" }}\n  }}\n}}\n\nprovider \"{name}\" {{}}\n"
    )
}

fn terraform_main(bound: &BoundGraph) -> String {
    let mut output = String::from(
        "# Generated lab infrastructure. No credentials or deployment actions are included.\n\n",
    );
    for resource in &bound.resources {
        if resource.enabled {
            output.push_str(&render_resource(resource));
        } else {
            output.push_str(&format!(
                "# DISABLED {}: {}\n# {}\n\n",
                resource.logical_id,
                resource.resource_type,
                resource.note.as_deref().unwrap_or("planning-only")
            ));
        }
    }
    output
}

fn render_resource(resource: &BoundResource) -> String {
    match resource.resource_type.as_str() {
        "aws_instance" => format!(
            "resource \"aws_instance\" \"{}\" {{\n  ami           = var.aws_ami\n  instance_type = var.instance_type\n  tags = {{ Name = \"{}\" }}\n}}\n\n",
            resource.logical_id, resource.attributes["display_name"]
        ),
        "aws_vpc" => format!(
            "resource \"aws_vpc\" \"{}\" {{\n  cidr_block = var.lab_cidr\n  tags = {{ Name = \"{}\" }}\n}}\n\n",
            resource.logical_id, resource.attributes["display_name"]
        ),
        "kubernetes_namespace_v1" | "kubernetes_deployment_v1" => format!(
            "# {} is emitted in kubernetes/lab-resources.yaml.\n\n",
            resource.logical_id
        ),
        "aws_eks_cluster" | "google_container_cluster" | "azurerm_kubernetes_cluster" => {
            format!(
                "# REVIEW REQUIRED: managed Kubernetes cluster {} ({}) needs organization-specific networking, identity, and version policy.\n\n",
                resource.logical_id, resource.resource_type
            )
        }
        other => format!(
            "# TODO(provider adapter): render {other} for {}\n# resource remains review-only until implemented.\n\n",
            resource.logical_id
        ),
    }
}

fn kubernetes_manifest(graph: &IrGraph) -> String {
    let mut output = String::from(
        "# Generated review-only Kubernetes resources for an isolated lab.\n# Apply is never performed by redStackPro.\n",
    );
    let mut namespaces = BTreeSet::new();

    for node in graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::KubernetesNamespace)
    {
        let name = kubernetes_name(&node.id);
        namespaces.insert(name.clone());
        output.push_str(&format!(
            "---\napiVersion: v1\nkind: Namespace\nmetadata:\n  name: {name}\n  labels:\n    redstackpro.io/lab: \"true\"\n"
        ));
    }

    for namespace in &namespaces {
        output.push_str(&format!(
            "---\napiVersion: networking.k8s.io/v1\nkind: NetworkPolicy\nmetadata:\n  name: default-deny\n  namespace: {namespace}\nspec:\n  podSelector: {{}}\n  policyTypes: [Ingress, Egress]\n"
        ));
    }

    for node in graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::KubernetesWorkload)
    {
        let namespace = graph
            .edges
            .iter()
            .find(|edge| edge.kind == EdgeKind::Contains && edge.to == node.id)
            .map(|edge| kubernetes_name(&edge.from))
            .unwrap_or_else(|| "default".into());
        let name = kubernetes_name(&node.id);
        let role = kubernetes_name(node.props.role.as_deref().unwrap_or("lab-service"));
        output.push_str(&format!(
            "---\napiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: {name}\n  namespace: {namespace}\n  labels:\n    app.kubernetes.io/name: {name}\n    redstackpro.io/role: {role}\nspec:\n  replicas: 1\n  selector:\n    matchLabels:\n      app.kubernetes.io/name: {name}\n  template:\n    metadata:\n      labels:\n        app.kubernetes.io/name: {name}\n    spec:\n      automountServiceAccountToken: false\n      containers:\n        - name: placeholder\n          image: nginxinc/nginx-unprivileged:1.27-alpine\n          securityContext:\n            allowPrivilegeEscalation: false\n            capabilities:\n              drop: [\"ALL\"]\n            readOnlyRootFilesystem: true\n          resources:\n            requests:\n              cpu: 25m\n              memory: 32Mi\n            limits:\n              cpu: 100m\n              memory: 64Mi\n"
        ));
    }
    output
}

fn kubernetes_name(value: &str) -> String {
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

fn terraform_variables() -> String {
    "variable \"lab_cidr\" { type = string, default = \"10.80.0.0/16\" }\nvariable \"instance_type\" { type = string, default = \"t3.small\" }\nvariable \"aws_ami\" { type = string, description = \"Approved lab image ID\" }\n".into()
}

fn terraform_outputs(bound: &BoundGraph) -> String {
    format!(
        "output \"redstack_resource_count\" {{ value = {} }}\n",
        bound.resources.iter().filter(|item| item.enabled).count()
    )
}

fn ansible_inventory(bound: &BoundGraph) -> String {
    let mut output = String::from("all:\n  hosts:\n");
    let provider = match bound.provider {
        Provider::Aws => "aws",
        Provider::Gcp => "gcp",
        Provider::Azure => "azure",
    };
    for resource in bound.resources.iter().filter(|item| item.enabled) {
        output.push_str(&format!(
            "    {}:\n      ansible_host: REVIEW_REQUIRED\n      redstack_provider: {}\n      redstack_provider_ref: terraform-output://{}/{}/private_address\n      redstack_kind: {}\n",
            resource.logical_id,
            provider,
            provider,
            resource.logical_id,
            resource.attributes["node_kind"]
        ));
    }
    output
}

fn ansible_playbook(graph: &IrGraph) -> String {
    let mode = match graph.mode {
        Mode::Offense => "offense-planning",
        Mode::Defense => "defense-range",
    };
    format!(
        "---\n- name: Configure authorized {mode}\n  hosts: all\n  gather_facts: true\n  tasks:\n    - name: Display review boundary\n      ansible.builtin.debug:\n        msg: \"Generated configuration stub; add only organization-approved roles\"\n"
    )
}

fn salt_top(bound: &BoundGraph) -> String {
    let mut output = String::from("base:\n");
    for resource in bound.resources.iter().filter(|item| item.enabled) {
        output.push_str(&format!(
            "  '{}':\n    - redstack.node\n",
            resource.logical_id
        ));
    }
    output
}

fn salt_template() -> String {
    "{# Generated Jinja template; no credentials are embedded. #}\nredstack_node:\n  test.show_notification:\n    - text: \"Authorized lab node {{ grains['id'] }}\"\n".into()
}

fn briefing_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Offense => "OFFENSE-PLANNING-BRIEFING.md",
        Mode::Defense => "DEFENSE-BRIEFING.md",
    }
}

fn briefing(graph: &IrGraph, bound: &BoundGraph) -> String {
    let mut output = format!(
        "# {}\n\nMode: `{:?}`  \nProvider: `{:?}`  \nNodes: `{}`  \nEnabled resources: `{}`\n\n## Safety boundary\n\nThis export contains no credentials, payloads, C2 installation, public redirector configuration, or deployment execution. Review all generated files before use in an authorized isolated lab.\n",
        graph.name,
        graph.mode,
        bound.provider,
        graph.nodes.len(),
        bound.resources.iter().filter(|item| item.enabled).count()
    );
    let findings = graph
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::TriageFinding)
        .collect::<Vec<_>>();
    if !findings.is_empty() {
        output.push_str("\n## Modeled triage findings\n\nThese are analyst hypotheses, not confirmed vulnerabilities.\n");
        for node in findings {
            output.push_str(&format!(
                "\n### {}\n\n- Node: `{}`\n- Validation status: `{}`\n- ATT&CK: `{}`\n- Kill Chain: `{}`\n- Evidence / next review: {}\n",
                node.props.label.as_deref().unwrap_or(&node.id),
                node.id,
                node.props.validation_status.as_deref().unwrap_or("not recorded"),
                if node.props.mitre_techniques.is_empty() { "not tagged".into() } else { node.props.mitre_techniques.join("`, `") },
                node.props.kill_chain_phase.as_deref().unwrap_or("not tagged"),
                node.props.notes.as_deref().unwrap_or("Evidence note not supplied.")
            ));
        }
    }
    output
}

fn manifest(graph: &IrGraph, bound: &BoundGraph) -> String {
    format!(
        "# redStackPro Export\n\n- Compiler IR version: {}\n- Topology: {}\n- Provider: {:?}\n- Bound resources: {}\n- Operational deployment: not performed\n",
        graph.version,
        graph.name,
        bound.provider,
        bound.resources.len()
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use redstack_ir::Provider;

    use super::*;

    #[test]
    fn output_paths_are_sorted_and_relative() {
        let graph = IrGraph {
            version: 1,
            name: "Lab".into(),
            mode: Mode::Defense,
            provider: Provider::Aws,
            nodes: Vec::new(),
            edges: Vec::new(),
            metadata: BTreeMap::new(),
        };
        let bound = BoundGraph {
            provider: Provider::Aws,
            resources: Vec::new(),
        };
        let files = emit(&graph, &bound);
        assert!(files.windows(2).all(|pair| pair[0].path <= pair[1].path));
        assert!(files.iter().all(|item| !item.path.starts_with('/')));
    }
}
