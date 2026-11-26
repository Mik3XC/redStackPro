# Example blueprints

Every example is available in the visual canvas and as JSON under `blueprints/`. All examples describe isolated, explicitly authorized labs. They contain no credentials, public-ingress automation, payloads, C2 installation, or deployment execution.

## Defense examples

### Defense Starter

File: `blueprints/defense-starter.json`

A minimal AWS topology with one isolated network, one domain controller, and one workstation. Use it to learn canvas editing, domain-join validation, and the generated directory layout.

### Enterprise AD Defense Range

File: `blueprints/defense-enterprise-ad.json`

Models a root domain, child domain, parent/child trust, member server, and analyst workstation. It demonstrates that trust edges require domain-controller endpoints and each domain controller should participate in a domain join.

### Kubernetes Defense and Observability Lab

File: `blueprints/defense-kubernetes-observability.json`

Models a GCP cluster with separate security and workload namespaces. Benign telemetry, policy-audit, and sample-service fixtures demonstrate cluster containment and observation relationships. Compilation adds `kubernetes/lab-resources.yaml` with:

- Labeled namespaces
- Default-deny ingress and egress network policies
- Non-privileged placeholder deployments
- Disabled service-account token automounting
- Dropped Linux capabilities
- Read-only root filesystems
- CPU and memory limits

### Hybrid Identity and Kubernetes Defense Lab

File: `blueprints/defense-hybrid-identity-kubernetes.json`

Combines an Azure-oriented directory-services segment with a Kubernetes cluster and identity-test fixture. It is a starting point for reasoning about identity telemetry across VM and orchestrated environments without embedding any credentials or live federation configuration.

### Massive DMZ and Data-Service Triage Map

File: `blueprints/defense-massive-dmz-triage.json`

Models an internet boundary, NAT, firewall, DMZ, load balancer, customer API, administration portal, RabbitMQ, ActiveMQ/AMQ, MongoDB, CouchDB, and DB2. Its routes intentionally create review hypotheses so **Analyze model** can demonstrate probable-path discovery and flag data services that appear reachable through modeled dependencies. These are not confirmed vulnerabilities and no live scan occurs.

### NAT Load-Balanced Tomcat, RabbitMQ, and DB2 CIDR Map

File: `blueprints/defense-cidr-tomcat-db2-rmq.json`

An aggregated architecture for a documentation-only public `/24`, 200 one-to-one NAT mappings, a load-balanced Tomcat WAR fleet, three RabbitMQ clusters, four primary DB2 instances, and four backup DB2 instances. It uses TEST-NET public addresses and private RFC1918 ranges. Fleet counts avoid rendering hundreds of duplicate canvas cards while the offline analyzer still reports total modeled instances and probable dependency paths.

### Casino GREKO Federation

File: `blueprints/defense-casino-greko.json`

Models the five-plane federation described by Premise Works: service, event, storage, recovery, and identity/control. The event chain runs from a physical table fixture through a controller, MQTT, RabbitMQ, Kafka, a settlement consumer, and a financial settlement boundary. Vision and behavioral-auth nodes subscribe as `weak_feature` observers and cannot issue verdicts. A deterministic Master State and Drift Engine, three-member quorum, external fencing gateway, QA authorization boundary, isolated PKI, offsite backup, warm DR site, and explicit restore-test environment complete the model.

Compilation adds review-only `greko/FEDERATION.md`, `greko/master-state-contract.json`, and `greko/RECOVERY-CONTRACT.md` artifacts. Use `scenarios/casino-settlement-manipulation.json` to produce the companion five-step detection, containment, human-review, and recovery flow.

## Intentionally weak Vector Labs

The following examples exist to make compatibility behavior obvious and to support defensive tabletop review. They use documentation-only addressing and never execute a test:

- `blueprints/defense-vector-rdp-exposure.json`
- `blueprints/defense-vector-ssh-flat-network.json`
- `blueprints/defense-vector-public-web-data.json`
- `blueprints/defense-vector-k8s-supply-chain.json`
- `blueprints/defense-vector-ransomware-recovery.json`

## Offense-planning examples

### Minimal Authorized Exercise Plan

File: `blueprints/offense-planning-minimal.json`

Models an operator, VPN-restricted jumpbox, isolated network, and evidence collector. It demonstrates operator assignment and avoids the public-access warning.

### Segmented Exercise Architecture Plan

File: `blueprints/offense-planning-segmented.json`

Adds team-server and redirector concepts to show a fuller architecture review. These nodes always compile as disabled planning placeholders and produce visible warnings. No operational resources or software installation are generated for them.

### Authorized Kubernetes Assessment Plan

File: `blueprints/offense-kubernetes-assessment.json`

Models a disposable cluster, scoped namespace, benign test harness, VPN-restricted assessor access, and evidence collection. It is suitable for documenting assessment scope and audit relationships; it does not generate exploitation, persistence, or callback functionality.

## CLI examples

Validate all semantics in one blueprint:

```bash
cargo run --offline -p redstackpro -- validate blueprints/defense-enterprise-ad.json
```

Generate a Kubernetes review directory:

```bash
cargo run --offline -p redstackpro -- compile \
  blueprints/defense-kubernetes-observability.json \
  -o export-kubernetes
```

Preview offense-planning warnings without writing files:

```bash
cargo run --offline -p redstackpro -- validate blueprints/offense-planning-segmented.json
```
