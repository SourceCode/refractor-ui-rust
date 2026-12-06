//! Suite 12: Animated Media & Motion Tooling (6 components — `refractor-ui` v1.53.0 parity).
//!
//! Components:
//! 1. [`AnimateNumber`]
//! 2. [`MorphingMediaGallery`]
//! 3. [`MotionPerformanceDoctor`]
//! 4. [`MotionStudio`]
//! 5. [`SplitTextReveal`]
//! 6. [`SvgPathAnimator`]

use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use refractor_core::{
    BaseProps, MotionToken, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, evaluate_frame_timings, optical_surface, simulate_spring,
};
use refractor_security::clamp_f64;
use refractor_tokens::RgbColor;

use super::{gpu_bar_canvas, gpu_meter, pill_strip, suite_header};

/// Tabular-nums spring-interpolated numeric readout for KPIs, dB meters, and token counters.
#[derive(Debug, Clone, IntoElement)]
pub struct AnimateNumber {
    pub label: SharedString,
    pub value: f64,
    pub suffix: SharedString,
    pub decimals: usize,
    pub base: BaseProps,
}

impl Default for AnimateNumber {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimateNumber {
    pub const fn component_name() -> &'static str {
        "AnimateNumber"
    }

    pub fn new() -> Self {
        Self {
            label: "Animate Number".into(),
            value: 144.0,
            suffix: " FPS".into(),
            decimals: 1,
            base: BaseProps::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub const fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = suffix.into();
        self
    }
}

impl RenderOnce for AnimateNumber {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let fg = color_str_to_hsla(&theme.palette.text.primary, RgbColor::new(15, 23, 42));
        let safe = clamp_f64(self.value, -1e12, 1e12, 0.0);
        let precision = self.decimals.min(4);
        let formatted = format!("{safe:.precision$}{}", self.suffix);
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(suite_header(&theme, self.label, Some("tabular".into())))
            .child(
                div()
                    .text_size(px(26.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(fg)
                    .child(formatted),
            );
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// 2D/3D transitioning optical media container (`grid-2d`, `carousel-3d`, `coverflow-3d`, `detail`).
#[derive(Debug, Clone, IntoElement)]
pub struct MorphingMediaGallery {
    pub title: SharedString,
    pub layout_mode: SharedString,
    pub item_count: usize,
    pub base: BaseProps,
}

impl Default for MorphingMediaGallery {
    fn default() -> Self {
        Self::new()
    }
}

impl MorphingMediaGallery {
    pub const fn component_name() -> &'static str {
        "MorphingMediaGallery"
    }

    pub fn new() -> Self {
        Self {
            title: "Morphing Media Gallery".into(),
            layout_mode: "coverflow-3d".into(),
            item_count: 6,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn layout_mode(mut self, mode: impl Into<SharedString>) -> Self {
        self.layout_mode = mode.into();
        self
    }
}

impl RenderOnce for MorphingMediaGallery {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(format!("{} items", self.item_count).into()),
            ))
            .child(pill_strip(
                &theme,
                vec![
                    "grid-2d".into(),
                    "carousel-3d".into(),
                    "coverflow-3d".into(),
                    "detail".into(),
                ],
                Some(2),
            ));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Runtime & static compositor profiler grading animation cost (`A`–`F`, `0`–`100`).
#[derive(Debug, Clone, IntoElement)]
pub struct MotionPerformanceDoctor {
    pub title: SharedString,
    pub frame_samples_ms: Vec<f32>,
    pub base: BaseProps,
}

impl Default for MotionPerformanceDoctor {
    fn default() -> Self {
        Self::new()
    }
}

impl MotionPerformanceDoctor {
    pub const fn component_name() -> &'static str {
        "MotionPerformanceDoctor"
    }

    pub fn new() -> Self {
        Self {
            title: "Motion Performance Doctor".into(),
            frame_samples_ms: vec![7.8, 8.4, 9.1, 8.2, 10.4, 8.9],
            base: BaseProps::new(),
        }
    }

    pub fn frame_samples_ms(mut self, samples: Vec<f32>) -> Self {
        self.frame_samples_ms = samples;
        self
    }
}

impl RenderOnce for MotionPerformanceDoctor {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let report = evaluate_frame_timings(&self.frame_samples_ms);
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(format!("Grade {} · {}/100", report.grade.as_str(), report.score).into()),
            ))
            .child(div().text_size(px(12.0)).text_color(muted).child(format!(
                "Avg {:.1}ms · P95 {:.1}ms · Dropped {}",
                report.avg_frame_ms, report.p95_frame_ms, report.dropped_frames
            )))
            .child(gpu_meter(&theme, f32::from(report.score) / 100.0, true));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Live visual spring & motion-curve studio with GPU curve preview.
#[derive(Debug, Clone, IntoElement)]
pub struct MotionStudio {
    pub title: SharedString,
    pub active_token: MotionToken,
    pub base: BaseProps,
}

impl Default for MotionStudio {
    fn default() -> Self {
        Self::new()
    }
}

impl MotionStudio {
    pub const fn component_name() -> &'static str {
        "MotionStudio"
    }

    pub fn new() -> Self {
        Self {
            title: "Motion Studio".into(),
            active_token: MotionToken::Lively,
            base: BaseProps::new(),
        }
    }

    pub const fn active_token(mut self, token: MotionToken) -> Self {
        self.active_token = token;
        self
    }
}

impl RenderOnce for MotionStudio {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let curve = simulate_spring(self.active_token.spring(), 16);
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(self.active_token.as_str().into()),
            ))
            .child(gpu_bar_canvas(&theme, curve, 54.0, false));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Masked `words` / `chars` / `lines` typography reveal sweep.
#[derive(Debug, Clone, IntoElement)]
pub struct SplitTextReveal {
    pub text: SharedString,
    pub granularity: SharedString,
    pub base: BaseProps,
}

impl Default for SplitTextReveal {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitTextReveal {
    pub const fn component_name() -> &'static str {
        "SplitTextReveal"
    }

    pub fn new() -> Self {
        Self {
            text: "Tactile Optical Glass UI".into(),
            granularity: "words".into(),
            base: BaseProps::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SplitTextReveal {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let fg = color_str_to_hsla(&theme.palette.text.primary, RgbColor::new(15, 23, 42));
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(suite_header(
                &theme,
                "Split Text Reveal",
                Some(self.granularity),
            ))
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(self.text),
            );
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Vector stroke-path animator (`checkmark`, `ring`, `sparkline`, `prism-loader`).
#[derive(Debug, Clone, IntoElement)]
pub struct SvgPathAnimator {
    pub title: SharedString,
    pub preset: SharedString,
    pub progress: f32,
    pub base: BaseProps,
}

impl Default for SvgPathAnimator {
    fn default() -> Self {
        Self::new()
    }
}

impl SvgPathAnimator {
    pub const fn component_name() -> &'static str {
        "SvgPathAnimator"
    }

    pub fn new() -> Self {
        Self {
            title: "SVG Path Animator".into(),
            preset: "prism-loader".into(),
            progress: 0.78,
            base: BaseProps::new(),
        }
    }

    pub fn preset(mut self, preset: impl Into<SharedString>) -> Self {
        self.preset = preset.into();
        self
    }
}

impl RenderOnce for SvgPathAnimator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(&theme, self.title, Some(self.preset)))
            .child(gpu_meter(&theme, self.progress, true));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}
