# Security policy

redStackPro is intended for planning and generating code for isolated, explicitly authorized lab environments.

## Built-in boundaries

- The GUI binds to `127.0.0.1` only.
- HTTP requests are capped at 2 MiB and static responses use a restrictive content security policy.
- No cloud credentials or secrets are accepted or generated.
- The compiler never invokes Terraform, Ansible, Salt, a shell, or a cloud API.
- Generated paths are relative and parent traversal is rejected before writing.
- Rust crates forbid unsafe code.
- Redirector and team-server nodes are non-operational planning placeholders.
- Generated configuration contains no payload, C2 installation, credential, vulnerability, or public-ingress automation.

## Review expectations

Generated files are scaffolds, not trusted deployment artifacts. Run formatters and static analysis, pin provider and module versions, use organization-approved images and roles, and review network exposure before applying any output in a disposable lab account.

Do not store secrets in topology metadata or provider overrides. A future secret reference mechanism should point to an external secret manager and must never serialize resolved values into topology JSON or briefings.

## Reporting

Report a vulnerability privately to the repository owner. Include affected version, reproduction steps, impact, and a minimal safe proof of concept. Do not include active credentials, public targets, or operational payloads.
