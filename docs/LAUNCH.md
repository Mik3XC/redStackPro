# redStackPro launch kit

Repository: <https://github.com/Mik3XC/redStackPro>

This material is ready to adapt after the maintainer contact and final screenshots are available. Do not claim deployment, live testing, or complete provider coverage.

## Positioning

**Short hook:** Stop drawing static cyber-range diagrams and hand-writing disconnected IaC. redStackPro is a local-first visual compiler for authorized cyber ranges and purple-team scenarios.

**Promise:** Capture a provider-neutral graph, validate cross-layer contracts, and emit deterministic Terraform, Ansible, Salt/Jinja, Sigma, ATT&CK Navigator, and briefing artifacts—without giving the design tool cloud credentials.

**Category:** Zero-trust infrastructure compiler for air-gapped SOC, detection-engineering, architecture-review, and cyber-range workflows.

## README and demo media

Capture these assets before public launch:

1. Hero screenshot: Casino GREKO federation fitted to the canvas with both side panels visible.
2. Fifteen-second GIF: drag a node, select a compatible Vector Bench card, and open Compile Preview.
3. Compile screenshot: `detections/sigma/`, `CYBER-KILL-CHAIN-FLOW.md`, and `attack-navigator.json` visible together.
4. Large-map GIF: pan, zoom, **Fit map**, and **Focus node** on the `/24` NAT/Tomcat/RabbitMQ/DB2 example.
5. Safety screenshot: the review-only notice and an explicit provider placeholder.

Redact local paths, hostnames, accounts, credentials, browser history, and unrelated desktop content.

## Blog draft

### Introducing redStackPro: a compiler for purple-team ranges

Cyber-range design often starts in a diagram, moves into manually maintained Terraform, and ends with detection logic in a third repository. The architecture, provision plan, and exercise contract drift before a range is even reviewed.

redStackPro treats the problem as compilation. The visual canvas captures a provider-neutral topology. A normalized IR gives nodes and edges precise meaning. Validators reject broken references, impossible containment, unsafe authority relationships, and incomplete recovery contracts. Provider adapters bind the same graph to reviewable target resources. A separate scenario IR maps MITRE ATT&CK and Cyber Kill Chain steps to topology contracts without owning or mutating the range.

The result is a deterministic export containing infrastructure scaffolds, configuration placeholders, Sigma contracts, an ATT&CK Navigator layer, and human-readable defense and purple-team briefings. The GUI and CLI use the same compiler.

The unusual feature is what redStackPro does not do. It does not accept cloud credentials. It does not deploy infrastructure. It does not scan networks, authenticate to targets, execute Atomic tests, or run generated playbooks. Its trust boundary ends at reviewed files.

The Casino GREKO example demonstrates why the separation matters. A five-plane service, event, storage, recovery, and identity/control federation can be checked for weak-feature authority, deterministic drift comparison, quorum and external fencing, isolated trust domains, and restore-test evidence before anyone provisions a machine.

redStackPro is an early open-source release. Contributions are especially welcome for provider coverage, provider-neutral node contracts, golden outputs, accessibility, and documentation.

## Channel copy

### Show HN

**Title:** Show HN: redStackPro, a local-first visual compiler for cyber ranges

I built redStackPro to keep cyber-range architecture, IaC scaffolds, and purple-team detection contracts in one deterministic compiler pipeline. The canvas produces a provider-neutral IR; the compiler validates it and previews Terraform, Ansible, Sigma, ATT&CK Navigator, and briefing files. It takes no cloud credentials and has no deploy button. The Vector Bench is synthetic and review-only. Feedback on the compiler architecture, IR, and adapter interface is welcome.

### Reddit

**Title:** redStackPro: local-first visual IaC compiler for authorized cyber ranges and purple-team scenarios

redStackPro models network, AD, Kubernetes, SOC, HA/DR, storage, and event-pipeline architecture as a typed graph. A separate scenario IR maps ATT&CK techniques to compatible nodes and emits review-only Sigma/Navigator/Cyber Kill Chain artifacts alongside Terraform and Ansible scaffolds. No deployment, cloud credentials, scanning, or attack execution. The repository includes enterprise, Vector Lab, and Casino GREKO examples.

### LinkedIn

I’m releasing redStackPro, a local-first visual compiler for defense ranges and purple-team architecture. It turns a validated topology and scenario graph into deterministic, reviewable infrastructure and detection artifacts—without requiring cloud credentials or deploying anything. The goal is to give SOC and detection teams a shared architecture contract rather than another opaque automation platform.

### Short-form video caption

Draw the range. Validate the graph. Map ATT&CK. Compile Terraform + Ansible + Sigma. Keep credentials and deployment outside the design tool. redStackPro is a local-first visual compiler for authorized cyber ranges.

## CFP package

**Title:** Compiling the Casino: visual purple teaming at scale

**Abstract:** Cyber ranges commonly split architecture diagrams, infrastructure code, configuration, and detection content across disconnected tools. This talk presents redStackPro, a local-first visual compiler that treats topology JSON as a provider-neutral intermediate representation and purple-team scenarios as a separate cross-referenced IR. Using a five-plane Casino GREKO federation, we show compile-time checks for event pipelines, weak-feature authority, quorum and fencing, recovery proof, modeled ATT&CK compatibility, and deterministic multi-backend output. We close with the security consequences of a strict export trust boundary: no cloud credentials, deploy button, scanner, or attack runner in the compiler.

**Audience outcomes:** attendees learn how to design a typed topology IR, separate scenarios from infrastructure, validate contracts across layers, build deterministic adapters, and emit attack and defense review artifacts together.

## Community call

Wanted: contributors for Azure, GCP, and Proxmox provider coverage; additional firewall/SOC/EDR review adapters; accessibility testing; deterministic golden files; and provider-neutral OT/SCADA node contracts. See `CONTRIBUTING.md` before proposing a vendor integration.
