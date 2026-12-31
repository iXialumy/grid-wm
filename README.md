# grid-wm

A daily-driver Wayland window manager and companion app suite inspired by *Tron: Legacy* and *eDEX-UI*, built in Rust for low idle power draw.

## Stack

| Layer | Technology | Role |
| --- | --- | --- |
| Compositor | Rust + `smithay` | Wayland compositor, tiling/layout, window effects |
| HUD daemon | `sctk` + `tiny-skia` + `cosmic-text` | Single-process always-on telemetry & overlay surfaces |
| Companion apps | `iced` | Interactive workstation apps (launcher, files, controls) |
| Shared crates | Cargo workspace (`crates/`) | IPC protocol, theme tokens, telemetry, layout engine |

## Repository Layout

```text
crates/       Production compositor, HUD daemon, and shared libraries
apps/         Interactive companion apps (iced)
prototypes/   Quarantined throwaway experiments (excluded from workspace)
docs/         Human documentation (concise guides, ADRs)
docs/agents/  Agent-operational rules and workflow references
```

## Quick Start

```bash
# Enable local pre-commit checks (rustfmt + clippy)
git config core.hooksPath .githooks

# Run workspace checks
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Docs

- [Architecture](docs/architecture.md) — process boundaries and power model
- [Contributing](docs/contributing.md) — clean-room rules, commits, and PR proofs
- [Glossary](GLOSSARY.md) — domain vocabulary
- [ADRs](docs/adr/README.md) — architectural decisions
- [AGENTS.md](AGENTS.md) — instructions for AI coding agents

## License

[MIT](LICENSE)
