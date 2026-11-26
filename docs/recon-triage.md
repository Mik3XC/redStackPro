# Offline reconnaissance and triage

RedStackPro reconnaissance is graph analysis of the open topology JSON. It never performs network I/O. “Scan” means traversing modeled `routes_to`, `network_reachability`, `depends_on`, and `potential_path` edges from an `internet_endpoint` node.

## Workflow

1. Inventory modeled boundaries: Internet, NAT, firewall, DMZ, load balancers, application tiers, messaging, and data tiers.
2. Record products and ports as evidence or clearly labeled assumptions.
3. Connect confirmed flow with `routes_to` or `depends_on`; use `potential_path` when evidence is incomplete.
4. Add a `triage_finding` node with observation, source context, owner, validation status, and uncertainty. Confidence scores are intentionally not modeled.
5. Select MITRE reconnaissance techniques and the Cyber Kill Chain phase.
6. Run **Analyze model** to identify graph-reachable brokers/databases, missing service inventory, and evidence gaps.
7. Validate hypotheses with the asset owner and approved defensive records outside RedStackPro.

The triage record structure follows CISA themes: unique finding identity, description, affected assets/services, how it was identified, prioritization, evidence, status, and action. The analyzer reports defensive next steps and never supplies exploitation instructions.

## Service catalog

The sidebar can add RabbitMQ, ActiveMQ/AMQ, IBM MQ, DB2, CouchDB, MongoDB, PostgreSQL, Redis, Kafka, and Elasticsearch nodes. Ports are common inventory hints, not proof that a product exists or that an endpoint is reachable.

The catalog is informed by the HackTricks network-service index, including AMQP, CouchDB, RabbitMQ management, and MongoDB entries. RedStackPro retains only product identification, common service ports, and defensive review context; commands, credentials, exploitation procedures, and payloads are excluded.

## Framework mappings

- MITRE ATT&CK Reconnaissance (`TA0043`), particularly network information and topology (`T1590`, `T1590.004`) and active-scanning classification (`T1595`).
- The seven Cyber Kill Chain phases. Reconnaissance is the default; later phases are classification tags only.
- CISA-style evidence and triage concepts, with hypotheses kept separate from confirmed findings.

## Sources

- [CISA Cyber Resilience Review guidance](https://www.cisa.gov/sites/default/files/c3vp/csc-crr-question-set-and-guidance.pdf)
- [CISA Incident and Vulnerability Response Playbooks](https://www.cisa.gov/sites/default/files/publications/Cybersecurity_Incident_Vulnerability_Response_Playbooks_508C.pdf)
- [MITRE ATT&CK Reconnaissance](https://attack.mitre.org/tactics/TA0043/)
- [MITRE Gather Victim Network Information](https://attack.mitre.org/techniques/T1590/)
- [MITRE Active Scanning](https://attack.mitre.org/techniques/T1595/)
- [Lockheed Martin Cyber Kill Chain](https://www.lockheedmartin.com/en-us/capabilities/cyber/cyber-kill-chain.html)
- [HackTricks network-service index](https://github.com/HackTricks-wiki/hacktricks/blob/master/src/SUMMARY.md)
