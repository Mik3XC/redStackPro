"use strict";

const palettes = {
  defense: [
    ["network", "Network", "Provider-neutral segment"],
    ["internet_endpoint", "Internet edge", "Modeled boundary only"],
    ["nat_gateway", "NAT gateway", "Address translation path"],
    ["dmz", "DMZ", "Exposed service zone"],
    ["firewall", "Firewall", "Policy enforcement point"],
    ["security_fabric", "Security fabric", "Managed security control plane"],
    ["network_fabric", "Network fabric", "Segmentation policy surface"],
    ["site", "Site / DR location", "Primary, hot, warm, or cold site"],
    ["load_balancer", "Load balancer", "Front-door routing"],
    ["dns", "DNS", "Name-resolution boundary"],
    ["waf", "Web application firewall", "HTTP policy boundary"],
    ["vpn_gateway", "VPN gateway", "Controlled remote access"],
    ["api_gateway", "API gateway", "API routing and policy"],
    ["application", "Application", "Service dependency"],
    ["message_broker", "Message broker", "Queue or event service"],
    ["database", "Database", "Structured data service"],
    ["cache", "Cache", "Shared cache service"],
    ["object_storage", "Object storage", "Blob and archive service"],
    ["storage_array", "Storage array", "Block, file, or object platform"],
    ["identity_provider", "Identity provider", "Authentication authority"],
    ["secrets_vault", "Secrets vault", "Secret reference boundary"],
    ["siem", "SIEM", "Central security telemetry"],
    ["edr", "EDR", "Endpoint telemetry policy surface"],
    ["ontology_platform", "Ontology platform", "Context and entity data plane"],
    ["data_lake", "Analytics data lake", "Telemetry data plane"],
    ["physical_event_source", "Physical event", "Modeled sensor or table event"],
    ["device_controller", "Device controller", "Physical-to-digital boundary"],
    ["mqtt_gateway", "MQTT gateway", "Telemetry ingress"],
    ["event_stream", "Event stream", "Durable event log"],
    ["event_consumer", "Event consumer", "Deterministic consumer"],
    ["financial_settlement", "Financial settlement", "Settlement boundary"],
    ["vision_analytics", "Vision analysis", "Weak-feature observer only"],
    ["behavioral_auth", "Behavioral auth", "Weak-feature observer only"],
    ["master_state", "Master state", "Canonical-state authority"],
    ["drift_engine", "Drift engine", "Deterministic comparison"],
    ["qa_review", "QA review", "Human decision boundary"],
    ["quorum_member", "Quorum member", "Control consensus member"],
    ["fencing_gateway", "Fencing gateway", "External isolation authority"],
    ["pki", "PKI", "Independent identity authority"],
    ["backup_vault", "Backup vault", "Separate recovery trust domain"],
    ["recovery_test_environment", "Recovery test", "Restore validation target"],
    ["container_registry", "Container registry", "Image supply boundary"],
    ["triage_finding", "Triage finding", "Evidence-backed hypothesis"],
    ["kubernetes_cluster", "Kubernetes cluster", "Managed cluster plan"],
    ["kubernetes_namespace", "K8s namespace", "Isolation boundary"],
    ["kubernetes_workload", "K8s workload", "Hardened lab fixture"],
    ["domain_controller", "Domain controller", "Directory services host"],
    ["member_server", "Member server", "Domain-joined server"],
    ["workstation", "Workstation", "Domain-joined endpoint"],
  ],
  offense: [
    ["network", "Network", "Provider-neutral segment"],
    ["internet_endpoint", "Internet edge", "Modeled boundary only"],
    ["nat_gateway", "NAT gateway", "Address translation path"],
    ["dmz", "DMZ", "Exposed service zone"],
    ["firewall", "Firewall", "Policy enforcement point"],
    ["security_fabric", "Security fabric", "Managed security control plane"],
    ["network_fabric", "Network fabric", "Segmentation policy surface"],
    ["site", "Site / DR location", "Primary, hot, warm, or cold site"],
    ["load_balancer", "Load balancer", "Front-door routing"],
    ["dns", "DNS", "Name-resolution boundary"],
    ["waf", "Web application firewall", "HTTP policy boundary"],
    ["vpn_gateway", "VPN gateway", "Controlled remote access"],
    ["api_gateway", "API gateway", "API routing and policy"],
    ["application", "Application", "Service dependency"],
    ["message_broker", "Message broker", "Queue or event service"],
    ["database", "Database", "Structured data service"],
    ["cache", "Cache", "Shared cache service"],
    ["object_storage", "Object storage", "Blob and archive service"],
    ["storage_array", "Storage array", "Block, file, or object platform"],
    ["identity_provider", "Identity provider", "Authentication authority"],
    ["secrets_vault", "Secrets vault", "Secret reference boundary"],
    ["siem", "SIEM", "Central security telemetry"],
    ["edr", "EDR", "Endpoint telemetry policy surface"],
    ["ontology_platform", "Ontology platform", "Context and entity data plane"],
    ["data_lake", "Analytics data lake", "Telemetry data plane"],
    ["physical_event_source", "Physical event", "Modeled sensor or table event"],
    ["device_controller", "Device controller", "Physical-to-digital boundary"],
    ["mqtt_gateway", "MQTT gateway", "Telemetry ingress"],
    ["event_stream", "Event stream", "Durable event log"],
    ["event_consumer", "Event consumer", "Deterministic consumer"],
    ["financial_settlement", "Financial settlement", "Settlement boundary"],
    ["vision_analytics", "Vision analysis", "Weak-feature observer only"],
    ["behavioral_auth", "Behavioral auth", "Weak-feature observer only"],
    ["master_state", "Master state", "Canonical-state authority"],
    ["drift_engine", "Drift engine", "Deterministic comparison"],
    ["qa_review", "QA review", "Human decision boundary"],
    ["quorum_member", "Quorum member", "Control consensus member"],
    ["fencing_gateway", "Fencing gateway", "External isolation authority"],
    ["pki", "PKI", "Independent identity authority"],
    ["backup_vault", "Backup vault", "Separate recovery trust domain"],
    ["recovery_test_environment", "Recovery test", "Restore validation target"],
    ["container_registry", "Container registry", "Image supply boundary"],
    ["triage_finding", "Triage finding", "Evidence-backed hypothesis"],
    ["kubernetes_cluster", "Kubernetes cluster", "Authorized assessment target"],
    ["kubernetes_namespace", "K8s namespace", "Assessment scope"],
    ["kubernetes_workload", "K8s workload", "Benign test fixture"],
    ["jumpbox", "Jumpbox", "Operator access plan"],
    ["redirector", "Redirector", "Planning placeholder only"],
    ["teamserver", "Team server", "Planning placeholder only"],
    ["collector", "Collector", "Telemetry collection plan"],
    ["operator", "Operator", "Authorized user identity"],
  ],
};

const servicePresets = [
  { product: "Cisco Secure Firewall", vendor: "Cisco", model: "Secure Firewall 1250", kind: "firewall", service: "NGFW", role: "branch-firewall", ha_mode: "active_passive" },
  { product: "Cisco Secure Firewall", vendor: "Cisco", model: "Secure Firewall 4245", kind: "firewall", service: "NGFW", role: "datacenter-firewall", ha_mode: "active_active" },
  { product: "Cisco Secure Firewall", vendor: "Cisco", model: "Secure Firewall 6170", kind: "firewall", service: "NGFW", role: "high-scale-firewall", ha_mode: "active_active" },
  { product: "Palo Alto NGFW", vendor: "Palo Alto Networks", model: "PA-560", kind: "firewall", service: "NGFW", role: "branch-firewall", ha_mode: "active_passive", adapter_id: "panos" },
  { product: "Palo Alto NGFW", vendor: "Palo Alto Networks", model: "PA-1530-POE", kind: "firewall", service: "NGFW", role: "integrated-branch-firewall", ha_mode: "active_passive", adapter_id: "panos" },
  { product: "FortiGate", vendor: "Fortinet", model: "FortiGate 90G", kind: "firewall", service: "NGFW", role: "branch-firewall", ha_mode: "active_passive" },
  { product: "FortiGate", vendor: "Fortinet", model: "FortiGate 200G", kind: "firewall", service: "NGFW", role: "campus-firewall", ha_mode: "active_active" },
  { product: "FortiGate", vendor: "Fortinet", model: "FortiGate 3800G", kind: "firewall", service: "NGFW", role: "datacenter-firewall", ha_mode: "active_active" },
  { product: "Security Fabric", vendor: "Fortinet", model: "Fortinet Security Fabric", kind: "security_fabric", service: "Security management", role: "security-fabric" },
  { product: "Cisco Network Fabric", vendor: "Cisco", model: "NDFC / ACI", kind: "network_fabric", service: "Network segmentation", role: "network-fabric", adapter_id: "network-fabric" },
  { product: "Microsoft Sentinel", vendor: "Microsoft", model: "Sentinel", kind: "siem", service: "SOC analytics and automation", role: "soc-oracle", adapter_id: "sentinel" },
  { product: "CrowdStrike Falcon", vendor: "CrowdStrike", model: "Falcon", kind: "edr", service: "Endpoint telemetry", role: "endpoint-visibility", adapter_id: "falcon" },
  { product: "Palantir Foundry", vendor: "Palantir", model: "Foundry Ontology", kind: "ontology_platform", service: "Ontology ingest", role: "context-data-plane", adapter_id: "palantir" },
  { product: "Microsoft Fabric", vendor: "Microsoft", model: "Fabric Lakehouse", kind: "data_lake", service: "Analytics data lake", role: "telemetry-data-plane", adapter_id: "microsoft-fabric" },
  { product: "HPE Alletra Storage MP", vendor: "HPE", model: "B10000", kind: "storage_array", service: "Mission-critical block storage", role: "primary-storage", storage_protocol: "NVMe/TCP, FC", replication_role: "primary" },
  { product: "HPE Alletra Storage MP", vendor: "HPE", model: "X10000", kind: "storage_array", service: "Object storage", role: "object-storage", storage_protocol: "S3", replication_role: "primary" },
  { product: "HPE Alletra", vendor: "HPE", model: "5000", kind: "storage_array", service: "Hybrid storage", role: "general-storage", storage_protocol: "FC, iSCSI", replication_role: "backup_replica" },
  { product: "Warm DR Site", vendor: "", model: "", kind: "site", service: "Disaster recovery", role: "dr-site", site_tier: "dr_warm", replication_role: "asynchronous_replica" },
  { product: "Cold DR Site", vendor: "", model: "", kind: "site", service: "Disaster recovery", role: "dr-site", site_tier: "dr_cold", replication_role: "backup_replica" },
  { product: "GREKO Master State", kind: "master_state", service: "Canonical state", role: "authority", plane: "identity_control", authority_role: "canonical_state", canonical_state: "casino-master.json", trust_domain: "greko-control.internal" },
  { product: "GREKO Drift Engine", kind: "drift_engine", service: "Deterministic comparison", role: "drift-detection", plane: "identity_control", authority_role: "comparison", trust_domain: "greko-control.internal" },
  { product: "GREKO QA Review", kind: "qa_review", service: "Human review", role: "human-boundary", plane: "identity_control", authority_role: "human_review", trust_domain: "greko-control.internal" },
  { product: "Vision Weak Feature", kind: "vision_analytics", service: "Vision analytics", role: "observer", plane: "event", output_mode: "weak_feature" },
  { product: "Behavioral Weak Feature", kind: "behavioral_auth", service: "Behavioral analytics", role: "observer", plane: "event", output_mode: "weak_feature" },
  { product: "GREKO Backup Vault", kind: "backup_vault", service: "Offsite backup", role: "recovery-authority", plane: "recovery", trust_domain: "greko-recovery.internal" },
  { product: "RabbitMQ", kind: "message_broker", service: "AMQP", ports: [5671, 5672, 15672], role: "message-broker", plane: "event", queues: ["settlement"] },
  { product: "ActiveMQ / AMQ", kind: "message_broker", service: "JMS / AMQP", ports: [5672, 61616, 8161], role: "message-broker" },
  { product: "IBM MQ", kind: "message_broker", service: "MQ", ports: [1414], role: "message-broker" },
  { product: "IBM DB2", kind: "database", service: "DB2", ports: [50000], role: "relational-database" },
  { product: "CouchDB", kind: "database", service: "HTTP database", ports: [5984, 6984], role: "document-database" },
  { product: "MongoDB", kind: "database", service: "MongoDB", ports: [27017, 27018], role: "document-database" },
  { product: "PostgreSQL", kind: "database", service: "PostgreSQL", ports: [5432], role: "relational-database" },
  { product: "Redis", kind: "database", service: "Redis", ports: [6379], role: "cache-database" },
  { product: "Kafka", kind: "event_stream", service: "Kafka", ports: [9092], role: "durable-event-log", plane: "event", topics: ["casino.events"] },
  { product: "Elasticsearch", kind: "database", service: "HTTP search", ports: [9200], role: "search-database" },
];

const attackVectors = [
  { id: "find-ip", name: "Find Modeled IP Space", mitre: "T1590.005", phase: "Reconnaissance", note: "Inventory public CIDRs and address pools already present in the model.", telemetry: "Compare the modeled range with the approved asset inventory.", fits: (node) => Boolean(node.props.cidr || node.props.address || node.props.exposure === "internet" || ["internet_endpoint", "dns", "nat_gateway"].includes(node.kind)) },
  { id: "port-scan", name: "Port Scan (Synthetic)", mitre: "T1595.001 / T1046", phase: "Reconnaissance / Discovery", note: "Generate a tabletop service-discovery event from modeled ports only.", telemetry: "Review firewall, flow, IDS, and service-discovery alert coverage.", fits: (node) => Boolean(node.props.cidr || (node.props.ports || []).length) },
  { id: "fingerprint", name: "Service Fingerprint", mitre: "T1595.002", phase: "Reconnaissance", note: "Compare modeled product, protocol, and port metadata without connecting.", telemetry: "Verify version ownership, patch evidence, and unexpected management surfaces.", fits: (node) => Boolean(node.props.product || node.props.service || (node.props.ports || []).length) },
  { id: "web-recon", name: "WAR / Web Surface Review", mitre: "T1595.003", phase: "Reconnaissance", note: "Tabletop review for Tomcat WAR, HTTP, API, WAF, and load-balancer surfaces.", telemetry: "Review WAF, reverse-proxy, load-balancer, and application access logs.", fits: (node) => isWebNode(node) },
  { id: "brute-force", name: "Brute Force (Synthetic)", mitre: "T1110.001", phase: "Credential Access", note: "Model an authentication-failure burst; no passwords or logins are attempted.", telemetry: "Validate rate limits, lockout policy, MFA, and authentication-failure alerts.", fits: (node) => hasAuthenticationSurface(node) },
  { id: "ssh", name: "SSH Access Review", mitre: "T1021.004", phase: "Lateral Movement", note: "Eligible only when TCP/22 is explicitly modeled.", telemetry: "Validate bastion policy, key-only authentication, and SSH session logging.", fits: (node) => (node.props.ports || []).includes(22) },
  { id: "rdp", name: "RDP Access Review", mitre: "T1021.001", phase: "Lateral Movement", note: "Eligible only when TCP/3389 is explicitly modeled.", telemetry: "Validate gateway restrictions, MFA, logon telemetry, and session recording.", fits: (node) => (node.props.ports || []).includes(3389) },
  { id: "public-app", name: "Public App Control Test", mitre: "T1190", phase: "Initial Access", note: "Hypothesis-only validation of segmentation and application controls; no exploit is generated.", telemetry: "Review patch ownership, WAF policy, application isolation, and egress restrictions.", fits: (node) => isWebNode(node) && ["internet", "dmz"].includes(node.props.exposure) },
  { id: "broker-review", name: "Broker Management Review", mitre: "T1190 / T1078", phase: "Initial Access", note: "Review modeled RabbitMQ, AMQ, Kafka, or IBM MQ management exposure.", telemetry: "Confirm management-plane isolation, authentication, TLS, and audit logging.", fits: (node) => node.kind === "message_broker" },
  { id: "database-review", name: "Database Boundary Review", mitre: "T1190 / T1078", phase: "Initial Access", note: "Review modeled DB2, MongoDB, CouchDB, and other data-service boundaries.", telemetry: "Confirm application-only ingress, database auditing, encryption, and backup isolation.", fits: (node) => ["database", "cache"].includes(node.kind) },
  { id: "smb-review", name: "SMB and Named-Pipe Review", mitre: "T1021.002 / T1559", phase: "Lateral Movement", note: "Model a tabletop review of SMB shares and named-pipe exposure; no connection is made.", telemetry: "Validate share inventory, SMB signing, admin-share restrictions, and Windows event coverage.", fits: (node) => (node.props.ports || []).includes(445) || ["member_server", "domain_controller", "workstation"].includes(node.kind) },
  { id: "ransomware-recovery", name: "Ransomware Recovery Exercise", mitre: "T1486 / T1490", phase: "Impact / Recovery", note: "Trace a synthetic encryption-impact hypothesis through storage, backup, and restore contracts.", telemetry: "Review file-impact alerts, containment authority, immutable backup evidence, RPO/RTO, and restore-test results.", fits: (node) => ["workstation", "member_server", "domain_controller", "storage_array", "backup_vault", "recovery_test_environment", "object_storage"].includes(node.kind) },
  { id: "container-supply", name: "Container Supply-Chain Review", mitre: "T1610 / T1190", phase: "Execution / Initial Access", note: "Review image provenance and workload admission using modeled metadata only.", telemetry: "Validate signing, admission decisions, registry auditing, workload identity, and network-policy evidence.", fits: (node) => ["container_registry", "kubernetes_cluster", "kubernetes_namespace", "kubernetes_workload"].includes(node.kind) },
  { id: "event-integrity", name: "Event and Settlement Integrity", mitre: "T1565.002", phase: "Impact", note: "Model a transmitted-data manipulation hypothesis without producing or changing messages.", telemetry: "Review schemas, signatures, publisher identity, consumer idempotency, drift evidence, and settlement reconciliation.", fits: (node) => ["mqtt_gateway", "message_broker", "event_stream", "event_consumer", "financial_settlement"].includes(node.kind) },
  { id: "restore-proof", name: "Backup Restore Proof", mitre: "T1490", phase: "Impact / Recovery", note: "Validate that modeled backups have an isolated, observable restore-test contract.", telemetry: "Review backup immutability, trust separation, restore timestamps, integrity checks, and operator sign-off.", fits: (node) => ["backup_vault", "recovery_test_environment", "storage_array", "site"].includes(node.kind) },
  { id: "dos-resilience", name: "DDoS / Slowloris Resilience", mitre: "T1498 / T1499.003", phase: "Impact", note: "Generate only a tabletop capacity and control review; no traffic is sent.", telemetry: "Review rate limiting, connection exhaustion telemetry, upstream protection, autoscaling, and recovery thresholds.", fits: (node) => isWebNode(node) || ["internet_endpoint", "load_balancer", "waf", "firewall", "api_gateway"].includes(node.kind) },
];

const attackCatalogSources = [
  { domain: "enterprise-attack", label: "Enterprise", url: "https://raw.githubusercontent.com/mitre-attack/attack-stix-data/master/enterprise-attack/enterprise-attack.json" },
  { domain: "mobile-attack", label: "Mobile", url: "https://raw.githubusercontent.com/mitre-attack/attack-stix-data/master/mobile-attack/mobile-attack.json" },
  { domain: "ics-attack", label: "ICS", url: "https://raw.githubusercontent.com/mitre-attack/attack-stix-data/master/ics-attack/ics-attack.json" },
];

const friendlyAttackTerms = {
  T1021: ["remote", "remote access", "remote service", "connect", "lateral movement"],
  "T1021.001": ["rdp", "remote desktop", "terminal services", "mstsc", "3389"],
  "T1021.002": ["smb", "windows share", "admin share", "named pipe", "pipe", "445"],
  "T1021.004": ["ssh", "secure shell", "remote terminal", "22"],
  "T1021.005": ["vnc", "remote desktop", "screen sharing"],
  T1046: ["port scan", "ports", "service scan", "network scan", "nmap", "discovery"],
  T1110: ["brute force", "bruteforce", "password guessing", "login spray"],
  "T1110.003": ["password spray", "spraying", "common password"],
  T1190: ["public app", "web exploit", "vulnerable endpoint", "war", "tomcat", "internet facing"],
  T1486: ["cryptolocker", "crypto locker", "ransomware", "encrypt files", "file encryption"],
  T1498: ["ddos", "distributed denial of service", "denial of service", "dos", "flood"],
  "T1498.001": ["ddos", "direct flood", "syn flood", "udp flood"],
  "T1498.002": ["ddos", "reflection", "amplification", "dns amplification"],
  T1499: ["dos", "denial of service", "service outage", "resource exhaustion"],
  "T1499.003": ["slowloris", "slow lawrus", "slow headers", "http exhaustion", "application exhaustion"],
  T1559: ["pipe", "named pipe", "ipc", "inter process communication"],
  "T1559.001": ["powershell", "pwsh", "shell"],
  "T1559.003": ["dcom", "com object", "windows remote"],
  T1595: ["recon", "scan", "probing", "active scan"],
  "T1595.001": ["ip scan", "ping sweep", "cidr scan", "address sweep"],
  "T1595.002": ["vulnerability scan", "vuln scan", "scanner"],
  "T1595.003": ["wordlist", "directory scan", "content discovery", "web scan"],
};

const catalogStorageKey = "redstackpro-attack-catalog-v20";
let attackCatalog = attackVectors.map((vector) => ({ ...vector, domain: "guided", searchText: friendlySearchText(vector) }));
let catalogLoadPromise = null;

function normalizeSearch(value) {
  return String(value || "").toLowerCase().replace(/[^a-z0-9.]+/g, " ").trim();
}

function friendlySearchText(vector) {
  const ids = String(vector.mitre || "").match(/T\d+(?:\.\d+)?/g) || [];
  const aliases = ids.flatMap((id) => friendlyAttackTerms[id] || []);
  return normalizeSearch([vector.name, vector.mitre, vector.phase, vector.note, vector.telemetry, vector.platforms?.join(" "), aliases.join(" ")].join(" "));
}

function stixText(value) {
  return String(value || "").replace(/\[(.*?)\]\([^)]*\)/g, "$1").replace(/[\r\n*_#>`]+/g, " ").replace(/\s+/g, " ").trim();
}

function titleCase(value) {
  return String(value || "").split("-").map((part) => part ? part[0].toUpperCase() + part.slice(1) : "").join(" ");
}

function catalogVectorFromStix(object, source) {
  const reference = (object.external_references || []).find((item) => /^T\d/.test(item.external_id || ""));
  if (!reference) return null;
  const tactics = (object.kill_chain_phases || []).map((item) => titleCase(item.phase_name));
  const vector = {
    id: `${source.domain}:${reference.external_id}`,
    domain: source.domain,
    name: object.name,
    mitre: reference.external_id,
    phase: tactics.join(" / ") || source.label,
    platforms: object.x_mitre_platforms || [],
    note: `Tabletop defensive validation of ${object.name}; no technique is executed.`,
    telemetry: `Review detection, prevention, ownership, and recovery evidence relevant to ${object.name}.`,
    summary: stixText(object.description).slice(0, 220),
    catalog: true,
  };
  vector.searchText = friendlySearchText(vector);
  return vector;
}

function hydrateCatalog(vectors) {
  return vectors.map((vector) => ({ ...vector, searchText: vector.searchText || friendlySearchText(vector) }));
}

async function loadAttackCatalog() {
  if (catalogLoadPromise) return catalogLoadPromise;
  catalogLoadPromise = (async () => {
    try {
      const cached = JSON.parse(localStorage.getItem(catalogStorageKey) || "null");
      if (cached?.length) {
        attackCatalog = [...attackCatalog.filter((vector) => vector.domain === "guided"), ...hydrateCatalog(cached)];
        updateCatalogStatus("ATT&CK catalog restored from local cache", false);
        renderVectorLibrary();
        return;
      }
    } catch (_error) {
      localStorage.removeItem(catalogStorageKey);
    }

    updateCatalogStatus("Loading official Enterprise, Mobile, and ICS ATT&CK data…", false);
    const settled = await Promise.allSettled(attackCatalogSources.map(async (source) => {
      const response = await fetch(source.url);
      if (!response.ok) throw new Error(`${source.label} returned ${response.status}`);
      const bundle = await response.json();
      return (bundle.objects || [])
        .filter((object) => object.type === "attack-pattern" && !object.revoked && !object.x_mitre_deprecated)
        .map((object) => catalogVectorFromStix(object, source))
        .filter(Boolean);
    }));
    const loaded = settled.flatMap((result) => result.status === "fulfilled" ? result.value : []);
    if (loaded.length) {
      attackCatalog = [...attackCatalog.filter((vector) => vector.domain === "guided"), ...hydrateCatalog(loaded)];
      try { localStorage.setItem(catalogStorageKey, JSON.stringify(loaded)); } catch (_error) { /* Cache is optional. */ }
    }
    const failures = settled.filter((result) => result.status === "rejected").length;
    updateCatalogStatus(
      failures ? `${loaded.length} ATT&CK techniques loaded · ${failures} domain(s) unavailable · guided exercises remain usable` : `${loaded.length} official ATT&CK techniques loaded · cached for later sessions`,
      failures > 0,
    );
    renderVectorLibrary();
  })().catch((error) => {
    updateCatalogStatus(`Official catalog unavailable: ${error.message}. Guided exercises remain usable.`, true);
    renderVectorLibrary();
  });
  return catalogLoadPromise;
}

function updateCatalogStatus(message, isError) {
  const status = $("attackCatalogStatus");
  status.textContent = message;
  status.classList.toggle("error", isError);
}

const starter = {
  version: 1,
  name: "Defense Starter",
  mode: "defense",
  provider: "aws",
  nodes: [
    { id: "lab-network", kind: "network", props: { label: "Lab Network" }, position: { x: 80, y: 90 } },
    { id: "dc-1", kind: "domain_controller", props: { label: "Domain Controller", domain: "lab.example", forest: "lab.example" }, position: { x: 355, y: 80 } },
    { id: "workstation-1", kind: "workstation", props: { label: "Workstation", domain: "lab.example" }, position: { x: 355, y: 245 } },
  ],
  edges: [
    { from: "lab-network", to: "dc-1", kind: "network_reachability" },
    { from: "lab-network", to: "workstation-1", kind: "network_reachability" },
    { from: "workstation-1", to: "dc-1", kind: "domain_join" },
  ],
  metadata: { purpose: "Authorized isolated lab planning" },
};

let topology = structuredClone(starter);
let selectedId = null;
let connectSource = null;
let connectMode = false;
let dragState = null;
let validationTimer = null;
let examples = new Map();
let benchMode = false;
let draggedVectorId = null;
let simulationSteps = [];
let viewState = { x: 0, y: 0, scale: 1 };
let panState = null;
let suppressCanvasClick = false;

const $ = (id) => document.getElementById(id);
const canvas = $("canvas");
const canvasViewport = $("canvasViewport");

function slug(value) {
  return value.toLowerCase().trim().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "node";
}

function nextId(kind) {
  const base = slug(kind);
  let index = 1;
  while (topology.nodes.some((node) => node.id === `${base}-${index}`)) index += 1;
  return `${base}-${index}`;
}

function icon(kind) {
  return kind.split("_").map((part) => part[0]).join("").slice(0, 2).toUpperCase();
}

function labelFor(kind) {
  const entry = [...palettes.defense, ...palettes.offense].find(([key]) => key === kind);
  return entry ? entry[1] : kind.replaceAll("_", " ");
}

function renderPalette() {
  const groups = new Map();
  for (const item of palettes[topology.mode]) {
    const category = nodeCategory(item[0]);
    if (!groups.has(category)) groups.set(category, []);
    groups.get(category).push(item);
  }
  $("paletteNodes").replaceChildren(...[...groups.entries()].map(([category, items], groupIndex) => {
    const details = document.createElement("details");
    details.className = "palette-group";
    details.open = groupIndex < 2;
    const summary = document.createElement("summary");
    summary.innerHTML = `<span>${category}</span><small>${items.length}</small>`;
    const list = document.createElement("div");
    list.className = "palette-group-items";
    list.append(...items.map(([kind, label, note]) => {
    const button = document.createElement("button");
    button.className = "palette-item";
    button.innerHTML = `<i>${icon(kind)}</i><div><span>${label}</span><small>${note}</small></div>`;
    button.addEventListener("click", () => addNode(kind));
    return button;
    }));
    details.append(summary, list);
    return details;
  }));
}

function nodeCategory(kind) {
  if (["network", "internet_endpoint", "nat_gateway", "dmz", "firewall", "security_fabric", "network_fabric", "site", "load_balancer", "dns", "waf", "vpn_gateway", "api_gateway"].includes(kind)) return "Edge, Network & Sites";
  if (["application", "container_registry"].includes(kind)) return "Applications & Supply";
  if (["message_broker", "database", "cache", "object_storage", "storage_array", "ontology_platform", "data_lake"].includes(kind)) return "Data, Storage & Context";
  if (["physical_event_source", "device_controller", "mqtt_gateway", "event_stream", "event_consumer", "financial_settlement", "vision_analytics", "behavioral_auth"].includes(kind)) return "GREKO Event Federation";
  if (["master_state", "drift_engine", "qa_review", "quorum_member", "fencing_gateway", "pki"].includes(kind)) return "GREKO Identity & Control";
  if (["backup_vault", "recovery_test_environment"].includes(kind)) return "GREKO Recovery";
  if (kind.startsWith("kubernetes_")) return "Kubernetes";
  if (["domain_controller", "member_server", "workstation", "identity_provider", "secrets_vault", "siem", "edr"].includes(kind)) return "Identity, SOC & Endpoint";
  if (kind === "triage_finding") return "Evidence & Triage";
  return "Exercise Planning";
}

function isWebNode(node) {
  const ports = node.props.ports || [];
  return ports.some((port) => [80, 443, 8080, 8443, 8000].includes(port))
    || ["application", "api_gateway", "waf", "load_balancer"].includes(node.kind)
    || /tomcat|http|https|web|api/i.test(`${node.props.product || ""} ${node.props.service || ""}`);
}

function hasAuthenticationSurface(node) {
  const authPorts = new Set([22, 80, 88, 389, 443, 445, 1414, 3389, 50000, 5672, 8161, 15672]);
  return (node.props.ports || []).some((port) => authPorts.has(port))
    || ["identity_provider", "jumpbox", "vpn_gateway", "application", "message_broker", "database"].includes(node.kind);
}

function vectorById(id) {
  return attackCatalog.find((vector) => vector.id === id);
}

function vectorFitsNode(vector, node) {
  if (!vector || !node) return false;
  if (typeof vector.fits === "function") return Boolean(vector.fits(node));
  const broadInfrastructure = new Set(["network", "internet_endpoint", "nat_gateway", "dmz", "firewall", "security_fabric", "network_fabric", "site", "load_balancer", "dns", "waf", "vpn_gateway", "api_gateway", "application", "message_broker", "database", "cache", "object_storage", "storage_array", "ontology_platform", "data_lake", "physical_event_source", "device_controller", "mqtt_gateway", "event_stream", "event_consumer", "financial_settlement", "vision_analytics", "behavioral_auth", "master_state", "drift_engine", "qa_review", "quorum_member", "fencing_gateway", "pki", "backup_vault", "recovery_test_environment", "identity_provider", "secrets_vault", "siem", "edr", "container_registry", "kubernetes_cluster", "kubernetes_namespace", "kubernetes_workload", "domain_controller", "member_server", "workstation", "jumpbox", "collector"]);
  if (vector.domain === "mobile-attack") return ["application", "api_gateway", "identity_provider", "internet_endpoint", "network", "workstation", "siem"].includes(node.kind);
  if (vector.domain === "ics-attack") return broadInfrastructure.has(node.kind) && !["operator", "redirector", "teamserver"].includes(node.kind);
  if (vector.mitre === "T1021.001") return (node.props.ports || []).includes(3389) || ["domain_controller", "member_server", "workstation"].includes(node.kind);
  if (vector.mitre === "T1021.004") return (node.props.ports || []).includes(22) || ["jumpbox", "member_server", "application", "kubernetes_workload"].includes(node.kind);
  if (["T1498", "T1498.001", "T1498.002", "T1499", "T1499.003"].includes(vector.mitre)) return ["internet_endpoint", "nat_gateway", "firewall", "load_balancer", "waf", "api_gateway", "application", "network"].includes(node.kind);
  if (vector.mitre === "T1486") return ["workstation", "member_server", "domain_controller", "database", "object_storage", "application"].includes(node.kind);
  return broadInfrastructure.has(node.kind);
}

function compatibilityCopy(vector, selected, compatible) {
  if (!selected) return "Select a topology node to enable Add; drag remains available after selection.";
  if (compatible) return `Compatible now with ${selected.props.label || selected.id}.`;
  if (vector.domain === "mobile-attack") return "Requires a modeled mobile-facing app, identity, endpoint, or network surface.";
  if (vector.domain === "ics-attack") return "Requires a modeled infrastructure or industrial-control surface.";
  return "The selected node's modeled kind, exposure, or ports do not satisfy this exercise.";
}

function vectorMatches(vector, query) {
  const terms = normalizeSearch(query).split(" ").filter(Boolean);
  return terms.every((term) => vector.searchText.includes(term));
}

function vectorCard(vector, selected) {
  const compatible = !selected || vectorFitsNode(vector, selected);
  const card = document.createElement("div");
  card.className = `vector-card${compatible ? "" : " incompatible"}`;
  card.draggable = Boolean(selected && compatible);
  card.dataset.vectorId = vector.id;
  const title = document.createElement("strong"); title.textContent = vector.name;
  const mitre = document.createElement("span"); mitre.textContent = `${vector.mitre} · ${vector.phase}`;
  const note = document.createElement("small"); note.textContent = vector.summary || vector.note;
  const compatibility = document.createElement("small"); compatibility.className = "compatibility"; compatibility.textContent = compatibilityCopy(vector, selected, compatible);
  const add = document.createElement("button"); add.type = "button"; add.textContent = selected ? "Add to selected node" : "Select a node first"; add.disabled = !selected || !compatible;
  add.addEventListener("click", () => queueVector(vector.id, selected.id));
  card.append(title, mitre, note, compatibility, add);
  card.addEventListener("dragstart", (event) => {
    draggedVectorId = vector.id;
    event.dataTransfer.effectAllowed = "copy";
    event.dataTransfer.setData("text/plain", vector.id);
    applyVectorCompatibility(vector.id);
  });
  card.addEventListener("dragend", clearVectorCompatibility);
  return card;
}

function renderVectorDomain(domain, inputId, cardsId, countId) {
  const selected = topology.nodes.find((node) => node.id === selectedId);
  const query = $(inputId).value;
  const compatibleOnly = $("compatibleOnly").checked;
  const domainVectors = attackCatalog.filter((vector) => vector.domain === domain);
  const matches = domainVectors.filter((vector) => vectorMatches(vector, query) && (!compatibleOnly || (selected && vectorFitsNode(vector, selected))));
  const limit = query ? 100 : 24;
  const visible = matches.slice(0, limit);
  $(countId).textContent = query || compatibleOnly ? `${visible.length} of ${matches.length}` : `${visible.length} of ${domainVectors.length}`;
  if (!visible.length) {
    const empty = document.createElement("div"); empty.className = "vector-empty";
    empty.textContent = compatibleOnly && !selected ? "Select a node to calculate compatible techniques." : "No matching techniques. Try an ATT&CK ID, product, protocol, plain-language term, or alias.";
    $(cardsId).replaceChildren(empty);
    return;
  }
  $(cardsId).replaceChildren(...visible.map((vector) => vectorCard(vector, selected)));
}

function renderVectorLibrary() {
  renderVectorDomain("guided", "guidedVectorSearch", "guidedVectorCards", "guidedCount");
  renderVectorDomain("enterprise-attack", "enterpriseVectorSearch", "enterpriseVectorCards", "enterpriseCount");
  renderVectorDomain("mobile-attack", "mobileVectorSearch", "mobileVectorCards", "mobileCount");
  renderVectorDomain("ics-attack", "icsVectorSearch", "icsVectorCards", "icsCount");
}

function applyVectorCompatibility(vectorId) {
  const vector = vectorById(vectorId);
  document.querySelectorAll(".canvas-node").forEach((element) => {
    const node = topology.nodes.find((item) => item.id === element.dataset.id);
    element.classList.toggle("vector-compatible", vectorFitsNode(vector, node));
    element.classList.toggle("vector-incompatible", !vectorFitsNode(vector, node));
  });
}

function clearVectorCompatibility() {
  draggedVectorId = null;
  document.querySelectorAll(".canvas-node").forEach((element) => element.classList.remove("vector-compatible", "vector-incompatible"));
}

function queueVector(vectorId, nodeId) {
  const vector = vectorById(vectorId);
  const node = topology.nodes.find((item) => item.id === nodeId);
  if (!vectorFitsNode(vector, node)) return;
  if (!simulationSteps.some((step) => step.vectorId === vectorId && step.nodeId === nodeId)) {
    simulationSteps.push({ vectorId, nodeId });
  }
  selectedId = nodeId;
  clearVectorCompatibility();
  render();
}

function renderVectorQueue() {
  $("runVectorBench").disabled = simulationSteps.length === 0;
  $("compileScenario").disabled = simulationSteps.length === 0;
  $("downloadScenario").disabled = simulationSteps.length === 0;
  if (!simulationSteps.length) {
    $("vectorQueue").innerHTML = '<div class="empty-copy">No vectors queued.</div>';
    return;
  }
  $("vectorQueue").replaceChildren(...simulationSteps.map((step, index) => {
    const vector = vectorById(step.vectorId);
    const node = topology.nodes.find((item) => item.id === step.nodeId);
    const element = document.createElement("div"); element.className = "queued-vector";
    const title = document.createElement("strong"); title.textContent = `${index + 1}. ${vector?.name || step.vectorId}`;
    const target = document.createElement("small"); target.textContent = `Target: ${node?.props.label || step.nodeId}`;
    element.append(title, target);
    return element;
  }));
}

function toggleVectorBench() {
  benchMode = !benchMode;
  $("infrastructureLibrary").hidden = benchMode;
  $("vectorLibrary").hidden = !benchMode;
  $("vectorBenchButton").classList.toggle("active", benchMode);
  $("vectorBenchButton").textContent = benchMode ? "Exit Vector Bench" : "Vector Bench";
  clearVectorCompatibility();
  render();
  if (benchMode) loadAttackCatalog();
}

function controlCoverage(vector, node) {
  const hasSiem = topology.nodes.some((item) => item.kind === "siem" || item.kind === "collector");
  const hasFirewall = topology.nodes.some((item) => item.kind === "firewall");
  const hasWaf = topology.nodes.some((item) => item.kind === "waf");
  let score = hasSiem ? 1 : 0;
  if (["port-scan", "find-ip", "ssh", "rdp"].includes(vector.id) && hasFirewall) score += 1;
  if (/T1046|T1595|T1021/.test(vector.mitre) && hasFirewall) score += 1;
  if (["web-recon", "public-app", "brute-force"].includes(vector.id) && hasWaf) score += 1;
  if (/T1190|T1498|T1499/.test(vector.mitre) && hasWaf) score += 1;
  if (node.props.notes) score += 1;
  return Math.min(score, 3);
}

function runVectorSimulation() {
  const results = simulationSteps.map((step) => {
    const vector = vectorById(step.vectorId);
    const node = topology.nodes.find((item) => item.id === step.nodeId);
    return { vector, node, score: controlCoverage(vector, node) };
  }).filter((item) => item.vector && item.node);
  const total = results.reduce((sum, item) => sum + item.score, 0);
  const possible = results.length * 3;
  $("vectorSummary").textContent = `${results.length} synthetic vector(s) · modeled control coverage ${total}/${possible || 0} · zero live actions`;
  $("vectorResults").replaceChildren(...results.map(({ vector, node, score }) => {
    const element = document.createElement("div"); element.className = "vector-result";
    const heading = document.createElement("strong"); heading.textContent = `${vector.name} → ${node.props.label || node.id}`;
    const synthetic = document.createElement("small"); synthetic.className = "synthetic"; synthetic.textContent = `SYNTHETIC · ${vector.mitre} · COVERAGE ${score}/3`;
    const observation = document.createElement("span"); observation.textContent = vector.note;
    const detail = document.createElement("small"); detail.textContent = `${vector.telemetry} Evidence basis: kind=${node.kind}, exposure=${node.props.exposure || "unassessed"}, ports=${(node.props.ports || []).join("/") || "not recorded"}.`;
    element.append(heading, synthetic, observation, detail);
    return element;
  }));
  $("vectorDialog").showModal();
}

function killChainStage(vector) {
  const phase = `${vector.phase} ${vector.name}`.toLowerCase();
  if (/recon|discover|scan|fingerprint/.test(phase)) return "recon";
  if (/initial access|exploit|credential|brute/.test(phase)) return "exploitation";
  if (/command|control/.test(phase)) return "command_and_control";
  if (/delivery/.test(phase)) return "delivery";
  if (/install|persist/.test(phase)) return "installation";
  return "actions_on_objectives";
}

function capabilityRequirementsForVector(vector) {
  const requirements = [{ capability: "detection_analytics", required: false }];
  if (/T1021|T1046|T1190|T1498|T1499|T1595/.test(vector.mitre)) {
    requirements.push({ capability: "network_policy", required: false });
  }
  if (/T1021|T1110|T1486|credential|endpoint/i.test(`${vector.mitre} ${vector.phase} ${vector.name}`)) {
    requirements.push({ capability: "endpoint_telemetry", required: false });
  }
  return requirements;
}

function scenarioFromBench() {
  return {
    version: 1,
    id: `${slug(topology.name)}-vector-bench`,
    name: `${topology.name} Vector Bench`,
    target_range: slug(topology.name),
    steps: simulationSteps.map((step, index) => {
      const vector = vectorById(step.vectorId);
      const node = topology.nodes.find((item) => item.id === step.nodeId);
      const technique = String(vector?.mitre || "T0000").match(/T\d+(?:\.\d+)?/)?.[0] || "T0000";
      return {
        id: `${String(index + 1).padStart(2, "0")}-${slug(vector?.name || step.vectorId)}-${slug(step.nodeId)}`,
        stage: killChainStage(vector || { phase: "", name: "" }),
        technique,
        targets: [step.nodeId],
        action: { runner: "tabletop", test_id: `${technique}-review` },
        requires: { node_kinds: node ? [node.kind] : [], network_paths: [], capabilities: capabilityRequirementsForVector(vector || { mitre: "", phase: "", name: "" }) },
        telemetry: vector ? [vector.telemetry] : [],
        detection: `sigma/${slug(vector?.name || step.vectorId)}.yml`,
        notes: vector?.note || "Synthetic review-only scenario step.",
      };
    }),
    metadata: { execution: "disabled", source: "redStackPro Vector Bench" },
  };
}

function downloadScenario() {
  const scenario = scenarioFromBench();
  const blob = new Blob([`${JSON.stringify(scenario, null, 2)}\n`], { type: "application/json" });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `${scenario.id}.json`;
  link.click();
  URL.revokeObjectURL(link.href);
}

function showCompileOutput(output, summary) {
  $("compileSummary").textContent = summary;
  const preview = $("filePreview");
  $("fileList").replaceChildren(...output.files.map((file) => {
    const button = document.createElement("button");
    button.textContent = file.path;
    button.addEventListener("click", () => { preview.textContent = file.content; });
    return button;
  }));
  preview.textContent = output.files[0]?.content || "No files generated.";
  $("compileDialog").showModal();
}

function applyViewTransform() {
  canvasViewport.style.transform = `translate(${viewState.x}px, ${viewState.y}px) scale(${viewState.scale})`;
  canvas.style.backgroundPosition = `${viewState.x}px ${viewState.y}px`;
  $("viewScale").textContent = `${Math.round(viewState.scale * 100)}%`;
}

function topologyBounds() {
  if (!topology.nodes.length) return null;
  const positions = topology.nodes.map((node) => node.position || { x: 0, y: 0 });
  const minX = Math.min(...positions.map((point) => point.x));
  const minY = Math.min(...positions.map((point) => point.y));
  const maxX = Math.max(...positions.map((point) => point.x + 176));
  const maxY = Math.max(...positions.map((point) => point.y + 82));
  return { minX, minY, maxX, maxY, width: Math.max(1, maxX - minX), height: Math.max(1, maxY - minY) };
}

function fitTopology() {
  const bounds = topologyBounds();
  if (!bounds || !canvas.clientWidth || !canvas.clientHeight) {
    viewState = { x: 0, y: 0, scale: 1 };
    applyViewTransform();
    return;
  }
  const padding = 72;
  const availableWidth = Math.max(120, canvas.clientWidth - padding * 2);
  const availableHeight = Math.max(120, canvas.clientHeight - padding * 2);
  const scale = Math.min(1.2, Math.max(0.28, Math.min(availableWidth / bounds.width, availableHeight / bounds.height)));
  viewState = {
    scale,
    x: (canvas.clientWidth - bounds.width * scale) / 2 - bounds.minX * scale,
    y: (canvas.clientHeight - bounds.height * scale) / 2 - bounds.minY * scale,
  };
  applyViewTransform();
}

function centerSelectedNode() {
  const node = topology.nodes.find((item) => item.id === selectedId);
  if (!node) { fitTopology(); return; }
  const position = node.position || { x: 0, y: 0 };
  viewState.x = canvas.clientWidth / 2 - (position.x + 88) * viewState.scale;
  viewState.y = canvas.clientHeight / 2 - (position.y + 41) * viewState.scale;
  applyViewTransform();
}

function panMap(dx, dy) {
  viewState.x += dx;
  viewState.y += dy;
  applyViewTransform();
}

function zoomMap(factor, clientX = canvas.getBoundingClientRect().left + canvas.clientWidth / 2, clientY = canvas.getBoundingClientRect().top + canvas.clientHeight / 2) {
  const rect = canvas.getBoundingClientRect();
  const anchorX = clientX - rect.left;
  const anchorY = clientY - rect.top;
  const nextScale = Math.min(1.8, Math.max(0.28, viewState.scale * factor));
  const worldX = (anchorX - viewState.x) / viewState.scale;
  const worldY = (anchorY - viewState.y) / viewState.scale;
  viewState.x = anchorX - worldX * nextScale;
  viewState.y = anchorY - worldY * nextScale;
  viewState.scale = nextScale;
  applyViewTransform();
}

function beginCanvasPan(event) {
  if (event.button !== 0 && event.button !== 1) return;
  if (event.target.closest(".canvas-node")) return;
  panState = { pointerX: event.clientX, pointerY: event.clientY, originX: viewState.x, originY: viewState.y, moved: false };
  canvas.classList.add("panning");
  canvas.setPointerCapture(event.pointerId);
}

function moveCanvasPan(event) {
  if (!panState) return;
  const dx = event.clientX - panState.pointerX;
  const dy = event.clientY - panState.pointerY;
  panState.moved ||= Math.abs(dx) + Math.abs(dy) > 3;
  viewState.x = panState.originX + dx;
  viewState.y = panState.originY + dy;
  applyViewTransform();
}

function endCanvasPan(event) {
  if (!panState) return;
  suppressCanvasClick = panState.moved;
  panState = null;
  canvas.classList.remove("panning");
  if (canvas.hasPointerCapture(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
}

async function compileScenarioPreview() {
  if (!simulationSteps.length) return;
  $("compileScenario").disabled = true;
  try {
    const response = await fetch("/api/compile-scenario", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ topology, scenario: scenarioFromBench() }),
    });
    const output = await response.json();
    if (!response.ok) throw new Error(output.error || `Request failed (${response.status})`);
    const capabilities = output.capability_resolution;
    showCompileOutput(output, `${output.files.length} topology + scenario files · ${output.scenario.steps.length} validated steps · ${capabilities.bindings.length} capability binding(s) · ${capabilities.diagnostics.length} capability notice(s) · nothing executed`);
  } catch (error) {
    showDiagnostics([{ severity: "error", code: "scenario_compile", message: error.message }]);
  } finally {
    $("compileScenario").disabled = false;
  }
}

function addNode(kind) {
  const count = topology.nodes.length;
  const id = nextId(kind);
  const centerX = (canvas.clientWidth / 2 - viewState.x) / viewState.scale;
  const centerY = (canvas.clientHeight / 2 - viewState.y) / viewState.scale;
  topology.nodes.push({
    id,
    kind,
    props: { label: labelFor(kind) },
    position: { x: Math.max(0, centerX - 88 + (count % 3) * 24), y: Math.max(0, centerY - 41 + (count % 3) * 24) },
  });
  selectedId = id;
  render();
  scheduleValidation();
}

function addService() {
  const preset = servicePresets[Number($("servicePreset").value)];
  if (!preset) return;
  const count = topology.nodes.length;
  const id = nextId(preset.product);
  const props = { label: preset.model ? `${preset.product} ${preset.model}` : preset.product, product: preset.product, service: preset.service, ports: preset.ports, role: preset.role, exposure: "internal", criticality: "high" };
  ["vendor", "model", "ha_mode", "site_tier", "replication_role", "storage_protocol", "adapter_id", "plane", "topics", "queues", "output_mode", "authority_role", "canonical_state", "quorum_group", "trust_domain"].forEach((field) => {
    if (preset[field]) props[field] = preset[field];
  });
  const centerX = (canvas.clientWidth / 2 - viewState.x) / viewState.scale;
  const centerY = (canvas.clientHeight / 2 - viewState.y) / viewState.scale;
  topology.nodes.push({ id, kind: preset.kind, props, position: { x: Math.max(0, centerX - 88 + (count % 3) * 24), y: Math.max(0, centerY - 41 + (count % 3) * 24) } });
  selectedId = id;
  render(); scheduleValidation();
}

function nodeElement(node) {
  const element = document.createElement("div");
  element.className = "canvas-node";
  element.dataset.id = node.id;
  if (selectedId === node.id) element.classList.add("selected");
  if (benchMode && selectedId === node.id) element.classList.add("vector-target");
  if (connectSource === node.id) element.classList.add("connect-source");
  const position = node.position || { x: 40, y: 40 };
  element.style.left = `${position.x}px`;
  element.style.top = `${position.y}px`;
  element.innerHTML = `<span class="node-icon">${icon(node.kind)}</span><div><strong></strong><small></small></div><em>${node.kind.replaceAll("_", " ")}</em>`;
  element.querySelector("strong").textContent = node.props.label || node.id;
  element.querySelector("small").textContent = node.props.cidr || node.props.domain || (node.props.instance_count ? `${node.props.instance_count} instances` : node.id);
  element.addEventListener("pointerdown", (event) => beginDrag(event, node));
  element.addEventListener("click", (event) => {
    event.stopPropagation();
    if (connectMode) selectConnection(node.id);
    else { selectedId = node.id; render(); }
  });
  element.addEventListener("dragover", (event) => {
    if (!benchMode || !vectorFitsNode(vectorById(draggedVectorId), node)) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = "copy";
  });
  element.addEventListener("drop", (event) => {
    event.preventDefault();
    const vectorId = event.dataTransfer.getData("text/plain") || draggedVectorId;
    queueVector(vectorId, node.id);
  });
  return element;
}

function beginDrag(event, node) {
  if (connectMode || event.button !== 0) return;
  const position = node.position || { x: 0, y: 0 };
  dragState = { id: node.id, originX: position.x, originY: position.y, pointerX: event.clientX, pointerY: event.clientY };
  event.currentTarget.setPointerCapture(event.pointerId);
  event.currentTarget.addEventListener("pointermove", dragNode);
  event.currentTarget.addEventListener("pointerup", endDrag, { once: true });
}

function dragNode(event) {
  if (!dragState) return;
  const node = topology.nodes.find((item) => item.id === dragState.id);
  node.position = {
    x: Math.max(0, dragState.originX + (event.clientX - dragState.pointerX) / viewState.scale),
    y: Math.max(0, dragState.originY + (event.clientY - dragState.pointerY) / viewState.scale),
  };
  event.currentTarget.style.left = `${node.position.x}px`;
  event.currentTarget.style.top = `${node.position.y}px`;
  renderEdges();
}

function endDrag(event) {
  event.currentTarget.removeEventListener("pointermove", dragNode);
  dragState = null;
  scheduleValidation();
}

function selectConnection(id) {
  if (!connectSource) {
    connectSource = id;
    render();
    return;
  }
  if (connectSource !== id) {
    const edge = { from: connectSource, to: id, kind: $("edgeKind").value };
    const exists = topology.edges.some((candidate) => candidate.from === edge.from && candidate.to === edge.to && candidate.kind === edge.kind);
    if (!exists) topology.edges.push(edge);
  }
  connectSource = null;
  connectMode = false;
  $("connectButton").textContent = "Connect nodes";
  render();
  scheduleValidation();
}

function renderEdges() {
  const svg = $("edges");
  svg.replaceChildren();
  for (const edge of topology.edges) {
    const from = topology.nodes.find((node) => node.id === edge.from);
    const to = topology.nodes.find((node) => node.id === edge.to);
    if (!from || !to) continue;
    const a = from.position || { x: 0, y: 0 };
    const b = to.position || { x: 0, y: 0 };
    const x1 = a.x + 88, y1 = a.y + 36, x2 = b.x + 88, y2 = b.y + 36;
    const line = document.createElementNS("http://www.w3.org/2000/svg", "line");
    line.setAttribute("x1", x1); line.setAttribute("y1", y1); line.setAttribute("x2", x2); line.setAttribute("y2", y2);
    svg.append(line);
    const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
    text.setAttribute("x", (x1 + x2) / 2 + 5); text.setAttribute("y", (y1 + y2) / 2 - 6);
    text.textContent = edge.kind.replaceAll("_", " ");
    svg.append(text);
  }
}

function renderInspector() {
  const node = topology.nodes.find((item) => item.id === selectedId);
  $("inspectorEmpty").hidden = Boolean(node);
  $("inspectorForm").hidden = !node;
  if (!node) return;
  $("nodeId").value = node.id;
  $("nodeLabel").value = node.props.label || "";
  $("nodeDomain").value = node.props.domain || "";
  $("nodeForest").value = node.props.forest || "";
  $("nodeRole").value = node.props.role || "";
  $("nodeProduct").value = node.props.product || "";
  $("nodeVendor").value = node.props.vendor || "";
  $("nodeModel").value = node.props.model || "";
  $("nodeAdapterId").value = node.props.adapter_id || "";
  $("nodePlane").value = node.props.plane || "";
  $("nodeTopics").value = (node.props.topics || []).join(", ");
  $("nodeQueues").value = (node.props.queues || []).join(", ");
  $("nodeOutputMode").value = node.props.output_mode || "";
  $("nodeAuthorityRole").value = node.props.authority_role || "";
  $("nodeCanonicalState").value = node.props.canonical_state || "";
  $("nodeQuorumGroup").value = node.props.quorum_group || "";
  $("nodeTrustDomain").value = node.props.trust_domain || "";
  $("nodeHaMode").value = node.props.ha_mode || "";
  $("nodeSiteTier").value = node.props.site_tier || "";
  $("nodeReplicationRole").value = node.props.replication_role || "";
  $("nodeStorageProtocol").value = node.props.storage_protocol || "";
  $("nodeService").value = node.props.service || "";
  $("nodePorts").value = (node.props.ports || []).join(", ");
  $("nodeExposure").value = node.props.exposure || "";
  $("nodeZone").value = node.props.zone || "";
  $("nodeCidr").value = node.props.cidr || "";
  $("nodeAddress").value = node.props.address || "";
  $("nodeNatMapping").value = node.props.nat_mapping || "";
  $("nodeInstanceCount").value = node.props.instance_count || "";
  $("nodeEnvironment").value = node.props.environment || "";
  $("nodeAvailabilityZone").value = node.props.availability_zone || "";
  $("nodeCriticality").value = node.props.criticality || "";
  $("nodeValidationStatus").value = node.props.validation_status || "";
  const selectedTechniques = new Set(node.props.mitre_techniques || []);
  [...$("nodeMitre").options].forEach((option) => { option.selected = selectedTechniques.has(option.value); });
  $("nodeKillChain").value = node.props.kill_chain_phase || "";
  $("nodeNotes").value = node.props.notes || "";
  $("nodeAccess").value = node.props.access_mode || "";
  $("nodeOperators").value = (node.props.operators || []).join(", ");
  $("accessModeLabel").textContent = topology.mode === "defense" ? "Defender access" : "Operator access";
  $("operatorsLabel").textContent = topology.mode === "defense" ? "SOC analysts" : "Operators";
  $("nodeOperators").placeholder = topology.mode === "defense" ? "analyst-a, analyst-b" : "operator-a, operator-b";
}

function render() {
  $("mode").value = topology.mode;
  $("provider").value = topology.provider;
  $("topologyName").value = topology.name;
  $("accessModeLabel").textContent = topology.mode === "defense" ? "Defender access" : "Operator access";
  $("operatorsLabel").textContent = topology.mode === "defense" ? "SOC analysts" : "Operators";
  $("nodeOperators").placeholder = topology.mode === "defense" ? "analyst-a, analyst-b" : "operator-a, operator-b";
  renderPalette();
  canvasViewport.querySelectorAll(".canvas-node").forEach((element) => element.remove());
  topology.nodes.forEach((node) => canvasViewport.append(nodeElement(node)));
  $("emptyState").hidden = topology.nodes.length > 0;
  $("canvasStatus").textContent = `${topology.nodes.length} nodes · ${topology.edges.length} edges`;
  renderEdges();
  renderInspector();
  if (benchMode) renderVectorLibrary();
  renderVectorQueue();
  applyViewTransform();
}

function updateSelected(field, value) {
  const node = topology.nodes.find((item) => item.id === selectedId);
  if (!node) return;
  if (value === "" || (Array.isArray(value) && value.length === 0)) delete node.props[field];
  else node.props[field] = value;
  render();
  scheduleValidation();
}

async function post(path) {
  const response = await fetch(path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(topology) });
  const payload = await response.json();
  if (!response.ok) throw new Error(payload.error || `Request failed (${response.status})`);
  return payload;
}

function scheduleValidation() {
  clearTimeout(validationTimer);
  validationTimer = setTimeout(validate, 280);
}

async function validate() {
  try {
    const output = await post("/api/validate");
    showDiagnostics(output.validation.diagnostics || []);
  } catch (error) {
    showDiagnostics([{ severity: "error", code: "request", message: error.message }]);
  }
}

function showDiagnostics(diagnostics) {
  const errors = diagnostics.filter((item) => item.severity === "error").length;
  const warnings = diagnostics.filter((item) => item.severity === "warning").length;
  const badge = $("validationBadge");
  badge.className = `badge ${errors ? "error" : warnings ? "warning" : "valid"}`;
  badge.textContent = errors ? `${errors} error${errors === 1 ? "" : "s"}` : warnings ? `${warnings} warning${warnings === 1 ? "" : "s"}` : "Valid";
  document.querySelectorAll(".canvas-node").forEach((node) => node.classList.remove("invalid"));
  diagnostics.forEach((item) => {
    if (item.entity) document.querySelector(`.canvas-node[data-id="${CSS.escape(item.entity)}"]`)?.classList.add("invalid");
  });
  if (!diagnostics.length) {
    $("diagnostics").innerHTML = '<div class="empty-copy">No validation findings.</div>';
    return;
  }
  $("diagnostics").replaceChildren(...diagnostics.map((item) => {
    const element = document.createElement("div");
    element.className = `diagnostic ${item.severity}`;
    const title = document.createElement("strong"); title.textContent = `${item.severity} · ${item.code}`;
    const message = document.createElement("span"); message.textContent = item.message;
    element.append(title, message);
    return element;
  }));
}

async function compilePreview() {
  $("compileButton").disabled = true;
  try {
    if (simulationSteps.length) {
      const response = await fetch("/api/compile-scenario", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ topology, scenario: scenarioFromBench() }),
      });
      const output = await response.json();
      if (!response.ok) throw new Error(output.error || `Request failed (${response.status})`);
      showDiagnostics([...(output.topology_validation?.diagnostics || []), ...(output.scenario_validation?.diagnostics || [])]);
      showCompileOutput(output, `${output.files.length} topology + Vector Bench files · ${output.scenario.steps.length} ordered step(s) · Sigma + Navigator + scenario contracts · nothing executed`);
      return;
    }
    const output = await post("/api/compile");
    showDiagnostics(output.validation.diagnostics || []);
    showCompileOutput(output, `${output.files.length} deterministic files · ${output.graph.nodes.length} nodes · nothing written or deployed`);
  } catch (error) {
    showDiagnostics([{ severity: "error", code: "compile", message: error.message }]);
  } finally {
    $("compileButton").disabled = false;
  }
}

async function analyzeModel() {
  $("reconButton").disabled = true;
  try {
    const report = await post("/api/recon");
    $("reconSummary").textContent = `${report.analyzed_nodes} node groups · ${report.modeled_instances} modeled instances · ${report.cidr_blocks} CIDRs · ${report.paths.length} probable path(s) · ${report.findings.length} findings · offline only`;
    const items = [];
    for (const path of report.paths) {
      const element = document.createElement("div"); element.className = "recon-path";
      element.textContent = `PROBABLE PATH  ${path.nodes.join("  →  ")}`; items.push(element);
    }
    for (const finding of report.findings) {
      const element = document.createElement("div"); element.className = `recon-finding ${finding.severity}`;
      const title = document.createElement("strong"); title.textContent = `${finding.severity.toUpperCase()} · ${finding.node_id} · ${finding.title}`;
      const evidence = document.createElement("span"); evidence.textContent = finding.evidence;
      const detail = document.createElement("small"); detail.textContent = `${finding.hypothesis} Defensive next step: ${finding.defensive_action} MITRE: ${finding.mitre_techniques.join(", ")}.`;
      element.append(title, evidence, detail); items.push(element);
    }
    if (!items.length) { const empty = document.createElement("div"); empty.className = "empty-copy"; empty.textContent = "No modeled paths or triage findings. Add an Internet edge and routes to analyze exposure hypotheses."; items.push(empty); }
    $("reconResults").replaceChildren(...items);
    $("reconDialog").showModal();
  } catch (error) {
    showDiagnostics([{ severity: "error", code: "recon", message: error.message }]);
  } finally { $("reconButton").disabled = false; }
}

function downloadTopology() {
  const blob = new Blob([`${JSON.stringify(topology, null, 2)}\n`], { type: "application/json" });
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `${slug(topology.name)}.json`;
  link.click();
  URL.revokeObjectURL(link.href);
}

function setNameEditing(editing, cancel = false) {
  const input = $("topologyName");
  if (cancel) input.value = topology.name;
  if (!editing) {
    const nextName = input.value.trim();
    topology.name = nextName || "Untitled Range";
    input.value = topology.name;
  }
  input.readOnly = !editing;
  input.classList.toggle("name-editing", editing);
  $("editNameButton").textContent = editing ? "Save name" : "Edit name";
  if (editing) { input.focus(); input.select(); }
}

function toggleWorkspacePane(pane) {
  const className = `${pane}-collapsed`;
  const collapsed = document.body.classList.toggle(className);
  const button = pane === "library" ? $("libraryToggle") : $("inspectorToggle");
  button.setAttribute("aria-pressed", String(collapsed));
  button.textContent = collapsed ? `Show ${pane}` : pane[0].toUpperCase() + pane.slice(1);
  button.title = `${collapsed ? "Expand" : "Collapse"} ${pane}`;
  setTimeout(fitTopology, 240);
}

async function toggleFullscreen() {
  try {
    if (!document.fullscreenElement) await document.documentElement.requestFullscreen();
    else await document.exitFullscreen();
  } catch (error) {
    showDiagnostics([{ severity: "warning", code: "fullscreen", message: error.message }]);
  }
}

function syncFullscreenButton() {
  const active = Boolean(document.fullscreenElement);
  $("fullscreenToggle").setAttribute("aria-pressed", String(active));
  $("fullscreenToggle").textContent = active ? "Exit full screen" : "Full screen";
  $("fullscreenToggle").title = active ? "Exit full screen" : "Enter full screen";
  setTimeout(fitTopology, 80);
}

async function loadExamples() {
  try {
    if (location.protocol === "file:") {
      const localExamples = [
        ["defense-casino-greko", "Defense · Casino GREKO federation", "../blueprints/defense-casino-greko.json"],
        ["defense-cidr-tomcat", "Defense · /24 NAT Tomcat + RMQ + DB2", "../blueprints/defense-cidr-tomcat-db2-rmq.json"],
        ["vector-rdp", "Vector Lab · Exposed RDP", "../blueprints/defense-vector-rdp-exposure.json"],
      ];
      const loaded = await Promise.all(localExamples.map(async ([id, label, path]) => {
        const response = await fetch(path);
        if (!response.ok) throw new Error(`${path} returned ${response.status}`);
        return { id, label, topology: await response.json() };
      }));
      examples = new Map(loaded.map((example) => [example.id, example.topology]));
      $("examplePicker").replaceChildren(...loaded.map((example) => new Option(example.label, example.id)));
      const demo = new URLSearchParams(location.search).get("demo");
      if (demo && examples.has(demo)) {
        topology = structuredClone(examples.get(demo));
        selectedId = topology.nodes.find((node) => node.kind === "message_broker")?.id || topology.nodes[0]?.id || null;
        render();
        requestAnimationFrame(fitTopology);
        if (new URLSearchParams(location.search).get("bench") === "1") toggleVectorBench();
      }
      $("splashStatus").textContent = `${loaded.length} local showcase blueprints ready`;
      return;
    }
    const response = await fetch("/api/examples");
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    const payload = await response.json();
    examples = new Map(payload.examples.map((example) => [example.id, example.topology]));
    $("examplePicker").replaceChildren(...payload.examples.map((example) => {
      const option = document.createElement("option");
      option.value = example.id;
      option.textContent = example.label;
      return option;
    }));
    $("splashStatus").textContent = `${payload.examples.length} blueprints ready`;
  } catch (error) {
    $("examplePicker").replaceChildren(new Option("Examples unavailable", ""));
    showDiagnostics([{ severity: "error", code: "examples", message: error.message }]);
    $("splashStatus").textContent = "Workspace ready · examples unavailable";
  } finally {
    setTimeout(() => $("splash").classList.add("hidden"), 320);
  }
}

$("mode").addEventListener("change", (event) => { topology.mode = event.target.value; selectedId = null; render(); scheduleValidation(); });
$("provider").addEventListener("change", (event) => { topology.provider = event.target.value; scheduleValidation(); });
$("topologyName").addEventListener("input", (event) => { topology.name = event.target.value; });
$("editNameButton").addEventListener("click", () => setNameEditing(!$("topologyName").readOnly));
$("libraryToggle").addEventListener("click", () => toggleWorkspacePane("library"));
$("inspectorToggle").addEventListener("click", () => toggleWorkspacePane("inspector"));
$("fullscreenToggle").addEventListener("click", toggleFullscreen);
document.addEventListener("fullscreenchange", syncFullscreenButton);
$("panLeft").addEventListener("click", () => panMap(96, 0));
$("panRight").addEventListener("click", () => panMap(-96, 0));
$("panUp").addEventListener("click", () => panMap(0, 96));
$("panDown").addEventListener("click", () => panMap(0, -96));
$("zoomOut").addEventListener("click", () => zoomMap(0.82));
$("zoomIn").addEventListener("click", () => zoomMap(1.22));
$("fitMap").addEventListener("click", fitTopology);
$("centerSelection").addEventListener("click", centerSelectedNode);
canvas.addEventListener("pointerdown", beginCanvasPan);
canvas.addEventListener("pointermove", moveCanvasPan);
canvas.addEventListener("pointerup", endCanvasPan);
canvas.addEventListener("pointercancel", endCanvasPan);
canvas.addEventListener("wheel", (event) => {
  event.preventDefault();
  zoomMap(event.deltaY < 0 ? 1.1 : 0.9, event.clientX, event.clientY);
}, { passive: false });
canvas.addEventListener("keydown", (event) => {
  const movement = { ArrowLeft: [96, 0], ArrowRight: [-96, 0], ArrowUp: [0, 96], ArrowDown: [0, -96] }[event.key];
  if (!movement) return;
  event.preventDefault();
  panMap(...movement);
});
$("topologyName").addEventListener("keydown", (event) => {
  if (event.key === "Enter") { event.preventDefault(); setNameEditing(false); scheduleValidation(); }
  if (event.key === "Escape") { event.preventDefault(); setNameEditing(false, true); }
});
$("validateButton").addEventListener("click", validate);
$("compileButton").addEventListener("click", compilePreview);
$("reconButton").addEventListener("click", analyzeModel);
$("vectorBenchButton").addEventListener("click", toggleVectorBench);
["guidedVectorSearch", "enterpriseVectorSearch", "mobileVectorSearch", "icsVectorSearch"].forEach((id) => {
  $(id).addEventListener("input", renderVectorLibrary);
});
$("compatibleOnly").addEventListener("change", renderVectorLibrary);
$("clearVectorSearch").addEventListener("click", () => {
  ["guidedVectorSearch", "enterpriseVectorSearch", "mobileVectorSearch", "icsVectorSearch"].forEach((id) => { $(id).value = ""; });
  $("compatibleOnly").checked = false;
  renderVectorLibrary();
});
$("downloadButton").addEventListener("click", downloadTopology);
$("loadExample").addEventListener("click", () => {
  const example = examples.get($("examplePicker").value);
  if (!example) return;
  topology = structuredClone(example);
  simulationSteps = [];
  selectedId = null;
  connectMode = false;
  connectSource = null;
  $("connectButton").textContent = "Connect nodes";
  render();
  requestAnimationFrame(fitTopology);
  validate();
});
$("connectButton").addEventListener("click", () => {
  connectMode = !connectMode; connectSource = null;
  $("connectButton").textContent = connectMode ? "Select source node…" : "Connect nodes";
  render();
});
$("closeDialog").addEventListener("click", () => $("compileDialog").close());
$("closeRecon").addEventListener("click", () => $("reconDialog").close());
$("closeVectorDialog").addEventListener("click", () => $("vectorDialog").close());
$("runVectorBench").addEventListener("click", runVectorSimulation);
$("compileScenario").addEventListener("click", compileScenarioPreview);
$("downloadScenario").addEventListener("click", downloadScenario);
$("clearVectorBench").addEventListener("click", () => { simulationSteps = []; renderVectorQueue(); });
$("addService").addEventListener("click", addService);
canvas.addEventListener("click", () => {
  if (suppressCanvasClick) { suppressCanvasClick = false; return; }
  if (!connectMode) { selectedId = null; render(); }
});
$("nodeId").addEventListener("change", (event) => {
  const node = topology.nodes.find((item) => item.id === selectedId);
  const oldId = selectedId;
  const newId = slug(event.target.value);
  if (!node || topology.nodes.some((item) => item.id === newId && item !== node)) { renderInspector(); return; }
  node.id = newId;
  topology.edges.forEach((edge) => { if (edge.from === oldId) edge.from = newId; if (edge.to === oldId) edge.to = newId; });
  simulationSteps.forEach((step) => { if (step.nodeId === oldId) step.nodeId = newId; });
  selectedId = newId; render(); scheduleValidation();
});
$("nodeLabel").addEventListener("input", (event) => updateSelected("label", event.target.value));
$("nodeDomain").addEventListener("input", (event) => updateSelected("domain", event.target.value));
$("nodeForest").addEventListener("input", (event) => updateSelected("forest", event.target.value));
$("nodeRole").addEventListener("input", (event) => updateSelected("role", event.target.value));
$("nodeProduct").addEventListener("input", (event) => updateSelected("product", event.target.value));
$("nodeVendor").addEventListener("input", (event) => updateSelected("vendor", event.target.value));
$("nodeModel").addEventListener("input", (event) => updateSelected("model", event.target.value));
$("nodeAdapterId").addEventListener("change", (event) => updateSelected("adapter_id", event.target.value));
$("nodePlane").addEventListener("change", (event) => updateSelected("plane", event.target.value));
$("nodeTopics").addEventListener("change", (event) => updateSelected("topics", event.target.value.split(",").map((value) => value.trim()).filter(Boolean)));
$("nodeQueues").addEventListener("change", (event) => updateSelected("queues", event.target.value.split(",").map((value) => value.trim()).filter(Boolean)));
$("nodeOutputMode").addEventListener("change", (event) => updateSelected("output_mode", event.target.value));
$("nodeAuthorityRole").addEventListener("input", (event) => updateSelected("authority_role", event.target.value));
$("nodeCanonicalState").addEventListener("input", (event) => updateSelected("canonical_state", event.target.value));
$("nodeQuorumGroup").addEventListener("input", (event) => updateSelected("quorum_group", event.target.value));
$("nodeTrustDomain").addEventListener("input", (event) => updateSelected("trust_domain", event.target.value));
$("nodeHaMode").addEventListener("change", (event) => updateSelected("ha_mode", event.target.value));
$("nodeSiteTier").addEventListener("change", (event) => updateSelected("site_tier", event.target.value));
$("nodeReplicationRole").addEventListener("change", (event) => updateSelected("replication_role", event.target.value));
$("nodeStorageProtocol").addEventListener("input", (event) => updateSelected("storage_protocol", event.target.value));
$("nodeService").addEventListener("input", (event) => updateSelected("service", event.target.value));
$("nodePorts").addEventListener("change", (event) => updateSelected("ports", [...new Set(event.target.value.split(",").map((value) => Number(value.trim())).filter((value) => Number.isInteger(value) && value > 0 && value <= 65535))]));
$("nodeExposure").addEventListener("change", (event) => updateSelected("exposure", event.target.value));
$("nodeZone").addEventListener("input", (event) => updateSelected("zone", event.target.value));
$("nodeCidr").addEventListener("change", (event) => updateSelected("cidr", event.target.value.trim()));
$("nodeAddress").addEventListener("input", (event) => updateSelected("address", event.target.value));
$("nodeNatMapping").addEventListener("input", (event) => updateSelected("nat_mapping", event.target.value));
$("nodeInstanceCount").addEventListener("change", (event) => updateSelected("instance_count", event.target.value ? Number(event.target.value) : ""));
$("nodeEnvironment").addEventListener("input", (event) => updateSelected("environment", event.target.value));
$("nodeAvailabilityZone").addEventListener("input", (event) => updateSelected("availability_zone", event.target.value));
$("nodeCriticality").addEventListener("change", (event) => updateSelected("criticality", event.target.value));
$("nodeValidationStatus").addEventListener("change", (event) => updateSelected("validation_status", event.target.value));
$("nodeMitre").addEventListener("change", (event) => updateSelected("mitre_techniques", [...event.target.selectedOptions].map((option) => option.value)));
$("nodeKillChain").addEventListener("change", (event) => updateSelected("kill_chain_phase", event.target.value));
$("nodeNotes").addEventListener("input", (event) => updateSelected("notes", event.target.value));
$("nodeAccess").addEventListener("change", (event) => updateSelected("access_mode", event.target.value));
$("nodeOperators").addEventListener("change", (event) => updateSelected("operators", event.target.value.split(",").map((value) => value.trim()).filter(Boolean)));
$("deleteNode").addEventListener("click", () => {
  topology.nodes = topology.nodes.filter((node) => node.id !== selectedId);
  topology.edges = topology.edges.filter((edge) => edge.from !== selectedId && edge.to !== selectedId);
  simulationSteps = simulationSteps.filter((step) => step.nodeId !== selectedId);
  selectedId = null; render(); scheduleValidation();
});
let resizeTimer = null;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(fitTopology, 100);
});

$("servicePreset").replaceChildren(...servicePresets.map((preset, index) => {
  const option = document.createElement("option");
  option.value = index;
  option.textContent = [preset.vendor, preset.product, preset.model, preset.ports?.length ? preset.ports.join("/") : ""].filter(Boolean).join(" · ");
  return option;
}));
render();
requestAnimationFrame(fitTopology);
if (location.protocol !== "file:") validate();
loadExamples();
