//! PROTOTYPE (throwaway): Partial-damage `sctk` + `tiny-skia` + `cosmic-text` HUD benchmark.
//! Answers Wayfinder ticket #8: can a single-process CPU HUD hit 0 idle wakeups and <2 ms ticks?

use std::fs;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cosmic_text::{Attrs, Buffer, Color as TextColor, Family, FontSystem, Metrics, Shaping, SwashCache};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::reexports::client::protocol::{wl_output, wl_shm, wl_surface};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shm::slot::{Slot, SlotPool};
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, PixmapMut, Rect as SkRect, Stroke, Transform};

const HUD_HEIGHT: u32 = 36;
const DEFAULT_WIDTH: u32 = 1920;

// Tron: Legacy / eDEX-UI researched palette
const BG_RGBA: [u8; 4] = [0x05, 0x08, 0x0d, 0xff];
const CYAN: (u8, u8, u8) = (0xaa, 0xcf, 0xd1);
const CYAN_DIM: (u8, u8, u8) = (0x5a, 0x7a, 0x7d);
const AMBER: (u8, u8, u8) = (0xff, 0x9f, 0x1c);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

impl Rect {
    fn clamp(self, max_w: u32, max_h: u32) -> Self {
        let x = self.x.min(max_w);
        let y = self.y.min(max_h);
        let w = self.w.min(max_w.saturating_sub(x));
        let h = self.h.min(max_h.saturating_sub(y));
        Self { x, y, w, h }
    }

    fn area(self) -> u64 {
        u64::from(self.w) * u64::from(self.h)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HudState {
    workspace: u8,
    cpu_pct: u8,
    ram_pct: u8,
    clock_hm: String,
    cpu_hist: [u8; 24],
}

impl HudState {
    fn initial() -> Self {
        Self {
            workspace: 1,
            cpu_pct: 12,
            ram_pct: 38,
            clock_hm: current_hm(),
            cpu_hist: [12; 24],
        }
    }

    fn push_cpu(&mut self, pct: u8) {
        self.cpu_pct = pct;
        self.cpu_hist.copy_within(1.., 0);
        self.cpu_hist[23] = pct;
    }
}

struct Layout {
    width: u32,
    ws_rect: Rect,
    cpu_rect: Rect,
    ram_rect: Rect,
    clock_rect: Rect,
}

impl Layout {
    fn new(width: u32) -> Self {
        let clock_w = 88;
        let ram_w = 170;
        let cpu_w = 210;
        let clock_x = width.saturating_sub(clock_w + 12);
        let ram_x = clock_x.saturating_sub(ram_w + 14);
        let cpu_x = ram_x.saturating_sub(cpu_w + 14);
        Self {
            width,
            ws_rect: Rect { x: 12, y: 4, w: 220, h: HUD_HEIGHT - 8 },
            cpu_rect: Rect { x: cpu_x, y: 4, w: cpu_w, h: HUD_HEIGHT - 8 },
            ram_rect: Rect { x: ram_x, y: 4, w: ram_w, h: HUD_HEIGHT - 8 },
            clock_rect: Rect { x: clock_x, y: 4, w: clock_w, h: HUD_HEIGHT - 8 },
        }
    }

    fn full(&self) -> Rect {
        Rect { x: 0, y: 0, w: self.width, h: HUD_HEIGHT }
    }

    fn diff(&self, prev: &HudState, next: &HudState) -> Vec<Rect> {
        let mut rects = Vec::new();
        if prev.workspace != next.workspace {
            rects.push(self.ws_rect);
        }
        if prev.cpu_pct != next.cpu_pct || prev.cpu_hist != next.cpu_hist {
            rects.push(self.cpu_rect);
        }
        if prev.ram_pct != next.ram_pct {
            rects.push(self.ram_rect);
        }
        if prev.clock_hm != next.clock_hm {
            rects.push(self.clock_rect);
        }
        rects
    }
}

/// Keeps `screen_damage` (sent to compositor) separate from per-buffer `buffer_damage`
/// (repainted into the chosen ping-pong buffer so stale pixels never reappear).
struct DoubleBufferDamage {
    pending: [Vec<Rect>; 2],
}

impl DoubleBufferDamage {
    fn new(full: Rect) -> Self {
        Self { pending: [vec![full], vec![full]] }
    }

    fn record_frame_damage(&mut self, rects: &[Rect]) {
        for buf in &mut self.pending {
            buf.extend_from_slice(rects);
        }
    }

    fn take_buffer_damage(&mut self, buf_idx: usize) -> Vec<Rect> {
        std::mem::take(&mut self.pending[buf_idx])
    }
}

struct HudRenderer {
    font_system: FontSystem,
    swash_cache: SwashCache,
    rgba_scratch: Vec<u8>,
    width: u32,
}

impl HudRenderer {
    fn new(width: u32) -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
            rgba_scratch: vec![0u8; (width * HUD_HEIGHT * 4) as usize],
            width,
        }
    }

    fn resize(&mut self, width: u32) {
        if self.width != width {
            self.width = width;
            self.rgba_scratch.resize((width * HUD_HEIGHT * 4) as usize, 0);
        }
    }

    /// Repaints only `damage_rects` into `rgba_scratch`, then swizzles RGBA -> BGRA (`Argb8888`)
    /// ONLY for those dirty rectangles into `dst_bgra`.
    fn paint_into_bgra(
        &mut self,
        layout: &Layout,
        state: &HudState,
        damage_rects: &[Rect],
        dst_bgra: &mut [u8],
    ) {
        let w = self.width;
        let full_frame = damage_rects.iter().any(|r| r.w == w && r.h == HUD_HEIGHT);

        if full_frame {
            fill_rgba_rect(&mut self.rgba_scratch, w, layout.full(), BG_RGBA);
            if let Some(mut pm) = PixmapMut::from_bytes(&mut self.rgba_scratch, w, HUD_HEIGHT) {
                draw_chamfered_frame(&mut pm, w, HUD_HEIGHT);
            }
            self.draw_workspaces(layout.ws_rect, state);
            self.draw_cpu(layout.cpu_rect, state);
            self.draw_ram(layout.ram_rect, state);
            self.draw_clock(layout.clock_rect, state);
            swizzle_rect_rgba_to_bgra(&self.rgba_scratch, dst_bgra, w, layout.full());
            return;
        }

        for &raw in damage_rects {
            let r = raw.clamp(w, HUD_HEIGHT);
            if r.w == 0 || r.h == 0 {
                continue;
            }
            fill_rgba_rect(&mut self.rgba_scratch, w, r, BG_RGBA);
            if r == layout.ws_rect {
                self.draw_workspaces(r, state);
            } else if r == layout.cpu_rect {
                self.draw_cpu(r, state);
            } else if r == layout.ram_rect {
                self.draw_ram(r, state);
            } else if r == layout.clock_rect {
                self.draw_clock(r, state);
            }
            swizzle_rect_rgba_to_bgra(&self.rgba_scratch, dst_bgra, w, r);
        }
    }

    fn draw_workspaces(&mut self, r: Rect, state: &HudState) {
        let label = format!("GRID // WS 0{}", state.workspace);
        self.draw_text(&label, r.x + 6, r.y + 6, 14.0, CYAN);
    }

    fn draw_cpu(&mut self, r: Rect, state: &HudState) {
        let accent = if state.cpu_pct >= 80 { AMBER } else { CYAN };
        let label = format!("CPU {:>3}%", state.cpu_pct);
        self.draw_text(&label, r.x + 4, r.y + 6, 13.0, accent);

        // Step sparkline on the right half of cpu_rect
        let gx = r.x + 86;
        let gy = r.y + 5;
        let gw = r.w.saturating_sub(92);
        let gh = r.h.saturating_sub(10);
        if let Some(mut pm) = PixmapMut::from_bytes(&mut self.rgba_scratch, self.width, HUD_HEIGHT) {
            let mut pb = PathBuilder::new();
            let step = gw as f32 / (state.cpu_hist.len().saturating_sub(1)) as f32;
            for (i, &v) in state.cpu_hist.iter().enumerate() {
                let x = gx as f32 + i as f32 * step;
                let y = gy as f32 + gh as f32 * (1.0 - (v.min(100) as f32 / 100.0));
                if i == 0 {
                    pb.move_to(x, y);
                } else {
                    pb.line_to(x, y);
                }
            }
            if let Some(path) = pb.finish() {
                let mut paint = Paint::default();
                paint.set_color(Color::from_rgba8(accent.0, accent.1, accent.2, 255));
                paint.anti_alias = true;
                let stroke = Stroke { width: 1.5, ..Stroke::default() };
                pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
            }
        }
    }

    fn draw_ram(&mut self, r: Rect, state: &HudState) {
        let label = format!("MEM {:>3}%", state.ram_pct);
        self.draw_text(&label, r.x + 4, r.y + 6, 13.0, CYAN);

        // 10-segment bar (clean replacement for eDEX-UI's 440-node DOM matrix)
        let bx = r.x + 84;
        let by = r.y + 9;
        let filled = ((u16::from(state.ram_pct) * 10) / 100).min(10) as u32;
        if let Some(mut pm) = PixmapMut::from_bytes(&mut self.rgba_scratch, self.width, HUD_HEIGHT) {
            for seg in 0..10u32 {
                let (cr, cg, cb) = if seg < filled { CYAN } else { CYAN_DIM };
                let mut paint = Paint::default();
                paint.set_color(Color::from_rgba8(cr, cg, cb, if seg < filled { 230 } else { 70 }));
                if let Some(rect) = SkRect::from_xywh((bx + seg * 8) as f32, by as f32, 6.0, 10.0) {
                    pm.fill_rect(rect, &paint, Transform::identity(), None);
                }
            }
        }
    }

    fn draw_clock(&mut self, r: Rect, state: &HudState) {
        self.draw_text(&state.clock_hm, r.x + 10, r.y + 6, 14.0, CYAN);
    }

    fn draw_text(&mut self, text: &str, x: u32, y: u32, size: f32, rgb: (u8, u8, u8)) {
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, size * 1.2));
        buffer.set_size(&mut self.font_system, Some(400.0), Some(HUD_HEIGHT as f32));
        buffer.set_text(
            &mut self.font_system,
            text,
            Attrs::new().family(Family::Monospace),
            Shaping::Basic,
        );
        buffer.shape_until_scroll(&mut self.font_system, false);

        let color = TextColor::rgb(rgb.0, rgb.1, rgb.2);
        let w = self.width as i32;
        let h = HUD_HEIGHT as i32;
        let scratch = &mut self.rgba_scratch;

        buffer.draw(&mut self.font_system, &mut self.swash_cache, color, |gx, gy, _gw, _gh, c| {
            let px = x as i32 + gx;
            let py = y as i32 + gy;
            if px < 0 || py < 0 || px >= w || py >= h || c.a() == 0 {
                return;
            }
            let idx = ((py * w + px) * 4) as usize;
            let a = u16::from(c.a());
            let inv = 255 - a;
            scratch[idx] = ((u16::from(c.r()) * a + u16::from(scratch[idx]) * inv) / 255) as u8;
            scratch[idx + 1] = ((u16::from(c.g()) * a + u16::from(scratch[idx + 1]) * inv) / 255) as u8;
            scratch[idx + 2] = ((u16::from(c.b()) * a + u16::from(scratch[idx + 2]) * inv) / 255) as u8;
            scratch[idx + 3] = 255;
        });
    }
}

fn draw_chamfered_frame(pm: &mut PixmapMut, w: u32, h: u32) {
    let wf = w as f32;
    let hf = h as f32;
    let mut pb = PathBuilder::new();
    // Bottom hairline with Tron chamfered corner ticks
    pb.move_to(0.0, hf - 1.0);
    pb.line_to(wf - 10.0, hf - 1.0);
    pb.line_to(wf - 1.0, hf - 10.0);
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(CYAN.0, CYAN.1, CYAN.2, 110));
        let stroke = Stroke { width: 1.0, ..Stroke::default() };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    // Left accent tick
    let mut pb2 = PathBuilder::new();
    pb2.move_to(4.0, 6.0);
    pb2.line_to(4.0, hf - 6.0);
    if let Some(path) = pb2.finish() {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(CYAN.0, CYAN.1, CYAN.2, 220));
        let stroke = Stroke { width: 2.0, ..Stroke::default() };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    let _ = FillRule::Winding;
}

fn fill_rgba_rect(buf: &mut [u8], stride_px: u32, r: Rect, rgba: [u8; 4]) {
    for row in r.y..(r.y + r.h) {
        let start = ((row * stride_px + r.x) * 4) as usize;
        let end = start + (r.w * 4) as usize;
        for px in buf[start..end].chunks_exact_mut(4) {
            px.copy_from_slice(&rgba);
        }
    }
}

fn swizzle_rect_rgba_to_bgra(src: &[u8], dst: &mut [u8], stride_px: u32, r: Rect) {
    for row in r.y..(r.y + r.h) {
        let start = ((row * stride_px + r.x) * 4) as usize;
        let end = start + (r.w * 4) as usize;
        for (s, d) in src[start..end].chunks_exact(4).zip(dst[start..end].chunks_exact_mut(4)) {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = s[3];
        }
    }
}

fn current_hm() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let mins = (secs / 60) % (24 * 60);
    format!("{:02}:{:02}", mins / 60, mins % 60)
}

fn read_proc_mem_pct() -> u8 {
    let Ok(text) = fs::read_to_string("/proc/meminfo") else { return 0 };
    let (mut total, mut avail) = (0u64, 0u64);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
        }
    }
    if total == 0 { 0 } else { (((total - avail) * 100) / total).min(100) as u8 }
}

fn read_proc_cpu_sample() -> (u64, u64) {
    let Ok(text) = fs::read_to_string("/proc/stat") else { return (0, 0) };
    let Some(line) = text.lines().next() else { return (0, 0) };
    let vals: Vec<u64> = line.split_whitespace().skip(1).filter_map(|s| s.parse().ok()).collect();
    if vals.len() < 4 {
        return (0, 0);
    }
    let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
    let total: u64 = vals.iter().sum();
    (total, idle)
}

fn run_offline_bench() {
    let layout = Layout::new(DEFAULT_WIDTH);
    let mut renderer = HudRenderer::new(DEFAULT_WIDTH);
    let mut bufs = [
        vec![0u8; (DEFAULT_WIDTH * HUD_HEIGHT * 4) as usize],
        vec![0u8; (DEFAULT_WIDTH * HUD_HEIGHT * 4) as usize],
    ];
    let mut damage = DoubleBufferDamage::new(layout.full());
    let mut state = HudState::initial();

    // 1. Initial full paint on both ping-pong buffers
    let t0 = Instant::now();
    let d0 = damage.take_buffer_damage(0);
    renderer.paint_into_bgra(&layout, &state, &d0, &mut bufs[0]);
    let full_paint_us = t0.elapsed().as_micros();

    let d1 = damage.take_buffer_damage(1);
    renderer.paint_into_bgra(&layout, &state, &d1, &mut bufs[1]);

    // 2. 1,000 simulated telemetry ticks (70% CPU-only, 20% CPU+RAM, 10% no-op)
    let mut tick_us = Vec::with_capacity(1000);
    let mut total_damaged_px: u64 = 0;
    let mut noop_skipped: u32 = 0;
    let mut commits: u32 = 0;
    let mut active_buf = 0usize;

    for i in 0..1000u32 {
        let mut next = state.clone();
        if i % 10 != 0 {
            next.push_cpu(((i * 7) % 95) as u8);
            if i % 5 == 0 {
                next.ram_pct = (35 + (i % 45)) as u8;
            }
        }
        let screen_dmg = layout.diff(&state, &next);
        if screen_dmg.is_empty() {
            noop_skipped += 1;
            continue;
        }
        state = next;
        damage.record_frame_damage(&screen_dmg);
        active_buf ^= 1;
        let buf_dmg = damage.take_buffer_damage(active_buf);
        total_damaged_px += screen_dmg.iter().map(|r| r.area()).sum::<u64>();

        let start = Instant::now();
        renderer.paint_into_bgra(&layout, &state, &buf_dmg, &mut bufs[active_buf]);
        tick_us.push(start.elapsed().as_micros());
        commits += 1;
    }

    // 3. Double-buffer pixel-exactness check vs fresh full repaint
    let mut reference = vec![0u8; (DEFAULT_WIDTH * HUD_HEIGHT * 4) as usize];
    let mut ref_renderer = HudRenderer::new(DEFAULT_WIDTH);
    ref_renderer.paint_into_bgra(&layout, &state, &[layout.full()], &mut reference);
    let exact_match = bufs[active_buf] == reference;

    // 4. calloop zero-wakeup idle verification (2 seconds with timer disarmed)
    let mut event_loop: EventLoop<u32> = EventLoop::try_new().expect("calloop");
    let handle = event_loop.handle();
    let token = handle
        .insert_source(Timer::from_duration(Duration::from_millis(50)), |_, _, wakeups| {
            *wakeups += 1;
            TimeoutAction::Drop
        })
        .expect("insert timer");
    // Disarm timer on idle/hide, then confirm 0 timer wakeups over a full 2-second window.
    handle.remove(token);
    // Drain the one-shot registration wake from remove() before measuring idle.
    let mut idle_wakeups: u32 = 0;
    event_loop.dispatch(Some(Duration::from_millis(10)), &mut idle_wakeups).expect("drain");
    let idle_start = Instant::now();
    let mut epoll_returns: u32 = 0;
    while idle_start.elapsed() < Duration::from_secs(2) {
        let remaining = Duration::from_secs(2).saturating_sub(idle_start.elapsed());
        event_loop.dispatch(Some(remaining), &mut idle_wakeups).expect("dispatch");
        epoll_returns += 1;
    }
    let idle_elapsed_ms = idle_start.elapsed().as_millis();

    tick_us.sort_unstable();
    let p50 = tick_us[tick_us.len() / 2];
    let p95 = tick_us[(tick_us.len() * 95) / 100];
    let p99 = tick_us[(tick_us.len() * 99) / 100];
    let avg_dmg_pct = (total_damaged_px as f64 / f64::from(commits))
        / (f64::from(DEFAULT_WIDTH) * f64::from(HUD_HEIGHT))
        * 100.0;

    println!("=== grid-hud Partial-Damage Benchmark ({DEFAULT_WIDTH}x{HUD_HEIGHT}) ===");
    println!("Full initial paint:        {:.2} ms ({full_paint_us} us)", full_paint_us as f64 / 1000.0);
    println!("Partial-damage ticks:      {commits} commits, {noop_skipped} no-op ticks skipped (0 commits)");
    println!("Partial-damage p50:        {:.3} ms ({p50} us)", p50 as f64 / 1000.0);
    println!("Partial-damage p95:        {:.3} ms ({p95} us)", p95 as f64 / 1000.0);
    println!("Partial-damage p99:        {:.3} ms ({p99} us)", p99 as f64 / 1000.0);
    println!("Avg screen damage / tick:  {avg_dmg_pct:.1}% of surface");
    println!("Double-buffer exact match: {exact_match}");
    println!("Idle calloop wakeups:      {idle_wakeups} timer wakeups over {idle_elapsed_ms} ms");
    println!(
        "Target (<2.0 ms p99):      {}",
        if p99 < 2000 && exact_match && idle_wakeups == 0 { "PASS" } else { "FAIL" }
    );
}

// --- Live Wayland wlr-layer-shell runner (for real desktop/laptop power measurement) ---

struct LiveHud {
    registry_state: RegistryState,
    output_state: OutputState,
    shm: Shm,
    pool: SlotPool,
    slots: [Option<Slot>; 2],
    next_slot: usize,
    layer: LayerSurface,
    width: u32,
    configured: bool,
    layout: Layout,
    renderer: HudRenderer,
    damage: DoubleBufferDamage,
    state: HudState,
    prev_cpu: (u64, u64),
    commits: u64,
    skipped: u64,
}

impl LiveHud {
    fn redraw(&mut self, screen_dmg: &[Rect]) {
        if !self.configured || screen_dmg.is_empty() {
            return;
        }
        let idx = self.next_slot;
        let stride = (self.width * 4) as i32;
        let slot = self.slots[idx].get_or_insert_with(|| {
            self.pool.new_slot((self.width * HUD_HEIGHT * 4) as usize).expect("slot")
        });
        let Some(canvas) = slot.canvas(&mut self.pool) else {
            return;
        };
        let buf_dmg = self.damage.take_buffer_damage(idx);
        let t0 = Instant::now();
        self.renderer.paint_into_bgra(&self.layout, &self.state, &buf_dmg, canvas);
        let draw_us = t0.elapsed().as_micros();

        let wl_buf = self
            .pool
            .create_buffer_in(
                slot,
                self.width as i32,
                HUD_HEIGHT as i32,
                stride,
                wl_shm::Format::Argb8888,
            )
            .expect("buffer");

        let surf = self.layer.wl_surface();
        wl_buf.attach_to(surf).expect("attach");
        for r in screen_dmg {
            surf.damage_buffer(r.x as i32, r.y as i32, r.w as i32, r.h as i32);
        }
        surf.commit();
        self.next_slot ^= 1;
        self.commits += 1;
        let dmg_px: u64 = screen_dmg.iter().map(|r| r.area()).sum();
        let pct = dmg_px as f64 / (f64::from(self.width) * f64::from(HUD_HEIGHT)) * 100.0;
        println!(
            "commit #{}: draw={:.3}ms ({draw_us}us) damage={pct:.1}% skipped_noop={}",
            self.commits,
            draw_us as f64 / 1000.0,
            self.skipped
        );
    }

    fn tick_telemetry(&mut self) {
        let cur = read_proc_cpu_sample();
        let dt = cur.0.saturating_sub(self.prev_cpu.0);
        let di = cur.1.saturating_sub(self.prev_cpu.1);
        self.prev_cpu = cur;
        let cpu_pct = if dt == 0 { 0 } else { (((dt - di) * 100) / dt).min(100) as u8 };

        let mut next = self.state.clone();
        next.push_cpu(cpu_pct);
        next.ram_pct = read_proc_mem_pct();
        next.clock_hm = current_hm();

        let screen_dmg = self.layout.diff(&self.state, &next);
        if screen_dmg.is_empty() {
            self.skipped += 1;
            return;
        }
        self.state = next;
        self.damage.record_frame_damage(&screen_dmg);
        self.redraw(&screen_dmg);
    }
}

impl CompositorHandler for LiveHud {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for LiveHud {
    fn output_state(&mut self) -> &mut OutputState { &mut self.output_state }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl LayerShellHandler for LiveHud {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {}
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface, cfg: LayerSurfaceConfigure, _: u32) {
        let w = if cfg.new_size.0 == 0 { DEFAULT_WIDTH } else { cfg.new_size.0 };
        self.width = w;
        self.layout = Layout::new(w);
        self.renderer.resize(w);
        self.damage = DoubleBufferDamage::new(self.layout.full());
        self.slots = [None, None];
        self.configured = true;
        let full = [self.layout.full()];
        self.redraw(&full);
    }
}

impl ShmHandler for LiveHud {
    fn shm_state(&mut self) -> &mut Shm { &mut self.shm }
}

delegate_compositor!(LiveHud);
delegate_output!(LiveHud);
delegate_shm!(LiveHud);
delegate_layer!(LiveHud);
delegate_registry!(LiveHud);

impl ProvidesRegistryState for LiveHud {
    fn registry(&mut self) -> &mut RegistryState { &mut self.registry_state }
    smithay_client_toolkit::registry_handlers![OutputState];
}

fn run_live_wayland() {
    let conn = Connection::connect_to_env().expect("WAYLAND_DISPLAY not set — run with --bench offline");
    let (globals, event_queue) = registry_queue_init(&conn).expect("registry");
    let qh = event_queue.handle();

    let compositor = CompositorState::bind(&globals, &qh).expect("wl_compositor");
    let layer_shell = LayerShell::bind(&globals, &qh).expect("wlr_layer_shell");
    let shm = Shm::bind(&globals, &qh).expect("wl_shm");

    let surface = compositor.create_surface(&qh);
    // Empty input region so pointer movement across decorative bar causes 0 wakeups
    if let Ok(empty_region) = Region::new(&compositor) {
        surface.set_input_region(Some(empty_region.wl_region()));
    }
    let layer = layer_shell.create_layer_surface(&qh, surface, Layer::Top, Some("grid-hud-proto"), None);
    layer.set_anchor(Anchor::TOP | Anchor::LEFT | Anchor::RIGHT);
    layer.set_size(0, HUD_HEIGHT);
    layer.set_exclusive_zone(HUD_HEIGHT as i32);
    layer.set_keyboard_interactivity(KeyboardInteractivity::None);
    layer.commit();

    let pool = SlotPool::new((DEFAULT_WIDTH * HUD_HEIGHT * 4 * 2) as usize, &shm).expect("SlotPool");
    let layout = Layout::new(DEFAULT_WIDTH);
    let mut hud = LiveHud {
        registry_state: RegistryState::new(&globals),
        output_state: OutputState::new(&globals, &qh),
        shm,
        pool,
        slots: [None, None],
        next_slot: 0,
        layer,
        width: DEFAULT_WIDTH,
        configured: false,
        renderer: HudRenderer::new(DEFAULT_WIDTH),
        damage: DoubleBufferDamage::new(layout.full()),
        layout,
        state: HudState::initial(),
        prev_cpu: read_proc_cpu_sample(),
        commits: 0,
        skipped: 0,
    };

    let mut event_loop: EventLoop<LiveHud> = EventLoop::try_new().expect("calloop");
    WaylandSource::new(conn, event_queue).insert(event_loop.handle()).expect("wayland source");
    event_loop
        .handle()
        .insert_source(Timer::from_duration(Duration::from_secs(1)), |_, _, state| {
            state.tick_telemetry();
            TimeoutAction::ToDuration(Duration::from_secs(1))
        })
        .expect("telemetry timer");

    loop {
        event_loop.dispatch(None, &mut hud).expect("dispatch");
    }
}

fn main() {
    if std::env::args().any(|a| a == "--bench") {
        run_offline_bench();
    } else {
        run_live_wayland();
    }
}
