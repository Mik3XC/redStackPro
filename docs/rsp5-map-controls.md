# rSP5 map navigation and control tightening

Large topologies use a camera transform that is independent of IR node coordinates. Panning and zooming never rewrite the topology; only dragging a node changes that node's `position`.

## Navigation

- Drag an empty portion of the canvas to pan in any direction.
- Use the arrow buttons for predictable directional panning.
- Use the mouse wheel or `+` / `−` buttons to zoom around the pointer or canvas center.
- **Fit map** calculates topology bounds and recenters every node with padding.
- **Focus node** centers the current selection without changing its logical coordinates.
- Loading an example automatically fits the complete topology, including wide GREKO and SOC maps.

## Compiler controls

- Vector Bench compilation emits review-only Sigma contracts under `detections/sigma/`.
- ATT&CK Navigator coverage is highlighted in yellow.
- `scenario.yml` records tabletop steps as debug/review messages and never invokes Atomic tests or synthetic traffic.
- Defense briefings include every modeled `triage_finding` as an evidence hypothesis.
- Inventory hosts include provider-aware Terraform-output references and an explicit `REVIEW_REQUIRED` host placeholder.
- Confidence scores and confidence ceilings are intentionally absent from the IR and UI.
