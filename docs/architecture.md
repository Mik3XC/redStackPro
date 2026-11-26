# Architecture

redStackPro treats infrastructure design as compilation. The canvas is a frontend, topology JSON is the source representation, normalized topology is the intermediate representation (IR), and Terraform/Ansible/Salt/Jinja are backend targets.

## Five-stage pipeline

1. **Topology capture** — The visual canvas serializes nodes, edges, properties, mode, provider selection, and canvas coordinates. It contains no Terraform or Ansible fragments.
2. **Normalization and validation** — `redstack-ir` trims and canonicalizes identifiers, rejects duplicate nodes and unsupported versions, and sorts graph elements. `redstack-validator` checks endpoints, mode compatibility, required properties, access assumptions, and edge semantics.
3. **Provider binding** — `redstack-provider` maps abstract networks and compute nodes to provider resource types. Operationally sensitive offense nodes remain disabled planning placeholders.
4. **Code emission** — `redstack-emit` produces a sorted, deterministic set of review files. Terraform is limited to provisioning scaffolds; configuration backends contain only safe placeholders.
5. **Briefing generation** — A mode-specific briefing and manifest describe the topology and safety boundary without secrets.

```text
Visual canvas / CLI
        │
        ▼
  Topology JSON v1
        │
        ▼
Normalize → Validate → Provider bind → Emit
                                      │
                                      ▼
                    Terraform / Ansible / Salt / Briefing
```

Compilation is pure until the CLI calls `write_output`. The GUI only previews the returned files. This gives the filesystem side effect one explicit boundary and keeps cloud execution outside the application.

## IR contract

The version 1 topology contains:

- `mode`: `defense` or `offense`
- `provider`: `aws`, `gcp`, or `azure`
- `nodes`: stable ID, typed kind, provider-neutral properties, canvas position, and optional provider overrides
- `edges`: typed relationships between stable node IDs
- `metadata`: extensible non-secret project information

Defense node kinds are domain controllers, member servers, and workstations. Offense-planning kinds are jumpboxes, redirectors, team servers, collectors, and operators. Networks and Kubernetes clusters, namespaces, and workloads are shared across modes. Supported relationship types are management, reachability, domain join, parent/child trust, cross-forest trust, containment, and observation.

Kubernetes containment is directional and validated: `cluster → namespace → workload`. Compilation adds a review-only Kubernetes manifest containing namespaces, default-deny network policies, and hardened benign placeholder deployments. Managed cluster resources remain explicit review-required stubs because production identity, networking, and version policies cannot safely be inferred from a canvas node.

The schema is implemented with Rust enums rather than free-form strings. Unknown node or edge kinds fail deserialization instead of silently generating an invalid deployment.

## Validation policy

Errors prevent emission. Warnings preserve compilation but remain visible in the canvas and generated briefing context.

Examples:

- Missing edge endpoints: error
- A redirector without a planning domain: error
- A VPN-mode jumpbox without operator identities: error
- A trust edge whose endpoints are not domain controllers: error
- Public jumpbox access: warning
- Team-server or redirector operational emission: disabled with warning

## Provider adapters

`ProviderAdapter` owns only provider binding. Adding a provider does not require changing the frontend schema or validation pipeline:

1. Implement `provider`, `compute_type`, and `network_type`.
2. Add the adapter to the provider factory.
3. Add provider-specific renderers to the emission backend.
4. Add golden or snapshot tests before considering output deployable.

The current GCP and Azure targets bind resource types but emit explicit TODO comments. This is intentional: unsupported output is visible rather than guessed.

## Extending ranges

Add a range as a topology blueprint first. Prefer existing typed node kinds plus a `role` property. Add a new node kind only when its validation or provider semantics genuinely differ. Configuration roles belong in a reviewed backend package; topology JSON should never embed executable configuration snippets.

For a new defense range:

1. Create a blueprint in `blueprints/`.
2. Validate it with the headless command.
3. Add semantic validation for new relationships.
4. Implement approved configuration stubs.
5. Test deterministic compilation.

This separation keeps the visual editor, graph semantics, cloud binding, and target code independently testable.
