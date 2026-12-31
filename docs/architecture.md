# Architecture

`grid-wm` splits rendering by power profile: one Wayland compositor, one lightweight CPU-rendered HUD daemon, and on-demand GPU-backed companion apps.

```text
┌────────────────────────────────────────────────────────┐
│              grid-compositor (smithay)                 │
│  Wayland surfaces · layout engine · IPC server         │
└──────────────┬──────────────────────────┬──────────────┘
               │ grid-protocol (IPC)      │ Wayland + layer-shell
               ▼                          ▼
┌──────────────────────────────┐  ┌──────────────────────┐
│  grid-hud (single process)   │  │  apps/* (iced)       │
│  sctk + tiny-skia +          │  │  On-demand apps      │
│  cosmic-text                 │  │  (launcher, files…)  │
│  Exact damage · 0 idle loop  │  │  Launched as needed  │
└──────────────────────────────┘  └──────────────────────┘
               ▲
               │ throttled / event-driven
      ┌────────┴────────┐
      │ grid-telemetry  │
      └─────────────────┘
```

## Crate Boundaries

| Location | Purpose |
| --- | --- |
| `crates/grid-compositor` | `smithay` Wayland compositor binary |
| `crates/grid-hud` | Single-process `layer-shell` HUD daemon (`sctk` + `tiny-skia`) |
| `crates/grid-protocol` | Typed IPC messages shared across compositor, HUD, and apps |
| `crates/grid-theme` | Color tokens, typography, and animation/power budgets |
| `crates/grid-telemetry` | Battery-aware system metric collectors |
| `crates/grid-layout` | Pure, headless window tiling and Grid workspace geometry |
| `apps/*` | Interactive `iced` companion apps |

Crates are added lazily as features are designed and built.

## Power Model

- **One HUD process:** All always-on panels share one `sctk` + `tiny-skia` daemon — zero extra GPU contexts or VRAM per widget.
- **Explicit damage:** HUD surfaces only redraw changed rectangles; idle draw is zero.
- **Event-driven telemetry:** Prefer kernel events over polling; throttle remaining polls and pause them when hidden or idle.
- **No idle shaders:** Animations run on discrete user or system events, never as background 60 fps loops.
