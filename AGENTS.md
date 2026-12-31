# AGENTS.md

## Non-Negotiable Rules

- **Clean-room production code:** Solve problems at the root inside `crates/` and `apps/` using deep modules (`codebase-design`). Isolate throwaway experiments in `prototypes/` (excluded from the workspace, never imported by production crates, deleted or rewritten clean-room once validated).
- **Power hygiene:** Keep all always-on HUD panels in one `sctk` + `tiny-skia` process, submit explicit damage regions on every HUD redraw, drive telemetry by events or throttled timers paused when hidden/idle, and trigger animations only on discrete events.
- **Error & `unsafe` safety:** Propagate typed `thiserror` errors in libraries and `anyhow` only at binary entrypoints. Every `unsafe` block carries a `// SAFETY:` invariant comment. Workspace lints in `Cargo.toml` enforce `unwrap_used`, `expect_used`, and `undocumented_unsafe_blocks`.
- **Boundary TDD:** Build core non-rendering logic red-green-refactor against public module boundaries (`tdd`).
- **Intent-driven, atomic history:** Commits and PRs explain *why* and the decisions behind the outcome. Every PR commit compiles and passes tests; fold fixup commits into their parent commit before review or merge. Land via rebase-and-merge.
- **Proof-based merge:** Back every PR claim with automated proof (tests, CI, zero open Devin Review bugs). Rebase-and-merge when every claim is proven automatically; request human review whenever any claim requires human judgement.
- **Same-PR doc sync:** Any PR changing crate boundaries, IPC, or user-visible behavior updates the affected human docs (`README.md`, `docs/`) and agent docs (`docs/agents/`) in the same PR.

## Build Loop (`mattpocock-skills`)

- **Ambiguous requirements or trade-offs:** run `grilling` (or `wayfinder` for multi-ticket exploration).
- **Module boundaries & refactors:** apply `codebase-design`.
- **Uncertain state/UI/protocol behavior:** spike in `prototypes/` with `prototype`, then rewrite clean-room.
- **Feature or bug implementation:** drive with `tdd`.
- **New domain terms or architectural choices:** update `GLOSSARY.md` / `docs/adr/` with `domain-modeling`.
- **Pre-review verification:** run `code-review` against standards and spec, and `pr` when writing the PR body.

## References (load when the branch applies)

- **Code style, prototypes, error/unsafe & power checklist:** `docs/agents/code-style.md`
- **Documentation split, ≤80-line human cap, Rustdoc & doc sync:** `docs/agents/docs-style.md`
- **Commit intent, atomic history, rebase-and-merge & proof gate:** `docs/agents/git-and-prs.md`
- **Domain glossary & ADR rules:** `docs/agents/domain.md`
- **GitHub Issues & Wayfinder operations:** `docs/agents/issue-tracker.md`
- **Canonical Matt Pocock triage labels:** `docs/agents/triage-labels.md`
