# Contributing

## Code Philosophy

- **Clean-room production code:** Every module in `crates/` and `apps/` solves the problem cleanly at its root. Avoid quick workarounds.
- **Quarantined prototypes:** Put throwaway experiments in `prototypes/`. Production crates never import from `prototypes/`; rewrite validated ideas clean-room and delete the prototype.
- **Power hygiene:** No unconditional frame loops, explicit damage regions on HUD surfaces, throttled/event-driven telemetry, and one HUD process.
- **Safety & errors:** No `.unwrap()` or `.expect()` in production code (use `thiserror` in libs, `anyhow` in binaries). Every `unsafe` block requires a `// SAFETY:` comment.

## Commits & PRs

- **Explain *why*, not *what*:** The diff shows what changed. Commit messages and PR descriptions explain intent and the decisions that shaped the outcome.
- **Atomic green commits:** Each commit compiles and passes tests on its own (typically 1–5 commits per PR). Fold mistake- or CI-fixing commits back into their parent commit before review or merge.
- **Linear history:** PRs land on `main` via **rebase-and-merge** and link to a GitHub Issue.
- **Proof-based merge:** Back every PR claim with automated proof (tests, CI, zero open review bugs). When every claim is automatically proven, the PR can merge; otherwise request human review.

## Local Checks

```bash
git config core.hooksPath .githooks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

## Documentation Rules

- **Human docs (`README.md`, `docs/`):** Keep every page ≤80 lines. Lead with the takeaway, diagram, or table. Zero filler prose.
- **Agent docs (`AGENTS.md`, `docs/agents/`):** Operational rules and workflow references for AI agents.
- **Same-PR sync:** Update affected human and agent docs in the same PR as any boundary or behavior change.
