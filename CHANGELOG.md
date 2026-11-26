# Changelog

All notable changes to redStackPro are documented here. The project follows semantic versioning after the initial public release.

## [0.1.0] — 2026-11-26

### Added

- Rust workspace with a shared topology IR, validator, provider binding, deterministic emitter, compiler, CLI, and loopback-only GUI.
- Visual topology canvas with typed edges, collapsible panels, fullscreen mode, drag-pan, zoom, fit-map, and focus-selected navigation.
- Defense, authorized offense-planning, Kubernetes, SOC/HA/DR, enterprise CIDR, Vector Lab, and Casino GREKO examples.
- Offline topology analysis with modeled exposure hypotheses and probable paths.
- Purple Team Vector Bench with searchable MITRE Enterprise, Mobile, and ICS catalogs, friendly aliases, compatibility filtering, and scenario compilation.
- Scenario IR separated from topology and provider binding.
- Review-only Sigma contracts, ATT&CK Navigator layers, Cyber Kill Chain Markdown, purple briefings, and scenario playbook contracts.
- Capability adapters for review-only Sentinel, PAN-OS, and Falcon output, with honest stubs for Palantir and Microsoft Fabric.
- GREKO five-plane federation contracts, weak-feature restrictions, human authorization, quorum/fencing validation, and recovery-proof modeling.
- Explicit validation status in place of subjective confidence scoring.

### Safety

- No deploy button, cloud credential handling, attack runner, live scanner, authentication attempt, payload generation, C2 installation, or external target interaction.
- Team-server and redirector nodes remain non-operational planning placeholders.
- All generated paths are checked before explicit CLI writes.
