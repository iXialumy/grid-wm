# Glossary

Shared domain terms for `grid-wm`. Add terms lazily as design decisions settle.

| Term | Meaning |
| --- | --- |
| **Compositor** | The `smithay`-based Wayland display server (`grid-compositor`) managing outputs, inputs, windows, and IPC. |
| **HUD Daemon** | The single-process `sctk` + `tiny-skia` service (`grid-hud`) rendering all always-on `layer-shell` telemetry and overlay surfaces. |
| **Companion App** | An on-demand interactive `iced` application under `apps/` (e.g., launcher, file browser, system controls). |
| **Damage Region** | The minimal dirty rectangle submitted for a Wayland surface redraw so unchanged pixels cost zero work. |
| **Prototype** | A throwaway experiment in `prototypes/` (excluded from the Cargo workspace) used to answer a design question before a clean-room rewrite. |
