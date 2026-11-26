# Contributing to redStackPro

Thank you for helping build a local-first visual compiler for authorized cyber ranges. Contributions must preserve the project's central contract: **compile, do not deploy**.

## Before opening a change

1. Open an issue describing the topology, validation, adapter, or documentation need.
2. State whether the change affects the topology IR, scenario IR, provider binding, or generated artifacts.
3. Describe the expected safety boundary and tests.
4. Keep credentials, public targets, exploit code, payloads, scanners, attack runners, and deployment orchestration out of the repository.

## Development checks

```bash
cargo fmt --all -- --check
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
node --check frontend/app.js
```

All built-in blueprints must continue to parse, validate, and compile deterministically.

## Adding a node kind

1. Add the serialized variant to `NodeKind` in `crates/redstack-ir/src/lib.rs`.
2. Add only provider-neutral properties to `NodeProps`. Prefer a constrained enum-like string when the property has a fixed vocabulary.
3. Decide whether the node is operationally bindable or a review-only annotation in `redstack-provider`.
4. Add structural and cross-layer rules in `redstack-validator`.
5. Add the node to the correct GUI palette and category in `frontend/app.js`.
6. Add inspector controls only when users can meaningfully edit the property.
7. Add an example blueprint and an embedded-GUI compile test path.
8. Document the node's contract and generated output.

Do not put Terraform, Ansible, or vendor API fragments into topology JSON. The IR describes intent; adapters and emitters own target syntax.

## Adding an edge kind

Define its direction and endpoint contract before adding it to the canvas. Update the IR rank for deterministic sorting, validator endpoint rules, the GUI connection menu, and at least one test. Avoid ambiguous edges such as `connected_to` when a semantic relationship such as `routes_to`, `observes`, or `restore_test` is available.

## Adding a provider adapter

Provider adapters bind normalized IR to reviewable target resources. A provider contribution must:

- implement the existing adapter trait;
- produce deterministic output without credentials or network access;
- fail visibly for unsupported node kinds;
- retain lineage from topology node IDs;
- emit safe placeholders where environment-specific identity or addresses are required;
- include golden or structural tests;
- never invoke Terraform, a cloud API, or a shell.

Useful contribution targets include Azure coverage, GCP coverage, and a review-only Proxmox adapter.

## Adding a capability adapter

Capability requirements are domain-level (`network_policy`, `endpoint_telemetry`, `detection_analytics`), not vendor-specific. New capability adapters must claim only capabilities they can render honestly. Unsupported integrations should degrade with an explicit compiler notice instead of emitting plausible-looking but broken configuration.

## Pull requests

Keep pull requests focused. Include:

- the user-visible outcome;
- affected IR layers;
- safety impact;
- generated-file changes;
- tests run;
- screenshots for GUI changes.

By contributing, you agree that your contribution is licensed under the repository's MIT License.
