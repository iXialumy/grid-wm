# Code Style & Power Hygiene

## Clean-Room & Modularity

- Design deep modules with narrow public interfaces (`codebase-design`): hide protocol, Wayland, and rendering details behind clear seams.
- Keep production crates (`crates/`, `apps/`) free of temporary hacks, stubbed workarounds, or dead compatibility shims.
- Place exploratory spikes exclusively in `prototypes/<spike-name>/` with their own `Cargo.toml`. Never reference `prototypes/` from production crates. Once a prototype answers its question, rewrite the solution clean-room and delete the prototype.

## Rust Standards

- **Dependencies:** Pin shared crate versions in root `[workspace.dependencies]`; inherit via `workspace = true` and lints via `[lints] workspace = true`. Prefer small, audited crates.
- **Errors:** Define typed domain errors with `thiserror` in library crates (`crates/*`). Use `anyhow` only in binary `main` entrypoints.
- **Panics & `unsafe`:** Production code obeys `Cargo.toml` workspace lints (`unwrap_used`, `expect_used`, `undocumented_unsafe_blocks`, `unsafe_op_in_unsafe_fn`). Tests (`#[cfg(test)]`) and `prototypes/` may use `.unwrap()`/`.expect()`.
- **Testing:** Apply `tdd` (red-green-refactor) to pure/core logic (`grid-protocol`, `grid-layout`, `grid-telemetry`, `grid-theme`, compositor state machines). Test public behavior at module boundaries rather than private helpers. Skip brittle pixel-comparison tests for raw rendering.

## Power-Efficiency Checklist (Hard Gate)

Before opening or merging any PR touching `grid-compositor`, `grid-hud`, `grid-telemetry`, or `apps/*`, verify every item:

1. **Zero idle redraws:** No unconditional 60 fps frame callbacks, busy loops, or unthrottled timers.
2. **Explicit damage:** Every `grid-hud` redraw submits minimal Wayland damage rectangles for changed regions only.
3. **Single HUD process:** New always-on HUD panels are surfaces inside `grid-hud`, never separate OS processes.
4. **Throttled/event-driven telemetry:** Prefer kernel/DBus/netlink events over polling; throttle necessary polls and pause them when hidden, occluded, or idle.
5. **Event-triggered animations:** Visual effects (glow, transitions, grid pulses) start on discrete events and stop cleanly upon completion.
