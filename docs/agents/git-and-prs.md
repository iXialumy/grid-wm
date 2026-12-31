# Git, Commits & PR Policy

## Commit & PR Messages (Explain *Why*)

- Every commit message and PR body communicates **intent**: *why* this change exists and what decisions or trade-offs shaped the outcome.
- Leave the line-by-line *what* to the diff.
- Link every PR to its originating GitHub Issue (`Closes #<n>` or `Part of #<n>`).

## Atomic, Clean History

- Each commit in a PR is a single logical, compiling, test-passing unit (typically 1–5 commits per PR).
- Never leave mistake-fixing, typo, or "fix CI" commits in a PR. Fold fixups back into the commit that introduced the issue (`git rebase -i` / `--fixup` on the feature branch) before requesting review or merging.
- Never rewrite history on `main`.
- Land all PRs on `main` via **rebase-and-merge** so linear history preserves the curated atomic commits.

## Local & CI Verification

Before pushing or marking ready, run:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

## Proof-Based Merge Gate

Every claim made in a PR (behavior, performance/power invariant, bug fix, refactor safety) must be backed by **automated proof**:

- **Merge (rebase-and-merge) automatically when proven:** Every PR claim is verified by automated tests, green CI (`fmt`, `clippy`, `test`, `cargo-deny`), measurable checks where applicable, and zero open bugs in Devin Review.
- **Request human review when not automatically provable:** Do not merge if any claim depends on human judgement or unautomated verification — including visual/UX feel, real-hardware Wayland compositor behavior, subjective architectural trade-offs, or non-trivial `unsafe` invariants. State explicitly what was proven and what needs human sign-off.
