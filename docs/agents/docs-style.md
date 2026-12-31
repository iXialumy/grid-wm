# Documentation Style

`grid-wm` strictly separates **human documentation** from **agent documentation**.

## Human Documentation (`README.md`, `docs/`, `GLOSSARY.md`, `docs/adr/`)

Written for busy human readers with limited attention span:

- **Length cap:** Keep every page ≤80 lines (1–2 minute read). Split into focused pages when a topic outgrows the cap.
- **Structure:** Lead with the takeaway, diagram, table, or runnable command. Skip narrative intros ("In this document we will…") and closing recaps.
- **Visuals over prose:** Use ASCII/Mermaid diagrams and compact Markdown tables instead of multi-sentence paragraphs.
- **Signal only:** Document *why* and *how to use*. Leave what the code already states to the source.

## Agent Documentation (`AGENTS.md`, `docs/agents/`)

Written following `mattpocock-skills:writing-for-agents`:

- Keep `AGENTS.md` under ~60 lines as a lean router + hard invariants.
- Disclose branch-specific rules into `docs/agents/<topic>.md` behind sharp context pointers.
- Single source of truth: leave lints, scripts, and layouts in `Cargo.toml` and repo configs rather than duplicating them in Markdown.

## Rustdoc & Inline Comments

- **Rustdoc (`//!` crate roots, `///` public APIs):** 1–2 sentence human summary plus invariants and error conditions. Omit parameter boilerplate that merely repeats names/types.
- **Inline comments:** Explain *why* (Wayland protocol quirks, damage/power invariants, `// SAFETY:`), never *what* the next line does.

## Same-PR Sync Gate

Every PR that changes crate boundaries, IPC schemas, CLI/config options, or user-visible behavior must update the affected human docs (`README.md`, `docs/`) and agent docs (`docs/agents/`) in the same PR.
