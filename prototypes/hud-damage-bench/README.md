# PROTOTYPE: Partial-Damage `sctk` + `tiny-skia` HUD Power Benchmark

Throwaway prototype for [Wayfinder ticket #8](https://github.com/iXialumy/grid-wm/issues/8). Excluded from the production Cargo workspace.

## Run

```bash
# Offline CPU & partial-damage correctness + calloop zero-wakeup benchmark (runs anywhere)
cargo run --release --manifest-path prototypes/hud-damage-bench/Cargo.toml -- --bench

# Live Wayland wlr-layer-shell top bar (run on your AMD desktop or laptop)
cargo run --release --manifest-path prototypes/hud-damage-bench/Cargo.toml
```
