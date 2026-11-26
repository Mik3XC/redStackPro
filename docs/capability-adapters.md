# Capability adapters (rSP 3)

Capability adapters are a fourth compiler concern alongside topology, provider binding, and scenarios. They do not own topology nodes and do not receive credentials or network clients.

```text
scenario requirement
       │
       ▼
capability registry ── exactly one modeled provider ── review artifacts
       │
       ├── none + optional  → warning + recorded omission
       ├── none + required  → compile error
       └── multiple         → compile error; adapter hint required
```

Requirements use domain capabilities rather than vendor names:

```json
{
  "capability": "endpoint_telemetry",
  "required": false,
  "adapter": "falcon"
}
```

The `adapter` hint is optional and exists only to resolve ambiguity. The IR capability remains vendor-neutral.

## rSP 3 registry

| Adapter | Claimed capabilities | State |
|---|---|---|
| Microsoft Sentinel | `detection_analytics`, `soar_automation` | Review-artifact adapter |
| PAN-OS | `network_policy` | Review-artifact adapter |
| CrowdStrike Falcon | `endpoint_telemetry` | Review-artifact adapter |
| Palantir | none | Honest stub |
| Microsoft Fabric | none | Honest stub |
| Network fabric | none | Honest stub |

The concrete adapters produce JSON/YAML registration or policy-review plans plus verification expectations. `live_query_executed` is always `false`. They do not deploy analytics, install sensors, contain hosts, modify firewall rules, register ontology objects, or query external products.

The combined scenario export includes `integrations/capability-resolution.json`. Optional unbound requirements appear as warnings there instead of disappearing silently.

Try the complete example:

```sh
cargo run -p redstackpro -- compile-scenario \
  blueprints/defense-soc-ha-dr-storage.json \
  scenarios/soc-resilience-tabletop.json \
  --output export-soc-scenario
```
