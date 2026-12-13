//! Adaptive 33.3 ms load/pacing controller for native 30 FPS (base title frame time).
//!
//! Always monitors the **base title frame time** (pre-FG, once per title frame)
//! and VRAM/shared memory pressure (`crate::cardmem`), gently stepping `draw_scale`
//! down in smooth `3%` steps (clamped at `85%` minimum) when base frame time or VRAM
//! gets tight, and smoothly restoring headroom when the scene calms down.
//!
//! `small_cull_threshold` is never modified so peripheral trees and objects never
//! clip out at screen edges.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, Once, OnceLock};

const WINDOW: usize = 60;
const MIN_SCALE_PCT: u32 = 85;
const MAX_SCALE_PCT: u32 = 100;
const STEP_PCT: u32 = 3;

const DOWN_FRAMES: u32 = 20;
const FAST_DOWN_FRAMES: u32 = 12;
const UP_FRAMES: u32 = 120;
const SUMMARY_FRAMES: u64 = 300;

const REASON_OK: u8 = 0;
const REASON_P95: u8 = 1;
const REASON_AVG: u8 = 2;
const REASON_VRAM: u8 = 3;
const REASON_OFF: u8 = 4;

fn reason_str(code: u8) -> &'static str {
    match code {
        REASON_P95 => "p95",
        REASON_AVG => "avg",
        REASON_VRAM => "VRAM",
        REASON_OFF => "OFF",
        _ => "OK",
    }
}

static ENABLED_OVERRIDE: AtomicBool = AtomicBool::new(true);
static TARGET_MS_BITS: AtomicU64 = AtomicU64::new(0);
static SCALE_PCT: AtomicU64 = AtomicU64::new(MAX_SCALE_PCT as u64);
static DIRTY: AtomicBool = AtomicBool::new(false);
static REASON: AtomicU8 = AtomicU8::new(REASON_OK);
static QUEUE_DEPTH: AtomicU32 = AtomicU32::new(1);
static LAST_AVG_TENTHS: AtomicU32 = AtomicU32::new(0);

fn env_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VINEWOOD_ADAPTIVE_PACING")
            .ok()
            .map(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
            .unwrap_or(true)
    })
}

fn env_target_ms() -> f64 {
    static MS: OnceLock<f64> = OnceLock::new();
    *MS.get_or_init(|| {
        std::env::var("VINEWOOD_TARGET_FRAME_TIME_MS")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .map(|v| v.clamp(8.0, 100.0))
            .unwrap_or(33.3)
    })
}

/// Logs the startup banner confirming adaptive 30 FPS pacing & low-latency KBM queue settings.
pub(crate) fn log_startup_banner(max_frame_latency: u32, fg_active: bool, tight_8gb: bool) {
    QUEUE_DEPTH.store(max_frame_latency, Ordering::Relaxed);
    if !is_enabled() {
        REASON.store(REASON_OFF, Ordering::Relaxed);
    }
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let on = is_enabled();
        let target = target_ms();
        let queue = if fg_active {
            "FG".to_owned()
        } else if max_frame_latency > 0 {
            format!("waitable(max={max_frame_latency})")
        } else {
            "default".to_owned()
        };
        tracing::info!(
            adaptive_pacing = on,
            target_ms = format_args!("{target:.1}"),
            min_scale_pct = MIN_SCALE_PCT,
            swapchain_queue = %queue,
            tight_8gb,
            "pacing: adaptive 30 FPS controller {} | target {:.1} ms (base pre-FG) | min scale {}% | KBM swapchain queue {} | 8GB VRAM mode {}",
            if on { "ON" } else { "OFF" },
            target,
            MIN_SCALE_PCT,
            queue,
            if tight_8gb { "ON" } else { "OFF" },
        );
        println!(
            "pacing         adaptive={} target={:.1}ms min_scale={}% queue={} 8gb_vram={}",
            if on { "on" } else { "off" },
            target,
            MIN_SCALE_PCT,
            queue,
            if tight_8gb { "tight" } else { "standard" },
        );
    });
}

fn is_enabled() -> bool {
    env_enabled() && ENABLED_OVERRIDE.load(Ordering::Relaxed)
}

/// Enables or disables the adaptive pacing controller from settings.
pub fn set_enabled(on: bool) {
    ENABLED_OVERRIDE.store(on, Ordering::Relaxed);
    if !on {
        REASON.store(REASON_OFF, Ordering::Relaxed);
        if SCALE_PCT.swap(MAX_SCALE_PCT as u64, Ordering::Relaxed) != MAX_SCALE_PCT as u64 {
            DIRTY.store(true, Ordering::Release);
        }
    } else if REASON.load(Ordering::Relaxed) == REASON_OFF {
        REASON.store(REASON_OK, Ordering::Relaxed);
    }
}

/// Overrides the target frame time in milliseconds (default `33.3`).
pub fn set_target_ms(ms: f64) {
    let clamped = ms.clamp(8.0, 100.0);
    TARGET_MS_BITS.store(clamped.to_bits(), Ordering::Relaxed);
}

fn target_ms() -> f64 {
    let bits = TARGET_MS_BITS.load(Ordering::Relaxed);
    if bits != 0 {
        f64::from_bits(bits)
    } else {
        env_target_ms()
    }
}

/// Returns `true` once when the adaptive draw scale has changed since the last check.
pub fn take_dirty() -> bool {
    DIRTY.swap(false, Ordering::AcqRel)
}

/// Current adaptive draw-distance scale (`None` at 100%, `Some(0.85..=0.97)` when reduced).
pub fn adaptive_draw_scale() -> Option<f64> {
    if !is_enabled() {
        return None;
    }
    let pct = SCALE_PCT.load(Ordering::Relaxed) as u32;
    (pct < MAX_SCALE_PCT).then(|| f64::from(pct) / 100.0)
}

/// Snapshot for the expanded `F9` performance overlay.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OverlayStats {
    pub enabled: bool,
    pub scale_pct: u32,
    pub base_ms: f64,
    pub reason: &'static str,
    pub queue_depth: u32,
    pub fg_active: bool,
}

pub(crate) fn overlay_stats() -> OverlayStats {
    let fg_active = crate::dlssfg::generated_each() > 0 || crate::xefg::on();
    OverlayStats {
        enabled: is_enabled(),
        scale_pct: if is_enabled() { SCALE_PCT.load(Ordering::Relaxed) as u32 } else { MAX_SCALE_PCT },
        base_ms: f64::from(LAST_AVG_TENTHS.load(Ordering::Relaxed)) / 10.0,
        reason: if is_enabled() { reason_str(REASON.load(Ordering::Relaxed)) } else { "OFF" },
        queue_depth: QUEUE_DEPTH.load(Ordering::Relaxed),
        fg_active,
    }
}

#[derive(Debug, Clone, Copy)]
struct Stats {
    avg_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    max_ms: f64,
}

struct Controller {
    ring: [u32; WINDOW],
    len: usize,
    pos: usize,
    scale_pct: u32,
    hot: u32,
    calm: u32,
    cooldown: u32,
    frames: u64,
    last_reason: u8,
}

impl Controller {
    const fn new() -> Self {
        Self {
            ring: [0; WINDOW],
            len: 0,
            pos: 0,
            scale_pct: MAX_SCALE_PCT,
            hot: 0,
            calm: 0,
            cooldown: 0,
            frames: 0,
            last_reason: REASON_OK,
        }
    }

    fn push(&mut self, dt_us: u32) -> Option<Stats> {
        self.frames += 1;
        self.ring[self.pos] = dt_us;
        self.pos = (self.pos + 1) % WINDOW;
        if self.len < WINDOW {
            self.len += 1;
        }
        if self.len < 16 {
            return None;
        }
        let mut sorted = [0u32; WINDOW];
        sorted[..self.len].copy_from_slice(&self.ring[..self.len]);
        sorted[..self.len].sort_unstable();
        let sum: u64 = sorted[..self.len].iter().map(|&v| u64::from(v)).sum();
        let at = |q: f64| -> f64 {
            let idx = ((self.len - 1) as f64 * q).round() as usize;
            f64::from(sorted[idx]) / 1000.0
        };
        Some(Stats {
            avg_ms: (sum as f64 / self.len as f64) / 1000.0,
            p95_ms: at(0.95),
            p99_ms: at(0.99),
            max_ms: at(1.0),
        })
    }

    fn step(
        &mut self,
        dt_us: u32,
        target_ms: f64,
        vram_over: bool,
        vram_overflow: bool,
    ) -> (Option<(u32, u32, u8, Stats)>, Option<Stats>) {
        let Some(stats) = self.push(dt_us) else {
            return (None, None);
        };
        let reason = if vram_over || vram_overflow {
            REASON_VRAM
        } else if stats.avg_ms > target_ms * 1.02 {
            REASON_AVG
        } else if stats.p95_ms > target_ms * 1.06 {
            REASON_P95
        } else {
            REASON_OK
        };
        self.last_reason = reason;
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return (None, Some(stats));
        }
        let severe = vram_overflow || stats.avg_ms > target_ms * 1.08 || stats.p95_ms > target_ms * 1.18;
        if reason != REASON_OK {
            self.calm = 0;
            self.hot += 1;
            let threshold = if severe { FAST_DOWN_FRAMES } else { DOWN_FRAMES };
            if self.hot >= threshold && self.scale_pct > MIN_SCALE_PCT {
                self.hot = 0;
                self.cooldown = 20;
                let old_pct = self.scale_pct;
                self.scale_pct = self.scale_pct.saturating_sub(STEP_PCT).max(MIN_SCALE_PCT);
                return (Some((old_pct, self.scale_pct, reason, stats)), Some(stats));
            }
            return (None, Some(stats));
        }
        self.hot = 0;
        if stats.p95_ms < target_ms * 0.92 && stats.avg_ms < target_ms * 0.95 {
            self.calm += 1;
            if self.calm >= UP_FRAMES && self.scale_pct < MAX_SCALE_PCT {
                self.calm = 0;
                self.cooldown = 30;
                let old_pct = self.scale_pct;
                self.scale_pct = (self.scale_pct + STEP_PCT).min(MAX_SCALE_PCT);
                return (Some((old_pct, self.scale_pct, REASON_OK, stats)), Some(stats));
            }
        } else {
            self.calm = 0;
        }
        (None, Some(stats))
    }
}

static CONTROLLER: Mutex<Controller> = Mutex::new(Controller::new());

/// Records one **base title frame** interval (`dt_us`, pre-FG) and updates the adaptive 33.3 ms controller.
pub(crate) fn tick(dt_us: u32) {
    if !is_enabled() {
        REASON.store(REASON_OFF, Ordering::Relaxed);
        return;
    }
    if crate::pipeline::startup_active() {
        return;
    }
    let target = target_ms();
    let figs = crate::cardmem::figures();
    let vram_over = figs.is_some_and(|f| f.used > f.target());
    let vram_overflow = figs.is_some_and(|f| f.used >= f.budget);
    let mut ctrl = CONTROLLER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (changed, maybe_stats) = ctrl.step(dt_us, target, vram_over, vram_overflow);
    let frames = ctrl.frames;
    let current_pct = ctrl.scale_pct;
    let current_reason = ctrl.last_reason;
    drop(ctrl);

    REASON.store(current_reason, Ordering::Relaxed);
    if let Some(stats) = maybe_stats {
        LAST_AVG_TENTHS.store((stats.avg_ms * 10.0).round() as u32, Ordering::Relaxed);
    }

    let (vram_mb, target_mb, budget_mb) = figs.map_or((0, 0, 0), |f| (f.used >> 20, f.target() >> 20, f.budget >> 20));
    let shared_mb = crate::host::host()
        .and_then(|h| h.video_memory_groups())
        .map_or(0, |g| g[1][1] >> 20);

    if let Some((old_pct, new_pct, reason, stats)) = changed {
        SCALE_PCT.store(u64::from(new_pct), Ordering::Relaxed);
        DIRTY.store(true, Ordering::Release);
        tracing::info!(
            old_pct,
            new_pct,
            reason = reason_str(reason),
            target_ms = format_args!("{target:.1}"),
            base_avg_ms = format_args!("{:.1}", stats.avg_ms),
            base_p95_ms = format_args!("{:.1}", stats.p95_ms),
            base_p99_ms = format_args!("{:.1}", stats.p99_ms),
            base_max_ms = format_args!("{:.1}", stats.max_ms),
            vram_mb,
            target_mb,
            budget_mb,
            shared_mb,
            "adaptive pacing: draw_scale {old_pct}% -> {new_pct}% (reason: {}, base avg {:.1} ms, p95 {:.1} ms, VRAM {vram_mb}/{target_mb} MB, shared {shared_mb} MB)",
            reason_str(reason),
            stats.avg_ms,
            stats.p95_ms,
        );
    } else if frames.is_multiple_of(SUMMARY_FRAMES)
        && let Some(stats) = maybe_stats
    {
        tracing::info!(
            scale_pct = current_pct,
            reason = reason_str(current_reason),
            target_ms = format_args!("{target:.1}"),
            base_avg_ms = format_args!("{:.1}", stats.avg_ms),
            base_p95_ms = format_args!("{:.1}", stats.p95_ms),
            vram_mb,
            target_mb,
            shared_mb,
            "adaptive pacing summary: scale {current_pct}% | reason {} | base avg {:.1} ms | p95 {:.1} ms | VRAM {vram_mb}/{target_mb} MB | shared {shared_mb} MB",
            reason_str(current_reason),
            stats.avg_ms,
            stats.p95_ms,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_down_under_high_frametime_respects_85_floor_and_restores() {
        let mut c = Controller::new();
        for _ in 0..400 {
            c.step(42_000, 33.3, false, false);
        }
        assert_eq!(c.scale_pct, MIN_SCALE_PCT);

        let mut restored = false;
        for _ in 0..300 {
            if let (Some((_, new_pct, _, _)), _) = c.step(25_000, 33.3, false, false)
                && new_pct > MIN_SCALE_PCT
            {
                restored = true;
                break;
            }
        }
        assert!(restored, "expected draw_scale to restore above 85% when base frame times return to 25 ms");
    }
}
