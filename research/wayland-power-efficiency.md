# Wayland power efficiency: patterns for near-zero idle draw

Research for [#3](https://github.com/iXialumy/grid-wm/issues/3), read from source on 2026-12-31. Links are pinned to the commits read.

**Answer:** idle power comes from doing nothing, at every layer. The compositor submits no KMS commit when nothing is damaged, the HUD sleeps in `poll` with no timer armed, and the display engine can then self-refresh. When the user is away, the CRTC is turned off. niri and cosmic-comp implement the same redraw state machine for this; copy the design, not the code (see [Licensing](#licensing)).

**Evidence limits:** this is a source and specification review. No power was measured, and none of the sources read give wattage for these patterns. "Near-zero" remains a target to verify on hardware.

## Decisions this supports

| Area | Recommendation for grid-wm |
| --- | --- |
| Redraw loop | One state machine per output: `Idle → Queued → WaitingForVBlank`, plus an estimated-vblank state for empty frames |
| Rendering | smithay `DrmCompositor`; call `queue_frame` only when `!is_empty` |
| Animation | An explicit "animations remain" flag per output; redraw stops when it clears |
| Hidden surfaces | No frame callbacks for occluded surfaces |
| HUD loop | One `calloop` loop, blocking dispatch, one shared telemetry timer that is removed when hidden or idle |
| HUD drawing | Reused `SlotPool` buffers, per-buffer damage history, `damage_buffer` |
| Idle policy | `ext-idle-notify-v1` for detection, `wlr-output-power-management` or grid IPC for screen-off |
| Companion apps | iced on demand; no `time::every` subscription while unfocused |

## 1. Compositor

### Redraw state machine

- niri defines five states: `Idle`, `Queued`, `WaitingForVBlank { redraw_needed }`, `WaitingForEstimatedVBlank`, and `WaitingForEstimatedVBlankAndQueued` ([niri](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L575)). cosmic-comp has the same five ([cosmic-comp](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L184)).
- After a vblank, niri redraws only if a redraw was requested or animations remain; otherwise it sends frame callbacks and stays idle ([on_vblank](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/backend/tty.rs#L1836)). cosmic-comp does the same with `animations_going()` ([source](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L936)).
- An animated named cursor also keeps niri redrawing ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L5395)). A themed animated cursor would therefore defeat idle.

### Empty frames need a timer, not a busy loop

If a client commits without visible damage, there is no KMS commit and so no vblank. Replying to its frame callback at once would let it spin. niri arms a one-shot timer for the time the vblank would have occurred, and limits each surface to one callback per refresh cycle ([rationale](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L546), [timer](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L5510)). cosmic-comp does this too ([source](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L1474)).

### Damage and planes

- smithay's `render_frame` reports `is_empty`, and its documented usage skips `queue_frame` in that case ([docs](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/backend/drm/compositor/mod.rs#L115)). niri follows this ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/backend/tty.rs#L1987)).
- smithay also passes plane damage to the kernel ([source](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/backend/drm/compositor/mod.rs#L2310)). `FB_DAMAGE_CLIPS` is only a hint: a driver may ignore it and update the full plane ([kernel](https://github.com/torvalds/linux/blob/f69035c81d74357401522b7e4275fa6d7f482a85/drivers/gpu/drm/drm_plane.c#L1588)).
- `DrmCompositor` can put elements on overlay, cursor, or primary planes instead of compositing them ([docs](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/backend/drm/compositor/mod.rs#L3)).
- Overlay planes are not a safe default. niri disables them because of performance problems on its author's system ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/backend/tty.rs#L1931)). cosmic-comp starts from smithay's default flags but drops overlays during fullscreen or animation ([source](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L1110)). Start with primary and cursor scanout, and put overlays behind a setting.

### Hidden surfaces

- The core protocol says a server should avoid frame callbacks for surfaces that are off-screen or fully covered by opaque surfaces ([wl_surface.frame](https://gitlab.freedesktop.org/wayland/wayland/-/blob/f2ecaa61a3a82944ae069de5413104ab7ba2109f/protocol/wayland.xml#L1652)).
- niri sends none to hidden layer surfaces (throttle `None`), and none to layer surfaces while monitors are off ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L6052)).
- cosmic-comp uses a 995 ms fallback throttle for windows and layer surfaces ([source](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/state.rs#L1378)). By smithay's overdue rule, a hidden surface that keeps requesting callbacks still gets about one per second ([rule](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/desktop/wayland/utils.rs#L214)).
- For `grid-hud`, prefer `None`.

### niri still wakes once per second

niri keeps a repeating timer of at least 1 Hz. Its author calls it "a bit unfortunate from the power usage standpoint" and lists the features that depend on it, such as screencopy expiry and the FreeDesktop screensaver inhibitor ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L2918)). grid-wm can avoid this from the start: every deadline owns its own one-shot timer, and every cross-thread state change wakes the loop through a `calloop` channel or ping.

### VRR

- niri supports on-demand VRR, driven by window rules for fullscreen or visible windows ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L5593)). cosmic-comp's `Enabled` mode turns VRR on only with an active fullscreen surface ([source](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L1117)).
- Neither presents VRR as an idle-power feature in the code read. Treat it as a presentation feature, separate from the idle design.

## 2. Display power states

| State | How it is reached | Compositor's job |
| --- | --- | --- |
| Screen on, static | Panel Self Refresh, if panel and driver support it | Make no commits |
| Screen off | CRTC inactive | Clear the surface, stop redraws |
| System suspended | logind | Pause and resume the DRM session |

- **PSR:** the i915 driver describes PSR as eliminating display refresh requests to DDR memory while the framebuffer is unchanged ([i915](https://github.com/torvalds/linux/blob/f69035c81d74357401522b7e4275fa6d7f482a85/drivers/gpu/drm/i915/display/intel_psr.c#L70)). In the generic helper, any atomic update affecting the pipe ends self-refresh ([kernel](https://github.com/torvalds/linux/blob/f69035c81d74357401522b7e4275fa6d7f482a85/drivers/gpu/drm/drm_self_refresh_helper.c#L46)). A small blinking HUD element therefore costs more than its pixels, since each update can wake the whole display path (inference).
- **Screen off:** on atomic drivers, `DPMS` is a legacy property; userspace must use `ACTIVE` on the CRTC ([kernel](https://github.com/torvalds/linux/blob/f69035c81d74357401522b7e4275fa6d7f482a85/drivers/gpu/drm/drm_connector.c#L1658)). smithay's `DrmCompositor::clear()` covers this, and the next `queue_frame` re-enables the output ([docs](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/backend/drm/compositor/mod.rs#L4087)).
- Both compositors use `clear()` ([niri](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/backend/tty.rs#L2289), [cosmic-comp](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/backend/kms/surface/mod.rs#L658)). niri also clears its animation flag while off, so the estimated-vblank timer cannot keep queueing redraws ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/niri.rs#L5411)). cosmic-comp cancels its pending timers.
- **Wake bug to avoid:** powering on from input must also count as activity. Otherwise the idle daemon never sees `resumed` and never powers the screen off again ([cosmic-comp](https://github.com/pop-os/cosmic-comp/blob/b90ed7e4979715d4f82050e5de825928d226757b/src/wayland/handlers/output_power.rs#L24)).

## 3. Protocols

| Protocol | Role | Support found |
| --- | --- | --- |
| `wlr-layer-shell-unstable-v1` | HUD placement and exclusive zones | smithay, SCTK |
| `ext-idle-notify-v1` | `idled` / `resumed` after a timeout | smithay server; no SCTK wrapper, use `wayland-protocols` |
| `idle-inhibit-unstable-v1` | Video players block idle | smithay |
| `wlr-output-power-management-unstable-v1` | Client turns an output on or off | cosmic-comp has its own handler; none found in niri |
| `viewporter` + `single-pixel-buffer-v1` | Solid fills without a full-size buffer | used by cosmic-idle |

- **`ext-idle-notify` only detects idleness.** It does not turn screens off. Version 2 adds `get_input_idle_notification`, which ignores inhibitors ([spec](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/18c75ca1ac8eb1aaa5f9ef0bb0ceaf01bf4fec95/staging/ext-idle-notify/ext-idle-notify-v1.xml#L60)). The HUD should use this one: watching a film should still pause telemetry, while the screen-off policy uses the inhibitor-aware request.
- smithay backs each notification with a one-shot `calloop` timer, and removes it while inhibited ([source](https://github.com/Smithay/smithay/blob/0bb29c0e6719d72b8f77dfdd95d79cf0b6e78497/src/wayland/idle_notify/mod.rs#L201)).
- `wlr-output-power-management` is marked experimental in its own text ([spec](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/1106a4a1c57562ddd438c547da4c0d6dc150d624/unstable/wlr-output-power-management-unstable-v1.xml#L35)). niri exposes monitor power as a compositor action instead ([source](https://github.com/niri-wm/niri/blob/3f60840880056a66f33aba950c3b2d46b3351ded/src/input/mod.rs#L1003)).
- **Layer-shell HUD settings:** leave keyboard interactivity at `none`, the default. Layer surfaces still receive pointer events unless the input region is empty ([spec](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/1106a4a1c57562ddd438c547da4c0d6dc150d624/unstable/wlr-layer-shell-unstable-v1.xml#L279)), so decorative panels should set an empty one to avoid pointer wakeups. Attaching a null buffer unmaps a panel ([spec](https://gitlab.freedesktop.org/wlroots/wlr-protocols/-/blob/1106a4a1c57562ddd438c547da4c0d6dc150d624/unstable/wlr-layer-shell-unstable-v1.xml#L113)).

**Reference design for the idle daemon: cosmic-idle.** It blocks with `dispatch(None)` and arms a timer only for its lock delay ([loop](https://github.com/pop-os/cosmic-idle/blob/63a1605b0d7027e88e82402623ee0373106bf806/src/main.rs#L362)). It receives battery state as UPower D-Bus signals, and uses different suspend timeouts on battery and AC ([UPower](https://github.com/pop-os/cosmic-idle/blob/63a1605b0d7027e88e82402623ee0373106bf806/src/main.rs#L64), [timeouts](https://github.com/pop-os/cosmic-idle/blob/63a1605b0d7027e88e82402623ee0373106bf806/src/main.rs#L208)).

## 4. HUD daemon (`sctk` + `tiny-skia`)

No always-on HUD daemon built on exactly this pair turned up; the search was not exhaustive. The nearest references are `sctk-adwaita` (SCTK + tiny-skia window decorations, a library) and `cosmic-bg` (an SCTK layer-shell daemon without tiny-skia). Both damage the whole surface when they draw ([sctk-adwaita](https://github.com/PolyMeilex/sctk-adwaita/blob/833c9c7239b9a5d153b55c389bb429d722b4056d/src/lib.rs#L354), [cosmic-bg](https://github.com/pop-os/cosmic-bg/blob/655bed0fe6f24a4f1344c68c5c45e796767cf38e/src/draw.rs#L53)). The partial-damage HUD in our plan therefore needs a prototype.

### Do not copy SCTK's layer example

`simple_layer.rs` allocates a new buffer per draw, damages the full surface, and requests the next frame every time, which makes it a permanent render loop. Its own comment recommends saving and reusing buffers ([source](https://github.com/Smithay/client-toolkit/blob/9049881d9c204d9b88a0881d4127e210d38aef7f/examples/simple_layer.rs#L445)).

### Draw loop

1. An event changes panel state. If the displayed value is the same after rounding, stop here.
2. Mark the panel's rectangle dirty. If a frame callback is outstanding, wait for it.
3. Pick a released buffer. `SlotPool::canvas` returns `None` while the server is still using it ([source](https://github.com/Smithay/client-toolkit/blob/9049881d9c204d9b88a0881d4127e210d38aef7f/src/shm/slot.rs#L163)).
4. Repaint the union of all damage since **that buffer** was last shown. Keep two buffers per surface and a short damage history.
5. Submit only this frame's change with `damage_buffer`, then commit. The protocol defines damage relative to the current surface contents ([wl_surface.damage_buffer](https://gitlab.freedesktop.org/wayland/wayland/-/blob/f2ecaa61a3a82944ae069de5413104ab7ba2109f/protocol/wayland.xml#L1876)).
6. Request another frame callback only if an animation is running or more state is pending.

Steps 4 and 5 use different regions. Mixing them up causes stale pixels or excess damage. iced's software renderer keeps them separate as `buffer_damage` and `screen_damage`, and skips presenting when nothing changed ([source](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/vello_cpu/src/lib.rs#L759)). That makes it a good worked example.

### Rendering notes

- tiny-skia is CPU-only and has no text rendering ([README](https://github.com/linebender/tiny-skia/blob/3f723f61b2553fef01a515086a013369c5e2661b/README.md#L14)), hence `cosmic-text`. It gives good performance on default x86 builds, and AVX needs a compile-time target flag ([README](https://github.com/linebender/tiny-skia/blob/3f723f61b2553fef01a515086a013369c5e2661b/README.md#L63)).
- tiny-skia stores premultiplied **RGBA** ([source](https://github.com/linebender/tiny-skia/blob/3f723f61b2553fef01a515086a013369c5e2661b/src/pixmap.rs#L26)), while `wl_shm`'s `Argb8888` is BGRA in memory on little-endian machines. Swizzle only the damaged rectangles, or use `Abgr8888` when the server advertises it.
- Reuse one `SwashCache` per process: it caches glyph images by key ([source](https://github.com/pop-os/cosmic-text/blob/f9a7e68750a19b0128723791143f7851954b8fa8/src/swash.rs#L132)). The cache is a plain map with no eviction in the code read, so keep the set of font sizes small.
- SCTK's pool only grows ([source](https://github.com/Smithay/client-toolkit/blob/9049881d9c204d9b88a0881d4127e210d38aef7f/src/shm/raw.rs#L72)). Recreate it after a large output or scale change.
- Small surfaces per panel are better than one full-screen transparent overlay: they use less shared memory and leave the compositor less to blend (inference).

### Telemetry

| Source | Mechanism | Idle cost |
| --- | --- | --- |
| Battery, AC | UPower `PropertiesChanged` over D-Bus | None between events |
| Power profile | power-profiles-daemon `ActiveProfile` property | None between events |
| CPU, memory, IO pressure | [PSI triggers](https://docs.kernel.org/accounting/psi.html) with `poll()` | None below the threshold |
| Network link, addresses | rtnetlink multicast | None between events |
| CPU %, memory %, throughput | `/proc`, `/sys` reads on a timer | One wakeup per tick |
| Clock | One-shot timer to the next minute | One wakeup per minute |

- Put all polled metrics on **one** timer so they share a wakeup. Suggested starting values, to be tuned by prototype: 2 s on AC, 5 s on battery.
- Remove the timer on `idled`, on screen-off, and when no HUD surface is visible. Take one fresh sample on `resumed`.
- A frame callback that has not arrived is a usable "not visible" signal with compositors that send none to hidden surfaces. An explicit visibility message over `grid-protocol` is more reliable, because the HUD and compositor ship together.
- Seconds on a clock and blinking cursors each prevent idle. Make them opt-in, or show them only while the user is active.

## 5. iced companion apps

- iced is reactive. Widgets request `NextFrame`, `At(instant)`, or `Wait` ([source](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/core/src/window/redraw_request.rs#L5)), and the runtime uses winit's `Wait` when no redraw is scheduled ([source](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/winit/src/lib.rs#L705)). An idle iced window should not redraw by itself.
- `time::every` produces a message at each interval for as long as the subscription exists ([source](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/futures/src/backend/native/tokio.rs#L38)). Return it from `subscription()` only while it is needed.
- **The software renderer is changing.** iced 0.14.0 uses [`tiny-skia`](https://github.com/iced-rs/iced/blob/0.14.0/Cargo.toml#L25); the 0.15 development branch replaces it with [`vello_cpu`](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/Cargo.toml#L25). Do not plan on sharing tiny-skia code between the HUD and iced apps.
- `wgpu` is the default renderer in both. Whether the software renderer uses less power for small tools such as the launcher is unmeasured; test it before choosing.

## 6. Crates

| Need | Crate | Seen in |
| --- | --- | --- |
| Compositor | `smithay` | niri and cosmic-comp, both pinned to git revisions |
| Event loop | `calloop` 0.14 | niri, cosmic-comp, SCTK, cosmic-idle |
| Client toolkit | `smithay-client-toolkit` 0.21 | sctk-adwaita |
| Client protocols | `wayland-protocols`, `wayland-protocols-wlr` | cosmic-idle |
| 2D and text | `tiny-skia` 0.12, `cosmic-text` 0.19 | sctk-adwaita |
| D-Bus | `zbus` | cosmic-idle |

Expect to pin `smithay` to a git revision as well, and to schedule updates deliberately.

### Licensing

grid-wm is MIT. niri is GPL-3.0-or-later and cosmic-comp is GPL-3.0-only, so their code must not be copied into it. smithay and SCTK are MIT.

## 7. Proposed acceptance checks

These thresholds are proposals, not values taken from a source.

| Check | Tool | Target |
| --- | --- | --- |
| Compositor idle, no clients | `strace -f -c` for 60 s | 0 periodic wakeups |
| HUD idle after `idled` | `strace -f -c` for 60 s | 0 wakeups |
| HUD active, on battery | `powertop --csv` | No more than the telemetry timer plus the clock |
| Static screen | DRM trace events, i915 `i915_edp_psr_status` | No commits; PSR active where supported |
| Whole system | Battery `power_now`, HUD on vs off, 10 min each | Difference within run-to-run noise |

The first two can run in CI against a headless compositor. The last two need a real laptop.

## Open questions

1. How much does the HUD cost in watts on the target laptop? This needs a prototype and the checks above.
2. Does partial damage from `wl_shm` measurably beat full damage at HUD panel sizes?
3. Should screen-off use `wlr-output-power-management`, which works with existing idle daemons, or only grid IPC?
4. Do overlay planes help or hurt on the target GPU?
