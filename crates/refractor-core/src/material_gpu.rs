//! Optical Material Contrast, Ambient Accent Extraction & GPU Performance Guardrails
//! (`refractor-ui` v1.54.0 — `REF-5401`..`REF-5408`).

use refractor_security::clamp_f32;
use refractor_tokens::{RgbColor, relative_luminance, rgb_to_hsv};

/// Foreground ink polarity automatically derived from backdrop relative luminance (`REF-5401`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdaptiveInkMode {
    DarkInk,
    LightInk,
}

impl AdaptiveInkMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DarkInk => "dark-ink",
            Self::LightInk => "light-ink",
        }
    }
}

/// Computes WCAG 2.1 sRGB relative luminance of `backdrop` and selects `DarkInk` or `LightInk`.
pub fn resolve_adaptive_ink_mode(backdrop: RgbColor) -> AdaptiveInkMode {
    if relative_luminance(backdrop) > 0.36 {
        AdaptiveInkMode::DarkInk
    } else {
        AdaptiveInkMode::LightInk
    }
}

/// Dominant primary and secondary chromatic accents extracted from a wallpaper or RGBA buffer (`REF-5403`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtractedAccents {
    pub primary: RgbColor,
    pub secondary: RgbColor,
    pub primary_saturation: f32,
}

/// Extracts saturation-ranked primary & secondary accent colors from an RGBA byte buffer (`[r,g,b,a,...]`).
pub fn extract_dominant_accents(rgba_pixels: &[u8]) -> ExtractedAccents {
    let default_primary = RgbColor::new(231, 92, 36);
    let default_secondary = RgbColor::new(56, 189, 248);

    let mut best_primary = (0.0_f32, default_primary);
    let mut best_secondary = (0.0_f32, default_secondary);

    for chunk in rgba_pixels.as_chunks::<4>().0 {
        let a = chunk[3];
        if a < 128 {
            continue;
        }
        let rgb = RgbColor::new(chunk[0], chunk[1], chunk[2]);
        let hsv = rgb_to_hsv(rgb);
        let sat = f32::from(hsv.s) / 100.0;
        let val = f32::from(hsv.v) / 100.0;
        // Score favors rich chromatic saturation with readable mid-high value
        let score = sat * (0.4 + 0.6 * val);
        let hue_delta = hsv.h.abs_diff(rgb_to_hsv(best_primary.1).h);
        if score > best_primary.0 {
            if hue_delta >= 28 && best_primary.0 > best_secondary.0 {
                best_secondary = best_primary;
            }
            best_primary = (score, rgb);
        } else if hue_delta >= 28 && score > best_secondary.0 {
            best_secondary = (score, rgb);
        }
    }

    ExtractedAccents {
        primary: best_primary.1,
        secondary: best_secondary.1,
        primary_saturation: best_primary.0.clamp(0.0, 1.0),
    }
}

/// Automatic GPU rendering capability tier (`REF-5406`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GpuCapabilityTier {
    #[default]
    FullShader,
    BackdropOnly,
    FlatOpaque,
}

impl GpuCapabilityTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FullShader => "full-shader",
            Self::BackdropOnly => "backdrop-only",
            Self::FlatOpaque => "flat-opaque",
        }
    }
}

/// Steps down GPU capability tier by one notch under thermal/frame-drop pressure.
pub const fn step_down_gpu_tier(tier: GpuCapabilityTier) -> GpuCapabilityTier {
    match tier {
        GpuCapabilityTier::FullShader => GpuCapabilityTier::BackdropOnly,
        GpuCapabilityTier::BackdropOnly | GpuCapabilityTier::FlatOpaque => {
            GpuCapabilityTier::FlatOpaque
        }
    }
}

/// Tracks consecutive slow frames and automatically steps down [`GpuCapabilityTier`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuPerformanceGuardrail {
    pub tier: GpuCapabilityTier,
    pub slow_frame_threshold_ms: f32,
    pub consecutive_slow_limit: u8,
    consecutive_slow: u8,
}

impl Default for GpuPerformanceGuardrail {
    fn default() -> Self {
        Self::new(GpuCapabilityTier::FullShader)
    }
}

impl GpuPerformanceGuardrail {
    pub const fn new(initial: GpuCapabilityTier) -> Self {
        Self {
            tier: initial,
            slow_frame_threshold_ms: 24.0,
            consecutive_slow_limit: 5,
            consecutive_slow: 0,
        }
    }

    /// Records a frame duration in milliseconds and returns the active [`GpuCapabilityTier`].
    pub fn record_frame(&mut self, frame_ms: f32) -> GpuCapabilityTier {
        if frame_ms.is_finite() && frame_ms > self.slow_frame_threshold_ms {
            self.consecutive_slow = self.consecutive_slow.saturating_add(1);
            if self.consecutive_slow >= self.consecutive_slow_limit {
                self.tier = step_down_gpu_tier(self.tier);
                self.consecutive_slow = 0;
            }
        } else {
            self.consecutive_slow = 0;
        }
        self.tier
    }
}

/// Sub-pixel DPR alignment metrics (`REF-5408`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DprMetrics {
    pub dpr: f32,
    pub hairline_px: f32,
}

impl DprMetrics {
    pub fn from_dpr(dpr: f32) -> Self {
        let safe_dpr = clamp_f32(dpr, 1.0, 4.0, 1.0);
        Self {
            dpr: safe_dpr,
            hairline_px: hairline_width_px(safe_dpr),
        }
    }
}

/// Snaps a logical pixel measurement onto the nearest physical device pixel boundary.
pub fn snap_to_device_pixel(logical_px: f32, dpr: f32) -> f32 {
    if !logical_px.is_finite() {
        return 0.0;
    }
    let safe_dpr = clamp_f32(dpr, 1.0, 4.0, 1.0);
    (logical_px * safe_dpr).round() / safe_dpr
}

/// Returns the crisp 1-physical-pixel hairline width in logical pixels (`1.0 / dpr`).
pub fn hairline_width_px(dpr: f32) -> f32 {
    let safe_dpr = clamp_f32(dpr, 1.0, 4.0, 1.0);
    1.0 / safe_dpr
}
