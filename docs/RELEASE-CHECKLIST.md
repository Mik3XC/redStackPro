# Public release checklist

## Required before tagging v0.1.0

- [ ] Confirm the repository name, public URL, maintainer contact, and copyright holder.
- [ ] Review `LICENSE`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, and `CONTRIBUTING.md`.
- [ ] Add hero screenshot and GIFs described in `docs/LAUNCH.md`.
- [ ] Replace any local-only paths in documentation or media.
- [ ] Confirm every example uses documentation-only or private address space and contains no credentials.
- [ ] Confirm generated export directories and Terraform state are not committed unintentionally.
- [ ] Run the release acceptance commands below on a clean clone.
- [ ] Review generated output diffs for every embedded example.
- [ ] Verify the GUI binds only to loopback and the CSP remains restrictive.
- [ ] Confirm no deploy button, cloud API client, shell runner, scanner, payload, or live authentication path exists.
- [ ] Create an annotated `v0.1.0` tag only after the checks pass.

## Release acceptance

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
node --check frontend/app.js
cargo run --locked -p redstackpro -- validate blueprints/defense-casino-greko.json
```

Compile representative artifacts into temporary directories and review them:

```bash
tmpdir="$(mktemp -d)"
cargo run --locked -p redstackpro -- compile \
  blueprints/defense-cidr-tomcat-db2-rmq.json \
  --output "$tmpdir/topology"
cargo run --locked -p redstackpro -- compile-scenario \
  blueprints/defense-casino-greko.json \
  scenarios/casino-settlement-manipulation.json \
  --output "$tmpdir/scenario"
```

## Post-release

- [ ] Publish the blog and short demo only after the repository is public.
- [ ] Open clearly scoped adapter and accessibility issues for contributors.
- [ ] Monitor security reports and dependency advisories.
- [ ] Review community examples before linking them from the main README.
- [ ] Keep deployment and live execution out of the compiler roadmap.
