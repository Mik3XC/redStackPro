# PR: rSP6 public-release foundation

## Summary

This closes the initial redStackPro scaffold as a local-first visual compiler for authorized cyber-range topology and purple-team scenario contracts.

## Delivered

- Typed topology and scenario IRs with deterministic normalization.
- Structural, semantic, cross-layer, GREKO, recovery, and safety validation.
- AWS scaffold binding plus explicit GCP/Azure review stubs.
- Visual canvas, enterprise node catalog, large-map camera controls, and compile preview.
- Offline topology analysis and probable-path hypotheses.
- MITRE Vector Bench with compatible-node filtering and friendly search.
- Review-only Sigma, ATT&CK Navigator, Cyber Kill Chain, Ansible, Salt/Jinja, Terraform, and briefing output.
- Enterprise AD, Kubernetes, SOC/HA/DR, `/24` NAT/Tomcat/RabbitMQ/DB2, Vector Lab, and Casino GREKO examples.
- Capability-adapter registry with explicit unsupported behavior.
- MIT license, CI, security policy, contribution guide, issue forms, PR template, changelog, launch copy, and release checklist.

## Confirmed boundaries

- No deployment runner or deploy button.
- No cloud credentials, secrets, state management, or cloud API calls.
- No live scanning, authentication, attack execution, Atomic invocation, payload generation, or C2 installation.
- No subjective confidence mapping; evidence uses constrained validation status.
- GUI listens on loopback only.

## Acceptance evidence

- `cargo fmt --all -- --check`
- `cargo test --workspace --offline`
- `cargo clippy --workspace --all-targets --offline -- -D warnings`
- `node --check frontend/app.js`
- All embedded blueprints parse, validate, and compile in the GUI test.
- Representative topology and GREKO scenario exports reviewed.

## Deferred, not blocking v0.1.0

- Production-grade GCP, Azure, and Proxmox provider adapters.
- Edge selection/deletion UI.
- Golden-file snapshots for every example.
- Accessibility and cross-browser test matrix.
- Signed release binaries and SBOM/provenance automation.
- Final product screenshots and GIFs.

These are contributor-ready follow-ups, not reasons to weaken the current export-only trust boundary.
