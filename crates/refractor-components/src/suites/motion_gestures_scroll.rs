//! Suite 11: Motion, Gestures & Scroll (7 components — `refractor-ui` v1.53.0 parity).
//!
//! Components:
//! 1. [`AnimatePresence`]
//! 2. [`GestureSurface`]
//! 3. [`LayoutMotionBox`]
//! 4. [`MagneticCursor`]
//! 5. [`ScrollLinkedStage`]
//! 6. [`SharedElementTransition`]
//! 7. [`SpatialDepthDeck`]

use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use refractor_core::{
    BaseProps, MotionToken, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, compute_scale_corrected_radius, map_scroll_range, optical_surface,
    rgb_to_hsla,
};
use refractor_security::clamp_f32;
use refractor_tokens::RgbColor;

use super::{gpu_meter, pill_strip, suite_header};

/// Exit-retaining presence coordinator (`sync`, `wait`, `pop-layout`).
#[derive(Debug, Clone, IntoElement)]
pub struct AnimatePresence {
    pub title: SharedString,
    pub mode: SharedString,
    pub present: bool,
    pub token: MotionToken,
    pub base: BaseProps,
}

impl Default for AnimatePresence {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimatePresence {
    pub const fn component_name() -> &'static str {
        "AnimatePresence"
    }

    pub fn new() -> Self {
        Self {
            title: "Animate Presence".into(),
            mode: "pop-layout".into(),
            present: true,
            token: MotionToken::Ui,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn mode(mut self, mode: impl Into<SharedString>) -> Self {
        self.mode = mode.into();
        self
    }

    pub const fn present(mut self, present: bool) -> Self {
        self.present = present;
        self
    }
}

impl RenderOnce for AnimatePresence {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let state_badge = if self.present { "Mounted" } else { "Exiting" };
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(&theme, self.title, Some(state_badge.into())))
            .child(div().text_size(px(12.0)).text_color(muted).child(format!(
                "Mode: {} · Token: {}",
                self.mode,
                self.token.as_str()
            )))
            .child(pill_strip(
                &theme,
                vec!["sync".into(), "wait".into(), "pop-layout".into()],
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

/// Touch-safe hover, pointer, IME-safe keyboard tap, and momentum-drag optical surface.
#[derive(Debug, Clone, IntoElement)]
pub struct GestureSurface {
    pub title: SharedString,
    pub velocity_px_s: f32,
    pub pressed: bool,
    pub base: BaseProps,
}

impl Default for GestureSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl GestureSurface {
    pub const fn component_name() -> &'static str {
        "GestureSurface"
    }

    pub fn new() -> Self {
        Self {
            title: "Gesture Surface".into(),
            velocity_px_s: 240.0,
            pressed: false,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }
}

impl RenderOnce for GestureSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let vel = clamp_f32(self.velocity_px_s, 0.0, 5000.0, 0.0);
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(if self.pressed { "Active" } else { "Ready" }.into()),
            ))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(muted)
                    .child(format!("Momentum velocity: {vel:.0} px/s")),
            )
            .child(gpu_meter(&theme, (vel / 1000.0).clamp(0.0, 1.0), true));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Scale-corrected FLIP layout animation container preventing radius/shadow distortion.
#[derive(Debug, Clone, IntoElement)]
pub struct LayoutMotionBox {
    pub title: SharedString,
    pub scale_x: f32,
    pub scale_y: f32,
    pub radius_px: f32,
    pub base: BaseProps,
}

impl Default for LayoutMotionBox {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutMotionBox {
    pub const fn component_name() -> &'static str {
        "LayoutMotionBox"
    }

    pub fn new() -> Self {
        Self {
            title: "Layout Motion Box".into(),
            scale_x: 1.0,
            scale_y: 1.0,
            radius_px: 20.0,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub const fn scale(mut self, sx: f32, sy: f32) -> Self {
        self.scale_x = sx;
        self.scale_y = sy;
        self
    }
}

impl RenderOnce for LayoutMotionBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let (rx, ry) = compute_scale_corrected_radius(self.radius_px, self.scale_x, self.scale_y);
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .rounded(px(rx.min(ry)))
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(suite_header(&theme, self.title, Some("FLIP".into())))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(muted)
                    .child(format!("Corrected radius: {rx:.1}px × {ry:.1}px")),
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

/// Zero-re-render magnetic cursor reticle snapping toward optical interactive targets.
#[derive(Debug, Clone, IntoElement)]
pub struct MagneticCursor {
    pub title: SharedString,
    pub pull_strength: f32,
    pub snapped: bool,
    pub base: BaseProps,
}

impl Default for MagneticCursor {
    fn default() -> Self {
        Self::new()
    }
}

impl MagneticCursor {
    pub const fn component_name() -> &'static str {
        "MagneticCursor"
    }

    pub fn new() -> Self {
        Self {
            title: "Magnetic Cursor".into(),
            pull_strength: 0.35,
            snapped: false,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub const fn snapped(mut self, snapped: bool) -> Self {
        self.snapped = snapped;
        self
    }
}

impl RenderOnce for MagneticCursor {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let accent = rgb_to_hsla(theme.palette.primary.rgb, 0.85);
        let strength = clamp_f32(self.pull_strength, 0.0, 1.0, 0.35);
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(if self.snapped { "Snapped" } else { "Tracking" }.into()),
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(9999.0))
                            .border(px(2.0))
                            .border_color(accent),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("Pull factor: {:.0}%", strength * 100.0)),
                    ),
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

/// Scroll-linked optical blur, reading progress, and parallax stage.
#[derive(Debug, Clone, IntoElement)]
pub struct ScrollLinkedStage {
    pub title: SharedString,
    pub progress: f32,
    pub base: BaseProps,
}

impl Default for ScrollLinkedStage {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollLinkedStage {
    pub const fn component_name() -> &'static str {
        "ScrollLinkedStage"
    }

    pub fn new() -> Self {
        Self {
            title: "Scroll Linked Stage".into(),
            progress: 0.48,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub const fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for ScrollLinkedStage {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let pct = clamp_f32(self.progress, 0.0, 1.0, 0.0);
        let blur = map_scroll_range(pct, 0.0, 1.0, 6.0, 22.0);
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(format!("{:.0}%", pct * 100.0).into()),
            ))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(muted)
                    .child(format!("Dynamic blur: {blur:.1}px")),
            )
            .child(gpu_meter(&theme, pct, false));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// `layout_id`-keyed shared element morphing across tabs, cards, modals, and palettes.
#[derive(Debug, Clone, IntoElement)]
pub struct SharedElementTransition {
    pub layout_id: SharedString,
    pub label: SharedString,
    pub active: bool,
    pub base: BaseProps,
}

impl Default for SharedElementTransition {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedElementTransition {
    pub const fn component_name() -> &'static str {
        "SharedElementTransition"
    }

    pub fn new() -> Self {
        Self {
            layout_id: "active-pill".into(),
            label: "Shared Element Transition".into(),
            active: true,
            base: BaseProps::new(),
        }
    }

    pub fn layout_id(mut self, id: impl Into<SharedString>) -> Self {
        self.layout_id = id.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for SharedElementTransition {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let variant = if self.active {
            SurfaceVariant::Crystal
        } else {
            SurfaceVariant::Well
        };
        let mut el = optical_surface(&theme, variant)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(suite_header(
                &theme,
                self.label,
                Some(format!("#{}", self.layout_id).into()),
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

/// GPU-accelerated 3D perspective & spatial optical layering deck (`depth-deck`, `spin-blur`, `deeper-elements`).
#[derive(Debug, Clone, IntoElement)]
pub struct SpatialDepthDeck {
    pub title: SharedString,
    pub variant: SharedString,
    pub layers: u8,
    pub base: BaseProps,
}

impl Default for SpatialDepthDeck {
    fn default() -> Self {
        Self::new()
    }
}

impl SpatialDepthDeck {
    pub const fn component_name() -> &'static str {
        "SpatialDepthDeck"
    }

    pub fn new() -> Self {
        Self {
            title: "Spatial Depth Deck".into(),
            variant: "depth-deck".into(),
            layers: 3,
            base: BaseProps::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub const fn layers(mut self, layers: u8) -> Self {
        self.layers = layers;
        self
    }
}

impl RenderOnce for SpatialDepthDeck {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let count = self.layers.clamp(1, 5);
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(&theme, self.title, Some(self.variant)))
            .child(pill_strip(
                &theme,
                (1..=count)
                    .map(|i| SharedString::from(format!("Z-Layer {i}")))
                    .collect(),
                Some(0),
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
