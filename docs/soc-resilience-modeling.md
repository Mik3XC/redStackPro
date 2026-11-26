# SOC, HA, DR, and storage modeling

The topology IR supports planning-only nodes for firewalls, security fabrics, sites, and storage arrays. The inspector records:

- vendor and model;
- HA mode: active/active, active/passive, or standalone;
- site tier: primary, hot, warm, or cold DR;
- replication role: primary, synchronous, asynchronous, or backup;
- storage protocol.

The infrastructure catalog includes current-generation examples available when the catalog was reviewed in November 2026:

- Cisco Secure Firewall 1200, 4200, and 6100 families;
- Palo Alto Networks PA-500 and PA-1500 families;
- Fortinet FortiGate G-series examples and a Security Fabric node;
- HPE Alletra Storage MP B10000, X10000, and Alletra 5000.

Models remain editable because procurement status, regional availability, performance requirements, and lifecycle policy vary. These nodes are emitted as offline topology annotations—not provider-managed appliances—until an organization supplies and reviews its own adapter.

Load **Defense · SOC HA + DR + storage** to see dual active/active edge firewalls, centralized telemetry, primary and warm/cold recovery sites, and asynchronous storage replication.

## Product references

- [Cisco Secure Firewall](https://www.cisco.com/site/us/en/products/security/firewalls/index.html)
- [Palo Alto Networks hardware documentation](https://docs.paloaltonetworks.com/hardware)
- [FortiGate NGFW models](https://www.fortinet.com/products/next-generation-firewall?tab=models-specs)
- [HPE Alletra Storage](https://www.hpe.com/us/en/products/storage/alletra.html)
