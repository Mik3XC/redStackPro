## Outcome

<!-- What changes for a user? -->

## Compiler layers

- [ ] Topology IR
- [ ] Scenario IR
- [ ] Validation
- [ ] Provider binding
- [ ] Capability binding
- [ ] Generated artifacts
- [ ] GUI only
- [ ] Documentation only

## Safety boundary

- [ ] No credentials or secrets are accepted, generated, logged, or serialized.
- [ ] No deployment, scanner, attack runner, authentication attempt, payload, or external target interaction was added.
- [ ] Unsupported behavior fails visibly or emits an explicit review-only placeholder.

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test --workspace --offline`
- [ ] `cargo clippy --workspace --all-targets --offline -- -D warnings`
- [ ] `node --check frontend/app.js`
- [ ] GUI screenshots attached when applicable

## Generated-output impact

<!-- List changed paths and whether golden/example output needs review. -->
