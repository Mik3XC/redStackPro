# Scenario IR layer

Scenarios are separate from topology and provider binding:

```text
topology JSON ── normalize/validate ── provider binding ── infrastructure output
      │
scenario JSON ─ cross-layer validation ──────────────── purple-team contracts
```

A scenario references topology node IDs but never creates, changes, or deploys those nodes. Cross-layer validation checks that every target exists, required node kinds are present, target kinds satisfy the step contract, and each declared network-path hop has a modeled edge.

```json
{
  "version": 1,
  "id": "ad-discovery-tabletop",
  "name": "AD Discovery and Detection Tabletop",
  "target_range": "defense-enterprise-ad",
  "steps": [{
    "id": "discover-domain-accounts",
    "stage": "recon",
    "technique": "T1087.002",
    "targets": ["root-dc"],
    "action": {"runner": "tabletop", "test_id": "T1087.002-review"},
    "requires": {
      "node_kinds": ["domain_controller"],
      "network_paths": [["corp-network", "root-dc"]]
    },
    "telemetry": ["Directory Service Access"],
    "detection": "sigma/domain-account-discovery.yml"
  }]
}
```

Compile it with:

```sh
cargo run -p redstackpro -- compile-scenario \
  blueprints/defense-enterprise-ad.json \
  scenarios/ad-discovery-tabletop.json \
  --output export-scenario
```

The combined export adds `attack-navigator.json`, `PURPLE-BRIEFING.md`, `CYBER-KILL-CHAIN-FLOW.md`, `ansible/playbooks/scenario.yml`, and one synthetic detection contract under `detections/sigma/` per step. Navigator coverage is highlighted in yellow. The Cyber Kill Chain document sorts the scenario into the canonical reconnaissance-through-actions phases, then appends detection, containment, human review, and recovery. It renders a readable `Step 1`, `Step 2`, and so on, while preserving source order inside the same phase.

The Ansible file contains only review messages: runner metadata is preserved for a separately governed harness, but RedStackPro does not execute a runner, authenticate, scan, or query a SIEM.

The Vector Bench is a visual scenario author. Queue cards against topology nodes, then download the scenario JSON or compile the cross-layer artifacts from the browser.
