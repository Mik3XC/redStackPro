# redStackPro

> **Stop drawing static cyber-range diagrams and hand-writing disconnected IaC.** redStackPro is a local-first visual compiler for authorized cyber ranges and purple-team scenarios.

<p align="center">
  <img src="docs/screenshots/casino-greko-canvas.svg" width="100%" alt="redStackPro Casino GREKO topology canvas">
</p>

Draw a provider-neutral topology, validate it as a typed graph, map synthetic MITRE ATT&amp;CK scenarios, and preview deterministic Terraform, Ansible, Salt/Jinja, Sigma, ATT&amp;CK Navigator, and briefing artifacts. The GUI and headless CLI call the same Rust compiler.

**Compile, do not deploy.** redStackPro accepts no cloud credentials, collects no telemetry, invokes no infrastructure or attack tooling, and has no deploy button. It does not scan networks, authenticate to targets, execute Atomic tests, install C2 software, create payloads, or expose public infrastructure. Team-server and redirector concepts are retained only as disabled planning placeholders.

> [!CAUTION]
> Use redStackPro only for architecture you own or are explicitly authorized to assess. Generated files are review scaffolds, not trusted deployment artifacts.

## Quickstart

Requirements: Rust 1.99 or newer and a modern browser.

```bash
git clone https://github.com/Mik3XC/redStackPro.git
cd redStackPro
cargo run --locked -p redstack-gui
```

Open `http://127.0.0.1:7878` if the browser does not open automatically. The server listens only on loopback. Use `--no-open` to suppress browser launch.

After dependencies are cached, air-gapped use can add Cargo's `--offline` flag:

```bash
cargo run --locked --offline -p redstack-gui
```

Start with `Defense · Casino GREKO federation`, `/24 NAT Tomcat + RMQ + DB2`, or one of the intentionally weak Vector Labs. Select a node, open **Vector Bench**, add compatible tabletop vectors, and choose **Compile preview**. Nothing is written or executed from the browser.

## Why redStackPro

```text
visual topology ── normalize + validate ── provider binding ── IaC review artifacts
       │
scenario IR ───── cross-layer validation ──────────────── Sigma + Navigator + briefings
```

- **Local-first trust boundary:** no accounts, cloud keys, deployment state, or usage telemetry.
- **Compiler architecture:** canvas JSON is source, normalized IR is the contract, adapters are backends.
- **Purple output:** infrastructure and detection-review artifacts compile from one validated model.
- **Deterministic review:** stable IDs, sorted graphs, explicit placeholders, and reproducible files.
- **Enterprise examples:** AD, Kubernetes, SOC/HA/DR, NAT/Tomcat/RabbitMQ/DB2, and Casino GREKO.

The canvas supports:

- Defense and offense-planning node libraries
- Drag positioning and typed graph connections
- Provider-neutral node properties
- Immediate structural and semantic diagnostics
- AWS, GCP, and Azure adapter selection
- Kubernetes cluster, namespace, and workload modeling
- Generated-file preview without filesystem writes
- Topology JSON download
- Built-in enterprise, GREKO, and intentionally weak Vector Lab examples selectable directly in the canvas
- Offline model-only exposure analysis with probable-path visualization
- Selectable MITRE reconnaissance tags and Cyber Kill Chain phases
- Full searchable MITRE Enterprise, Mobile, and ICS catalog with friendly aliases
- Separate scenario IR with cross-layer target, node-kind, and modeled-path validation
- SOC, current-generation firewall, security fabric, HA, DR-site, and storage-array modeling
- Contract-based capability registry for SOC, firewall, EDR, ontology, analytics, and network-fabric integrations
- NAT, firewall, DMZ, load balancer, application, broker, database, and triage nodes
- Branded loading splash while the blueprint catalog initializes
- Purple Team Vector Bench with compatibility-aware drag-and-drop tabletop simulations
- Large-topology map navigation with background drag-pan, directional controls, zoom, fit-to-map, and focus-selected

## Headless compiler

Validate a topology:

```bash
cargo run --offline -p redstackpro -- validate blueprints/defense-starter.json
```

Compile and explicitly write a review directory:

```bash
cargo run --offline -p redstackpro -- compile blueprints/defense-starter.json -o export
```

The CLI writes code but never executes it. AWS has minimal scaffold resource rendering; GCP and Azure deliberately emit review-only TODO blocks until their adapters are implemented and tested.

Compile a topology and scenario together:

```bash
cargo run --locked -p redstackpro -- compile-scenario \
  blueprints/defense-casino-greko.json \
  scenarios/casino-settlement-manipulation.json \
  --output export-casino-review
```

The combined review directory includes `CYBER-KILL-CHAIN-FLOW.md`, `PURPLE-BRIEFING.md`, `attack-navigator.json`, `detections/sigma/`, capability-resolution notices, and the base infrastructure scaffolds. Scenario runners are metadata only.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `redstack-ir` | Versioned topology schema and deterministic normalization |
| `redstack-validator` | Structural, semantic, and safety diagnostics |
| `redstack-provider` | Provider adapter interface and resource binding |
| `redstack-capability` | Domain-level SOC, firewall, EDR, and data-plane capability binding |
| `redstack-recon` | Pure offline exposure-hypothesis and probable-path analysis |
| `redstack-emit` | Deterministic target-file generation |
| `redstack-compiler` | Shared pure compilation pipeline and write boundary |
| `redstack-cli` | Headless `validate` and `compile` commands |
| `redstack-gui` | Loopback-only local server for the visual canvas |

The GUI and CLI call the same compiler. See [Architecture](docs/architecture.md) and [Security](SECURITY.md).

## Example library

The `blueprints/` directory includes defense ranges, deliberately weak non-live Vector Labs, and authorized planning examples:

- Defense starter
- Enterprise Active Directory
- Kubernetes defense and observability
- Hybrid identity and Kubernetes
- Massive DMZ and data-service triage map
- `/24` NAT, Tomcat WAR, RabbitMQ, and DB2 CIDR map
- SOC HA, firewall, DR, and storage architecture
- Casino GREKO five-plane federation
- Exposed RDP, flat SSH, public web-to-data, Kubernetes supply-chain, and ransomware-recovery Vector Labs
- Minimal authorized exercise plan
- Segmented exercise architecture plan
- Authorized Kubernetes assessment plan

Select any example from the canvas sidebar or compile its JSON directly. See [Examples](docs/examples.md) for the intent and generated output of each blueprint.

The **Analyze model** action traverses only JSON edges in memory. It does not resolve names, open sockets, send packets, inspect the host network, or contact any modeled endpoint. See [Recon triage](docs/recon-triage.md) and the reusable [GPT prompt](docs/REDSTACKPRO_GPT_PROMPT.md).

The **Vector Bench** is a second purple/blue palette for synthetic MITRE exercises. Select a node to grey out incompatible vectors, drag compatible cards onto targets, then run the offline tabletop report. See [Vector Bench](docs/vector-bench.md).

![redStackPro Vector Bench against the Casino event plane](docs/screenshots/casino-vector-bench.svg)

Vector Bench queues can also be downloaded or compiled as a separate scenario document. See [Scenario IR](docs/scenario-layer.md). A SOC/high-availability example is available as `Defense · SOC HA + DR + storage`.

Five deliberately weak, non-live Vector Labs make common review paths immediately selectable: exposed RDP, flat SSH administration, public web-to-data dependencies, Kubernetes supply-chain boundaries, and ransomware recovery. Compiling a scenario now emits `CYBER-KILL-CHAIN-FLOW.md`, ordered as numbered Cyber Kill Chain steps with ATT&CK IDs, targets, telemetry, and detection contracts.

rSP5 intentionally does not model confidence scores. Findings retain evidence, source context, validation status, and uncertainty without converting them into subjective numeric or low/medium/high confidence fields.

The `Defense · Casino GREKO federation` example form-fits the federated mission model into five planes: service, event, storage, recovery, and identity/control. Its deterministic Master State, weak-feature observers, human-review boundary, three-member quorum, external fencing, and restore-test contract are compiler-validated. See [Casino GREKO federation](docs/greko-casino.md).

See [SOC and resilience modeling](docs/soc-resilience-modeling.md) for firewall, HA, site-tier, replication, and storage catalog details.

See [Capability adapters](docs/capability-adapters.md) for rSP 3 binding, ambiguity handling, graceful degradation, and the Sentinel/PAN-OS/Falcon review adapters.

## Contributing

Provider-neutral nodes, validation rules, golden examples, accessibility improvements, and deterministic adapters are welcome. High-value adapter targets include Azure, GCP, Proxmox, and additional review-only firewall/SOC/EDR backends.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a change. New adapters must remain credential-free, deterministic, and non-executing. New node kinds need an IR contract, endpoint semantics where applicable, validation, GUI support, an example, and tests.

## Release and project material

- [Architecture](docs/architecture.md)
- [Security policy](SECURITY.md)
- [Scenario IR](docs/scenario-layer.md)
- [Vector Bench](docs/vector-bench.md)
- [Casino GREKO federation](docs/greko-casino.md)
- [rSP5 map controls](docs/rsp5-map-controls.md)
- [Launch kit](docs/LAUNCH.md)
- [Release checklist](docs/RELEASE-CHECKLIST.md)
- [rSP6 closing PR summary](docs/PR-rsp6-final.md)
- [Changelog](CHANGELOG.md)

redStackPro is available under the [MIT License](LICENSE).

## Development

```bash
cargo fmt --all -- --check
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
```

## Current scaffold limits

- Canvas data is in-memory until topology JSON is downloaded.
- Edges can be created but not yet selected or deleted independently.
- Provider bindings are intentionally skeletal.
- Ansible and Salt output contains approved-role placeholders, not operational security tooling.
- There is no deployment runner by design.
