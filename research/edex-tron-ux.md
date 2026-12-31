# Research: eDEX-UI and *Tron: Legacy* UI/UX Patterns for a Daily-Driver Wayland Desktop

- **Ticket:** [iXialumy/grid-wm#2](https://github.com/iXialumy/grid-wm/issues/2) (child of [Wayfinder Map #1](https://github.com/iXialumy/grid-wm/issues/1))
- **Question:** What concrete visual, spatial, interaction, telemetry, keyboard, and audio patterns did *eDEX-UI* and the computers in *Tron: Legacy* (ENCOM / Flynn's workstation / SolarOS) actually use, and which of those patterns translate well to a daily-driver Wayland desktop vs. which hurt usability or battery life?

---

## Executive Summary

1. ***Tron: Legacy*'s actual design rule was radical restraint ("just say no to greeble") and real UNIX utility.** Digital Domain's GFX lead Bradley "GMUNK" Munkowitz repeatedly cut decorative clutter so graphics read at a glance, while Josh Nimoy built the ENCOM/Flynn terminal footage using real POSIX commands (`ps | grep`, `kill`, `top`, `iostat`) and `emacs` `eshell` nested split panes.
2. ***eDEX-UI* translated the ENCOM Board Room into a single fullscreen Electron app — and its source code exposes the exact battery and usability traps to avoid.** Even when completely idle, `eDEX-UI` v2.2.8 runs an unthrottled `requestAnimationFrame` WebGL 3D globe, four `SmoothieChart` canvases at 30–40 fps, 14+ concurrent `setInterval` polling timers (down to 500 ms), and mutates 440 DOM nodes every 1.5 s. Its own bundled themes (`tron-notype`, `tron-disrupted`) and flags (`nointro`, `disableFeedbackAudio`) are primary evidence of what daily users turned off.
3. **For `grid-wm`:** Adopt the high-contrast obsidian-and-cyan/amber visual grammar, chamfered hairline framing, nested tiling panes, keyboard-first modal overlays, and event-driven state cues. Reject continuous idle render loops, always-on virtual keyboards, fixed `vh`/`vw` chrome budgets, per-keystroke/stdout audio, and blocking boot rituals.

---

## 1. Visual Patterns

### eDEX-UI (v2.2.8 source inspection)
- **Monochrome high-contrast palette (`src/assets/themes/tron.json`):** Single ice-cyan accent `rgb(170, 207, 209)` (`#aacfd1`) over pure black (`#000000`), near-black canvas (`#05080d`, `--color_light_black`), and dark grey (`#262828`, `--color_grey`). Primary text contrast (`#aacfd1` on `#05080d`) is ~12.4:1 (exceeds WCAG AAA), while structural borders and section rules drop to `rgba(170, 207, 209, 0.3)`–`0.5` (`src/assets/css/main.css`, `main_shell.css`).
- **Dot-grid ground (`src/assets/css/main.css`):** After boot, `body` switches from `.solidBackground` to a CSS linear-gradient dot grid (`2.04vh × 2.04vh` cells in `--color_grey` over `--color_light_black`).
- **Geometric framing & chamfered corners (`src/_renderer.js:L348`, `src/assets/css/main.css`, `main_shell.css`):** Uses `augmented-ui` clipped corners (`augmented-ui="bl-clip tr-clip exe"` on `#main_shell`), hairline borders (`0.092vh`–`0.18vh`), and bracketed section headers (`section > h3.title` with `::before`/`::after` vertical tick marks). Terminal tabs use `transform: skewX(35deg)` parallelograms with counter-skewed labels (`skewX(-35deg)`), and the active tab inverts to solid `#aacfd1` background with `#05080d` bold text and `scale(1.2)`.
- **Typography (`src/assets/themes/tron.json`, `src/assets/fonts/`):** Geometric condensed sans-serif (`United Sans Medium` / `United Sans Light`) for uppercase HUD labels and headers, paired with `Fira Mono` (or `Fira Code` with ligatures) for terminal content.
- **Viewport-unit sizing (`src/assets/css/*.css`, `extra_ratios.css`):** Almost all dimensions and font sizes use `vh`/`vw` (e.g., `font-size: 1.02vh` for panel titles — ~11 px on 1080p, unreadable on smaller/HiDPI splits). Non-16:9 displays require hardcoded `@media (aspect-ratio: ...)` overrides in `extra_ratios.css`.

### *Tron: Legacy* (ENCOM Board Room, Light Table, Flynn's SolarOS Workstation)
- **Obsidian glass + luminous vector grammar:** GMUNK described the core look-development directive as *"all dark, in a stormy world when everything is glass"* (Pushing Pixels 2011 interview). Interfaces float as crisp 2D/wireframe light geometry over dark translucent glass rather than opaque skeuomorphic chrome.
- **Dual-accent semantic color coding:** Cool ice-cyan/blue designates normal system, user, and navigation state across ENCOM projections and Flynn's workstation; warm amber/orange is reserved for power controls, warnings, and override/hostile states (e.g., orange power controls in the lower-right corner of both Dillinger's ENCOM desk and Flynn's SolarOS workstation, plus Clu's amber palette).
- **Anti-greeble legibility discipline:** GMUNK emphasized in both his Inventing Interactive (2011) and Pushing Pixels (2011) interviews that the team deliberately avoided dense decorative clutter (*"just say no to greeble"*; *"we definitely had to take out a lot of greeble so the point of the graphics was understood quickly"*), favoring *"slow moving and elegant"* motion where each element carries weight and communicates one clear state.
- **Procedural geometric primitives (`jtnimoy.cc`):** Josh Nimoy's custom C++/OpenFrameworks tools established the signature geometry:
  - **Hexagonal / 60° angular motifs (`HexVirus`):** Continent contours stepped along 60° turns on the ENCOM Board Room / Rectifier globe.
  - **Adjustable-angle & concentric radial linework (`TronLines`):** Concentric rings and angled callout lines (used on the Disc Game scoreboard and Portal).
  - **Side-stepping linear transitions (`Egyptian`):** Orthogonal/angled traveling line segments used to animate bracket/state changes.
- **Typography:** Clean, minimalist geometric/technical sans-serifs (light/ultralight display weights + technical sans like *Blender* / *ENCOM* display lettering for labels, paired with plain monospace terminal fonts for UNIX consoles).

---

## 2. Spatial Patterns

### eDEX-UI (v2.2.8 source inspection)
- **Fixed fullscreen 3-column + 2-pane cockpit (`src/_renderer.js:L344-420`, `mod_column.css`, `main_shell.css`, `filesystem.css`, `keyboard.css`):**
  - **Left column (`#mod_column_left`, `width: 17%`, `max-height: 96%`):** Stacked telemetry stack — Clock, Sysinfo, HardwareInspector, Cpuinfo, Ramwatcher, Toplist.
  - **Center top (`#main_shell`, `width: 65%`, `height: 60.3%`):** Single tabbed `xterm.js` terminal (up to 5 tabs).
  - **Right column (`#mod_column_right`, `width: 17%`):** Stacked network stack — Netstat, LocationGlobe (3D Earth), Conninfo.
  - **Bottom left (`#filesystem`, `width: 43vw`, `height: 30vh`):** CWD-following file browser.
  - **Bottom right (`#keyboard`, `width: 55.5vw`):** 5-row on-screen touch keyboard.
- **Not a window manager:** eDEX-UI occupies the whole screen as one Electron window (`useFullscreen: true` in `_boot.js`). It cannot tile arbitrary GUI apps, browsers, or editors. Only ~39% of screen area (`0.65 × 0.603`) is given to the primary workspace (the terminal); **~61% of pixels are permanent chrome/telemetry/virtual-keyboard**.
- **Built-in escape hatches prove spatial friction:**
  - `src/assets/themes/tron-notype.json` injects CSS hiding `#keyboard` (`display:none`) and expanding `#filesystem` to `100vw`.
  - `src/assets/themes/tron-disrupted.json` moves both telemetry columns to the left so the main shell sits wider on the right.
  - `src/assets/css/extra_ratios.css` hides `#filesystem` completely on 4:3 and 5:4 displays because the fixed layout collapses.

### *Tron: Legacy*
- **ENCOM Board Room (`gmunk.com/TRON-Board-Room`):** Asymmetric **modular grid projection** — a central hero canvas (OS-12 launch / HexVirus globe / live video takeover) flanked by structured perimeter telemetry/news feeds, separated from the **horizontal capacitive Light Table** where executives trigger actions.
- **Dillinger's ENCOM workstation & Flynn's SolarOS 4.0.1 workstation (`jtnimoy.cc`, film stills):**
  - **Nested split-pane tiling:** Nimoy recorded real `emacs` `eshell` sessions *"splitting the editor into nested panes and running different modes"* — directly mirroring modern tiling Wayland compositors!
  - **Dedicated status + utility zones:** Flynn's SolarOS 4.0.1 screen pairs real UNIX diagnostic panes (GNU `top`, Linux `iostat`) alongside the interactive shell, while an embedded glass desk surface holds the touch keyboard and lower-right amber power controls.

---

## 3. Interaction Patterns

### eDEX-UI
- **Theatrical boot sequence (`src/_renderer.js:L210-415`, `src/assets/css/boot_screen.css`):** Scrolls a fake kernel log (`src/assets/misc/boot_log.txt`), displays a glitching title (`derezzer_top`/`derezzer_bottom` 50 ms `clip-path` jitter), then sequentially expands `#main_shell`, `#keyboard` (brightness flash 170%→100% + width reveal), `#filesystem`, and telemetry columns. A `nointro` setting exists because repeating a multi-second boot animation becomes friction on daily restarts.
- **CWD-coupled filesystem & inline modals (`src/classes/filesystem.class.js`, `fuzzyFinder.class.js`, `docReader.class.js`, `mediaPlayer.class.js`, `modal.class.js`):** On Linux/macOS, the terminal polls the TTY's CWD (`terminal.class.js:L366-407`, every 1000 ms) so the bottom filesystem pane automatically tracks `cd`. Clicking a folder runs `cd`; clicking a file inserts its path or opens an inline modal viewer (PDF via `pdfjs-dist`, images/video/audio via `mediaPlayer`, full process list via `toplist` modal).
- **Theme & keyboard hot-switching (`src/_renderer.js:L70-90`):** Changing themes or keyboard layouts applies live without restarting the session.
- **Cursor-hiding option (`nocursor` in `_renderer.js:L126`):** Hides the pointer completely for pure-touch or kiosk setups (unusable on a general desktop with GUI apps).

### *Tron: Legacy*
- **Direct surface manipulation + keyboard authenticity:** Two distinct modes appear in the film:
  1. **Touch/glass-table macros** (ENCOM CEO launching OS-12; Dillinger shutting down the Marvin hack; Flynn placing a hand on a glass surface to summon a control panel) — fast, single-purpose physical triggers.
  2. **Keyboard-driven UNIX power-user workflows** (Dillinger's `ps | grep` + POSIX `kill` in `emacs` `eshell`; Sam's `whoami`, `uname -a`, `history`, `vi` on Flynn's SolarOS terminal) — zero mouse-chasing, composable text commands.
- **Modal, task-scoped inspection:** Complex visualizations (Quorra's DNA HexSphere / IsoSurface, Rectifier disc extraction) appear only while actively inspecting a specific object and dismiss afterward — they do not permanently occupy the working viewport.

---

## 4. Telemetry Patterns

### eDEX-UI (exact primary-source polling & render budget)
Every telemetry module in `src/classes/*.class.js` runs on an unconditional `setInterval` or `requestAnimationFrame` loop via Electron + a multithreaded `systeminformation` worker (`src/_multithread.js`). None pause when hidden, occluded, idle, or on battery.

| Module (`src/classes/`) | Metrics Shown | Polling / Render Loop | Power / CPU Impact |
| --- | --- | --- | --- |
| `locationGlobe.class.js` | 3D rotating Earth + GeoIP markers & arcs (`encom-globe.js` / WebGL) | **`requestAnimationFrame` (60–144 fps)** + `1000 ms` loc + `3000 ms` `networkConnections` | **Severe:** Continuous GPU/WebGL wakeups forever; prevents GPU RC6/deep sleep. |
| `conninfo.class.js` | Live TX/RX bandwidth graphs (`SmoothieChart`) | **2× Canvas @ `limitFPS: 40`** + `1000 ms` `networkStats` | **High:** 40 fps continuous canvas repaints even at 0 B/s. |
| `cpuinfo.class.js` | Dual core-half load graphs (`SmoothieChart`), temp, clock, task count | **2× Canvas @ `limitFPS: 30`** + `500 ms` `currentLoad` + `1000 ms` `cpu` + `2000 ms` `cpuTemperature` + `5000 ms` `processes` | **High:** 500 ms polling + 30 fps canvas redraws prevent CPU package C-states. |
| `ramwatcher.class.js` | 440-dot shuffled RAM matrix + swap bar | `1500 ms` `mem()` mutating **440 DOM `<div>`s** | **Medium-High:** Forces Chromium style/layout recalc across 440 nodes every 1.5 s. |
| `toplist.class.js` | Top 5 processes (CPU/RAM) + modal full list | `2000 ms` `processes()` (`1000 ms` in modal) | **Medium-High:** Full `/proc` scan every 1–2 s (duplicates `cpuinfo`'s 5 s scan). |
| `netstat.class.js` | Active interface, IPv4, online state, ping | `2000 ms` `networkInterfaces` + ping | **Medium:** Periodic network/interface polling + wakeups. |
| `clock.class.js` | HH:MM:SS digital clock | `1000 ms` | **Low-Medium:** Seconds tick forces a 1 Hz redraw forever. |
| `sysinfo.class.js` | Date, uptime, OS type, power/battery | `3000 ms` `battery()` + `60000 ms` uptime | **Low-Medium:** Polls battery instead of subscribing to UPower D-Bus events. |
| `filesystem.class.js` + `terminal.class.js` | CWD directory contents | `1000 ms` directory tick + `1000 ms` TTY CWD poll | **Medium:** Polling instead of `inotify` + OSC-7 shell CWD escape sequences. |
| `hardwareInspector.class.js` | Manufacturer, model, chassis | `20000 ms` `system()` + `chassis()` | **Wasteful:** Polls immutable DMI hardware strings forever. |

Add Chromium/Electron's multi-process baseline (`ignore-gpu-blocklist`, `enable-gpu-rasterization` in `src/_boot.js`), plus `xterm-addon-webgl`, and eDEX-UI sustains high idle CPU/GPU draw even when the user is reading text.

### *Tron: Legacy*
- **Authentic, sparse diagnostic telemetry:** Flynn's SolarOS terminal displays real `top` and `iostat` readouts inside normal terminal panes rather than bespoke always-on 3D widgets.
- **Event-driven dramatic visualizations:** The HexVirus globe and Rectifier disc defragmentation rings are presentation/inspection views triggered for a specific operational event, not permanent desktop wallpaper.

---

## 5. Keyboard Patterns

### eDEX-UI (`src/_boot.js`, `src/_renderer.js:L1047-1110`, `src/classes/keyboard.class.js`)
- **Chorded `Ctrl+Shift+*` global shortcuts (`_boot.js`):**
  - Terminal: `Ctrl+Shift+C`/`V` (copy/paste), `Ctrl+Tab` / `Ctrl+Shift+Tab` / `Ctrl+1..5` (`TAB_X`) for tab switching.
  - Modals & views: `Ctrl+Shift+F` (fuzzy finder), `Ctrl+Shift+S` (settings), `Ctrl+Shift+K` (shortcuts editor), `Ctrl+Shift+L` (FS list/grid toggle), `Ctrl+Shift+H` (dotfiles toggle), `Ctrl+Shift+P` (keyboard password mode).
  - User-defined shell macros: e.g., `Ctrl+Shift+Alt+Space` → command string.
  - *Caveat:* Uses Electron's `globalShortcut.register()` which intercepts chords globally and conflicts with standard terminal/app bindings if extended to a full desktop (e.g., `Ctrl+X` conflicts with `nano`/readline/Emacs!).
- **Real-time physical-to-virtual keyboard mirroring (`keyboard.class.js`):** Highlights every physical key pressed on the 5-row on-screen keyboard (`55.5vw` wide), with a `data-password-mode="true"` dimming toggle (`Ctrl+Shift+P`) to avoid shoulder-surfing passwords.

### *Tron: Legacy*
- **Keyboard-first tiling & modal power workflows (`jtnimoy.cc`):** `emacs` `eshell` nested pane splitting, standard POSIX CLI composition (`ps | grep`, `kill`), and `vi` editing — no mouse required for primary work.
- **Dedicated hardware/surface action triggers:** Distinct, isolated power/kill controls (lower-right amber controls on Dillinger's and Flynn's desks) separated from typing space to prevent accidental activation.

---

## 6. Audio Patterns

### eDEX-UI (`src/classes/audiofx.class.js` + call sites)
Loads 13 WAV samples via `Howler.js` (Web Audio API), explicitly split into two tiers:
1. **High-frequency feedback audio** (can be muted independently via `disableFeedbackAudio: true`):
   - `stdin.wav` (vol `0.4`): plays on **every keystroke** (`keyboard.class.js:L184,316`).
   - `stdout.wav` (vol `0.4`): plays on **every terminal stdout chunk** (`terminal.class.js:L198`) — causes rapid-fire audio spam during builds, logs, or `cat`!
   - `folder.wav`: directory change (`filesystem.class.js:L494`).
   - `granted.wav`: Enter key / boot OK (`keyboard.class.js:L143,350`, `_renderer.js:L237`).
2. **Discrete state/transition cues:** `expand.wav` (shell open), `panels.wav` (HUD reveal), `keyboard.wav` (keyboard reveal), `theme.wav` (title/theme switch), `scan.wav` (globe init), `info.wav`, `alarm.wav`, `error.wav`, `denied.wav` (modal outcomes).

### *Tron: Legacy* (Skywalker Sound — Addison Teague, Mix Online 2011)
- **Frequency-space coexistence:** Sound designer Addison Teague explained that every SFX was auditioned *against* the Daft Punk score so effects occupied open frequency bands rather than fighting music or speech.
- **Crisp high-frequency transients vs. reserved low-end weight:** Routine UI/light actions use clean, short high-frequency transients; low-frequency weight is reserved strictly for major power-up / system-state transitions.
- **Pitch-bending over loudness:** Short pitch-bent cues cut through background audio at low volume because *"the brain latches onto a sound that is changing, and singles it out."*

---

## 7. Translation Matrix for `grid-wm` (Daily-Driver Wayland Desktop)

`grid-wm` targets a real daily-driver Wayland desktop (`smithay` compositor, single-process `sctk` + `tiny-skia` + `cosmic-text` HUD daemon with explicit damage regions and zero idle loops, event-driven `grid-telemetry`, and on-demand `iced` companion apps — per `docs/architecture.md` and `AGENTS.md`).

| Pattern | Source | Verdict | Daily-Driver Usability & Battery Rationale | Concrete `grid-wm` Mapping |
| --- | --- | --- | --- | --- |
| **Obsidian `#05080d` ground + high-contrast `#aacfd1` cyan + amber alert accent** | Both | **Adopt** | ~12.4:1 contrast is crisp for long coding sessions; dark ground saves significant OLED power; dual cyan/amber encoding gives instant semantic hierarchy (normal vs. alert/power/destructive). | `crates/grid-theme` core token set; enforce WCAG AA (≥4.5:1) even on secondary labels (raise eDEX's `0.3` alpha). |
| **Chamfered hairline borders, corner ticks, anti-greeble restraint** | Both | **Adopt** | Delivers unmistakable *Tron: Legacy* identity with tiny `tiny-skia` vector primitives and near-zero pixel damage. | `grid-hud` panels & `grid-compositor` focus borders; avoid gratuitous decorative noise. |
| **Condensed geometric sans (HUD) + crisp monospace (content)** | Both | **Adopt** | Clear visual separation between system chrome and user content; renders sharply with `cosmic-text` at HiDPI. | `grid-theme` font roles; use logical `px`/`pt` + Wayland fractional scaling instead of eDEX's `vh`/`vw`. |
| **Nested split-pane tiling** | *Tron: Legacy* (`emacs` panes) | **Adopt** | Maximizes usable workspace (~90%+ of screen vs. eDEX's ~39%) for real browsers, editors, and terminals. | `crates/grid-layout` pure tiling engine + `grid-compositor`. |
| **Compact, collapsible perimeter HUD (1 bar or toggleable side rail)** | Adapted from ENCOM Board Room + eDEX | **Adapt** | Permanent 34%-width telemetry columns waste space on 13–14" laptops; a slim top/edge HUD bar + hotkey-toggled telemetry drawer gives the aesthetic without stealing viewport. | Single-process `grid-hud` (`wlr-layer-shell`); pause telemetry when drawer is hidden. |
| **On-demand modal launcher, fuzzy finder, & file/system companion apps** | Both | **Adopt** | Matches *Tron*'s task-scoped inspection and eDEX's `Ctrl+Shift+F` workflow while using **0 W when closed**. | `apps/*` (`iced` companion apps) launched via `Super` keybindings. |
| **Dedicated `Super` WM keybindings + isolated power/session menu** | *Tron: Legacy* + Wayland norm | **Adapt** | Never steal `Ctrl+X` or `Ctrl+Shift+*` from terminals/editors (eDEX's `globalShortcut` flaw). Keep power/destructive controls visually separated in amber. | `grid-compositor` `Super`-prefixed keymap; amber power overlay. |
| **Event-driven & throttled telemetry (kernel events + 2–5 s step sparklines)** | Adapted from both | **Adapt** | Replaces eDEX's 14 `setInterval` timers and 30–40 fps `SmoothieChart`s with `UPower` D-Bus (battery), `netlink` (network), `inotify`/OSC-7 (CWD), static-once DMI reads, and 1–5 s damage-clipped `tiny-skia` step graphs. Drop seconds from idle clock (1/min redraw). | `crates/grid-telemetry` + `grid-hud` explicit damage regions. |
| **Optional, discrete-only diegetic audio (opt-in, off by default on battery)** | Both | **Adapt** | Per-keystroke (`stdin.wav`) and per-output (`stdout.wav`) audio causes severe fatigue and keeps audio hardware awake (preventing codec power-save). Brief, low-volume pitch-bent transients on discrete events (workspace switch, error, notification, lock) work well if opt-in and auto-suspended when idle. | Post-v1 or opt-in event-triggered cue daemon; never per-keystroke/stdout. |
| **Unthrottled 3D WebGL rotating globe & continuous 30–40 fps charts** | eDEX-UI | **Reject** | Single worst battery killer: prevents GPU/CPU deep sleep states and adds zero daily utility. | Explicitly forbidden by `AGENTS.md` power hygiene (no idle 60 fps loops). |
| **Always-on virtual keyboard (55.5vw) & physical keystroke mirroring** | eDEX-UI / Flynn's desk | **Reject** | Consumes ~17% of total screen area on physical-keyboard laptops and leaks passwords unless manually dimmed. | Out of scope for v1 (per Map #1: touch/tablet modes are post-v1). |
| **Multi-second blocking boot log & glitch-title ritual** | eDEX-UI | **Reject** | Delays time-to-work on every login/resume; even eDEX added `nointro` to bypass it. | Instant compositor startup; at most a ≤200 ms non-blocking fade/rez on discrete workspace/window creation. |
| **Skewed 35° parallelogram tabs + `scale(1.2)` overflow & `nocursor`** | eDEX-UI | **Reject** | Skewed hitboxes waste horizontal tab space, clip long window titles, and cause visual jitter; `nocursor` breaks pointer-driven GUI apps. | Clean chamfered or orthogonal rectangular tabs with clear active-state inversion. |
| **440-node randomly shuffled RAM dot matrix** | eDEX-UI | **Reject** | Shuffled dots convey no spatial meaning beyond a single percentage bar while multiplying redraw area. | Compact segmented bar or numeric readout with exact dirty-rect updates. |

---

## 8. Primary Sources Cited

1. **eDEX-UI v2.2.8 Source Code** — Gabriel Saillard (`GitSquared/edex-ui`, archived Oct 2021):
   - `README.md`, `src/package.json`, `src/_boot.js`, `src/_renderer.js`, `src/_multithread.js`, `src/ui.html`
   - `src/assets/themes/tron.json`, `tron-notype.json`, `tron-disrupted.json`
   - `src/assets/css/main.css`, `mod_column.css`, `main_shell.css`, `filesystem.css`, `keyboard.css`, `boot_screen.css`, `extra_ratios.css`
   - `src/classes/audiofx.class.js`, `clock.class.js`, `conninfo.class.js`, `cpuinfo.class.js`, `filesystem.class.js`, `hardwareInspector.class.js`, `keyboard.class.js`, `locationGlobe.class.js`, `netstat.class.js`, `ramwatcher.class.js`, `sysinfo.class.js`, `terminal.class.js`, `toplist.class.js`
   - Repository: <https://github.com/GitSquared/edex-ui>
2. **Bradley G Munkowitz (GMUNK) — *Tron: Legacy* Graphics Design Director (Digital Domain):**
   - Official case studies: <https://gmunk.com/TRON-Legacy> and <https://gmunk.com/TRON-Board-Room>
   - *Inventing Interactive* interview (March 2, 2011): <https://inventinginteractive.com/2011/03/02/interview-gmunk/>
   - *Pushing Pixels* interview (June 1, 2011): <https://www.pushing-pixels.org/2011/06/01/visual-effects-of-tron-legacy-and-beyond-conversation-with-gmunk.html>
3. **Josh Nimoy (`jtnimoy`) — *Tron: Legacy* Graphics Code Artist (Digital Domain):**
   - Project writeup on C++/OpenFrameworks (`HexVirus`, `TronLines`, `Egyptian`, `Quorra Heart`) and UNIX/`emacs` `eshell` terminal capture: <https://jtnimoy.cc/item.php%3Fhandle=14881671-tron-legacy.html>
4. **Addison Teague (Skywalker Sound) — *Tron: Legacy* Supervising Sound Editor / Sound Designer:**
   - *Mix Online* interview (January 11, 2011): <https://www.mixonline.com/sfp/oscar-sound-watch-daft-punk-score-and-sfx-blend-together-tron-legacy-383963>
5. **SolarOS 4.0.1 / Flynn's Workstation Frame Analysis:**
   - Tron Wiki SolarOS reference (`top`, `iostat`, `uname -a`, amber power controls): <https://tron.fandom.com/wiki/SolarOS>
6. **`grid-wm` Architecture & Constraints:**
   - `docs/architecture.md` and `AGENTS.md` in `iXialumy/grid-wm`.
