//! Physics-driven Core Motion Engine & Compositor Profiler (`refractor-ui` v1.53.0 — `REF-5301`..`REF-5317`).
//!
//! Provides NaN-safe spring physics simulation, scale-corrected FLIP border-radius & shadow
//! compensation, momentum drag projection, scroll-linked range mapping, semantic motion tokens,
//! and runtime frame-timing audit grading (`MotionPerformanceDoctor`).

use refractor_security::clamp_f32;
use refractor_tokens::ReducedMotionMode;

/// Spring physics parameters (Hooke's law damped harmonic oscillator).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    pub initial_velocity: f32,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self::ui()
    }
}

impl SpringConfig {
    /// Crisp snappy micro-interaction (`snap` motion token).
    pub const fn snap() -> Self {
        Self {
            stiffness: 520.0,
            damping: 36.0,
            mass: 0.9,
            initial_velocity: 0.0,
        }
    }

    /// Balanced standard UI transition (`ui` motion token).
    pub const fn ui() -> Self {
        Self {
            stiffness: 340.0,
            damping: 30.0,
            mass: 1.0,
            initial_velocity: 0.0,
        }
    }

    /// Smooth gentle card/sheet transition (`gentle` motion token).
    pub const fn gentle() -> Self {
        Self {
            stiffness: 210.0,
            damping: 26.0,
            mass: 1.1,
            initial_velocity: 0.0,
        }
    }

    /// Expressive slightly bouncy transition (`lively` motion token).
    pub const fn lively() -> Self {
        Self {
            stiffness: 380.0,
            damping: 20.0,
            mass: 1.0,
            initial_velocity: 0.0,
        }
    }

    /// Slow ambient optical drift (`ambient` motion token).
    pub const fn ambient() -> Self {
        Self {
            stiffness: 90.0,
            damping: 18.0,
            mass: 1.4,
            initial_velocity: 0.0,
        }
    }
}

/// Semantic motion preset identifier (`MOTION_THEME`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionToken {
    Snap,
    #[default]
    Ui,
    Gentle,
    Lively,
    Ambient,
}

impl MotionToken {
    pub const ALL: [Self; 5] = [
        Self::Snap,
        Self::Ui,
        Self::Gentle,
        Self::Lively,
        Self::Ambient,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Snap => "snap",
            Self::Ui => "ui",
            Self::Gentle => "gentle",
            Self::Lively => "lively",
            Self::Ambient => "ambient",
        }
    }

    pub const fn spring(self) -> SpringConfig {
        match self {
            Self::Snap => SpringConfig::snap(),
            Self::Ui => SpringConfig::ui(),
            Self::Gentle => SpringConfig::gentle(),
            Self::Lively => SpringConfig::lively(),
            Self::Ambient => SpringConfig::ambient(),
        }
    }
}

/// Simulates a normalized spring curve (`0.0 -> 1.0`) over `steps` uniform frames (`dt = 1/60s`).
pub fn simulate_spring(config: SpringConfig, steps: usize) -> Vec<f32> {
    let count = steps.clamp(2, 240);
    let stiffness = clamp_f32(config.stiffness, 10.0, 2000.0, 340.0);
    let damping = clamp_f32(config.damping, 1.0, 200.0, 30.0);
    let mass = clamp_f32(config.mass, 0.1, 20.0, 1.0);
    let mut velocity = clamp_f32(config.initial_velocity, -50.0, 50.0, 0.0);
    let mut position = 0.0_f32;
    let dt = 1.0_f32 / 60.0_f32;

    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        samples.push(position);
        let force = -stiffness * (position - 1.0) - damping * velocity;
        let accel = force / mass;
        velocity += accel * dt;
        position += velocity * dt;
    }
    samples
}

/// Evaluates normalized spring progress at `time_sec` (seconds).
pub fn evaluate_spring_at(config: SpringConfig, time_sec: f32, reduced: ReducedMotionMode) -> f32 {
    if reduced == ReducedMotionMode::Reduced {
        return 1.0;
    }
    let t = clamp_f32(time_sec, 0.0, 5.0, 0.0);
    if reduced == ReducedMotionMode::Calm {
        return (t / 0.22).clamp(0.0, 1.0);
    }
    let step_idx = (t * 60.0).round() as usize;
    let samples = simulate_spring(config, (step_idx + 2).clamp(2, 240));
    samples.get(step_idx).copied().unwrap_or(1.0)
}

/// Computes inverse-scale-corrected corner radius so FLIP transforms never distort pill corners.
pub fn compute_scale_corrected_radius(radius_px: f32, scale_x: f32, scale_y: f32) -> (f32, f32) {
    let r = clamp_f32(radius_px, 0.0, 9999.0, 16.0);
    let sx = clamp_f32(scale_x, 0.1, 10.0, 1.0);
    let sy = clamp_f32(scale_y, 0.1, 10.0, 1.0);
    (r / sx, r / sy)
}

/// Computes scale-corrected shadow offset & blur radius during FLIP layout morphs.
pub fn compute_scale_corrected_shadow(offset_px: f32, blur_px: f32, scale: f32) -> (f32, f32) {
    let s = clamp_f32(scale, 0.1, 10.0, 1.0);
    let off = clamp_f32(offset_px, -200.0, 200.0, 0.0);
    let blur = clamp_f32(blur_px, 0.0, 200.0, 16.0);
    (off / s, blur / s)
}

/// Projects momentum drag endpoint with friction and deterministic `[min, max]` clamping.
pub fn compute_momentum_target(
    position: f32,
    velocity: f32,
    friction: f32,
    min_bound: f32,
    max_bound: f32,
) -> f32 {
    let pos = clamp_f32(position, -100_000.0, 100_000.0, 0.0);
    let vel = clamp_f32(velocity, -20_000.0, 20_000.0, 0.0);
    let fric = clamp_f32(friction, 0.05, 0.99, 0.88);
    let lo = min_bound.min(max_bound);
    let hi = min_bound.max(max_bound);
    let projected = pos + vel * (1.0 - fric) * 1.4;
    clamp_f32(projected, lo, hi, lo)
}

/// Maps normalized scroll progress `[in_min, in_max]` onto `[out_min, out_max]` with clamping.
pub fn map_scroll_range(
    progress: f32,
    in_min: f32,
    in_max: f32,
    out_min: f32,
    out_max: f32,
) -> f32 {
    let span = in_max - in_min;
    if !progress.is_finite() || span.abs() <= f32::EPSILON {
        return out_min;
    }
    let t = ((progress - in_min) / span).clamp(0.0, 1.0);
    out_min + (out_max - out_min) * t
}

/// Compositor performance letter grade produced by [`evaluate_frame_timings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionAuditGrade {
    A,
    B,
    C,
    D,
    F,
}

impl MotionAuditGrade {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::F => "F",
        }
    }
}

/// Summary of runtime compositor frame-timing telemetry (`MotionPerformanceDoctor`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTimingReport {
    pub avg_frame_ms: f32,
    pub p95_frame_ms: f32,
    pub dropped_frames: usize,
    pub score: u8,
    pub grade: MotionAuditGrade,
}

/// Evaluates frame durations (in milliseconds) against a 16.67ms (60fps) compositor budget.
pub fn evaluate_frame_timings(frame_ms: &[f32]) -> FrameTimingReport {
    let mut valid: Vec<f32> = frame_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .collect();
    if valid.is_empty() {
        return FrameTimingReport {
            avg_frame_ms: 0.0,
            p95_frame_ms: 0.0,
            dropped_frames: 0,
            score: 100,
            grade: MotionAuditGrade::A,
        };
    }

    let sum: f32 = valid.iter().sum();
    let avg = sum / (valid.len() as f32);
    let dropped = valid.iter().filter(|&&ms| ms > 16.67).count();
    valid.sort_by(f32::total_cmp);
    let p95_idx = ((valid.len() as f32) * 0.95).floor() as usize;
    let p95 = valid
        .get(p95_idx.min(valid.len() - 1))
        .copied()
        .unwrap_or(avg);

    let drop_ratio = (dropped as f32) / (valid.len() as f32);
    let penalty = (drop_ratio * 60.0) + ((p95 - 16.67).max(0.0) * 1.5);
    let score = (100.0 - penalty).round().clamp(0.0, 100.0) as u8;
    let grade = match score {
        90..=100 => MotionAuditGrade::A,
        80..=89 => MotionAuditGrade::B,
        70..=79 => MotionAuditGrade::C,
        60..=69 => MotionAuditGrade::D,
        _ => MotionAuditGrade::F,
    };

    FrameTimingReport {
        avg_frame_ms: avg,
        p95_frame_ms: p95,
        dropped_frames: dropped,
        score,
        grade,
    }
}

/// Convenience helper returning just the 0–100 compositor motion score.
pub fn compute_motion_score(frame_ms: &[f32]) -> u8 {
    evaluate_frame_timings(frame_ms).score
}
