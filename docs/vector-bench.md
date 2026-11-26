# Purple Team Vector Bench

The Vector Bench gamifies defensive architecture review without performing attack activity. It operates on topology JSON and a separate scenario document.

## Use

1. Open a blueprint and select **Vector Bench**.
2. Select a canvas node. Cards that do not fit its modeled kind, exposure, service, or ports become grey and cannot be dragged.
3. Drag a compatible vector card onto the node, or click **Add to selected node**.
4. Repeat to build a tabletop sequence.
5. Select **Run offline simulation**.

The result reports the modeled evidence, expected defensive telemetry, and a small control-coverage score. It does not report that an attack succeeded or failed because no attack occurred.

## ATT&CK catalog and friendly search

Opening Vector Bench loads the official Enterprise, Mobile, and ICS STIX bundles published by MITRE, extracts non-deprecated attack patterns, and caches a compact searchable catalog in the browser. The built-in guided exercises remain available offline. Each domain has its own search box; ATT&CK IDs, names, tactics, platforms, and friendly aliases are indexed case-insensitively. Examples include `DDoS`, `RDP`, `remote`, `SSH`, `pipe`, `Slowloris`, `CryptoLocker`, `WAR`, and `port scan`.

An empty search intentionally shows only a small suggested subset. Searching reaches the complete loaded domain while limiting any one rendered result list to keep the sidebar responsive. “Compatible now” filters against the selected topology node, and each card explains its compatibility. A single-click Add button supplements drag-and-drop.

Queued cards compile into the separate [Scenario IR layer](scenario-layer.md), not into topology nodes.

## Included vectors

| Vector | ATT&CK mapping | Compatibility evidence |
| --- | --- | --- |
| Find modeled IP space | T1590.005 | CIDR, address pool, public exposure, DNS, NAT, or Internet boundary |
| Synthetic port scan | T1595.001 / T1046 | Explicit CIDR or port inventory |
| Service fingerprint | T1595.002 | Product, protocol, or port metadata |
| WAR/web surface review | T1595.003 | Tomcat/HTTP metadata or web-tier node kind |
| Synthetic brute force | T1110.001 | Modeled authentication-capable service |
| SSH access review | T1021.004 | Explicit TCP/22 inventory |
| RDP access review | T1021.001 | Explicit TCP/3389 inventory |
| Public application control test | T1190 | Internet/DMZ web-tier model |
| Broker management review | T1190 / T1078 | Message-broker node |
| Database boundary review | T1190 / T1078 | Database or cache node |
| SMB and named-pipe review | T1021.002 / T1559 | SMB-capable Windows or directory-service boundary |
| Ransomware recovery review | T1486 / T1490 | Storage, backup, recovery, or endpoint boundary |
| Kubernetes supply-chain review | T1610 / T1190 | Cluster, namespace, workload, registry, or public workload boundary |
| Event integrity review | T1565.002 | MQTT, RabbitMQ, Kafka, consumer, or settlement pipeline |
| Restore-proof review | T1490 | Backup vault, DR site, storage, or recovery-test environment |
| Availability-resilience review | T1498 / T1499.003 | Internet, load-balancer, web, broker, or event-stream boundary |

## Ready-to-use Vector Labs

These examples are intentionally weak architecture models, never live targets. Their metadata includes `intentionally_weak: true` and `live_target: false`, and each exposes several immediately compatible guided cards:

| Canvas example | Primary review path |
| --- | --- |
| Vector Lab · Exposed RDP | Internet boundary → public RDP host → directory services |
| Vector Lab · Flat SSH administration | Shared administration segment → SSH-managed servers |
| Vector Lab · Public web to data | Public application → broker/cache/database dependencies |
| Vector Lab · Kubernetes supply chain | Registry → cluster → namespace → workload |
| Vector Lab · Ransomware recovery | Endpoints/storage → backup vault → isolated restore test |

Select a relevant node, enable **Compatible now**, and use either click-to-add or drag-and-drop. Compatibility is evidence-based; cards remain grey where the topology lacks the required node kind, service, exposure, or port.

“Brute Force,” SSH, RDP, port scan, and public application tests are synthetic labels. The implementation contains no password list, socket client, scanner, exploit, payload, or command runner.

## Reference boundary

MITRE ATT&CK supplies behavior classification and defensive detection context. The HackTricks network-service index may help an analyst identify which service documentation to review, but RedStackPro does not import or execute its offensive commands. Analyst references are converted into evidence questions: Is the service intended to be exposed? Is the management plane isolated? Are authentication failures, WAF decisions, remote sessions, and database access logged? Is ownership and patch evidence recorded?

References:

- [MITRE T1590.005 — IP Addresses](https://attack.mitre.org/techniques/T1590/005/)
- [MITRE T1046 — Network Service Discovery](https://attack.mitre.org/techniques/T1046/)
- [MITRE T1110 — Brute Force](https://attack.mitre.org/techniques/T1110/)
- [MITRE T1021 — Remote Services](https://attack.mitre.org/techniques/T1021/)
- [MITRE T1190 — Exploit Public-Facing Application](https://attack.mitre.org/techniques/T1190/)
- [MITRE ATT&CK STIX data](https://github.com/mitre-attack/attack-stix-data)
- [HackTricks network-service index](https://github.com/HackTricks-wiki/hacktricks/blob/master/src/SUMMARY.md)
