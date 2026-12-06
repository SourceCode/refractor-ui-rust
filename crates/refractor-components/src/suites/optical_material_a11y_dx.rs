//! Suite 13: Optical Material, A11y & Composition (7 components — `refractor-ui` v1.54.0–v1.55.0 parity).
//!
//! Components:
//! 1. [`AdaptiveContrastGlass`]
//! 2. [`AmbientAccentExtractor`]
//! 3. [`FocusPrismaticRing`]
//! 4. [`LiveAnnouncerRegion`]
//! 5. [`OpticalCard`]
//! 6. [`OpticalMaterialSurface`]
//! 7. [`Slot`]

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use refractor_core::{
    AdaptiveInkMode, BaseProps, LiveAnnouncerPoliteness, SurfaceVariant, active_theme,
    apply_component_override, color_str_to_hsla, extract_dominant_accents, optical_surface,
    resolve_adaptive_ink_mode, rgb_to_hsla,
};
use refractor_tokens::{OpticalMaterialTier, RgbColor, ThemeDensityMode};

use super::suite_header;

/// Adaptive WCAG 2.1 luminance-aware optical glass container that flips ink polarity automatically.
#[derive(Debug, Clone, IntoElement)]
pub struct AdaptiveContrastGlass {
    pub title: SharedString,
    pub backdrop_rgb: RgbColor,
    pub base: BaseProps,
}

impl Default for AdaptiveContrastGlass {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveContrastGlass {
    pub const fn component_name() -> &'static str {
        "AdaptiveContrastGlass"
    }

    pub fn new() -> Self {
        Self {
            title: "Adaptive Contrast Glass".into(),
            backdrop_rgb: RgbColor::new(240, 245, 252),
            base: BaseProps::new(),
        }
    }

    pub const fn backdrop_rgb(mut self, rgb: RgbColor) -> Self {
        self.backdrop_rgb = rgb;
        self
    }
}

impl RenderOnce for AdaptiveContrastGlass {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let ink = resolve_adaptive_ink_mode(self.backdrop_rgb);
        let fg = match ink {
            AdaptiveInkMode::DarkInk => rgb_to_hsla(RgbColor::new(15, 23, 42), 1.0),
            AdaptiveInkMode::LightInk => rgb_to_hsla(RgbColor::new(248, 250, 252), 1.0),
        };
        let mut el = optical_surface(&theme, SurfaceVariant::Slab)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(suite_header(&theme, self.title, Some(ink.as_str().into())))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(fg)
                    .child("WCAG 2.1 adaptive foreground polarity verified."),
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

/// Real-time wallpaper/swatch ambient accent extractor tinting optical rim glows.
#[derive(Debug, Clone, IntoElement)]
pub struct AmbientAccentExtractor {
    pub title: SharedString,
    pub sample_rgba: Vec<u8>,
    pub base: BaseProps,
}

impl Default for AmbientAccentExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl AmbientAccentExtractor {
    pub const fn component_name() -> &'static str {
        "AmbientAccentExtractor"
    }

    pub fn new() -> Self {
        Self {
            title: "Ambient Accent Extractor".into(),
            sample_rgba: vec![231, 92, 36, 255, 56, 189, 248, 255],
            base: BaseProps::new(),
        }
    }

    pub fn sample_rgba(mut self, rgba: Vec<u8>) -> Self {
        self.sample_rgba = rgba;
        self
    }
}

impl RenderOnce for AmbientAccentExtractor {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let accents = extract_dominant_accents(&self.sample_rgba);
        let mut el = optical_surface(&theme, SurfaceVariant::Crystal)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(suite_header(&theme, self.title, Some("Live Swatch".into())))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(9999.0))
                            .bg(rgb_to_hsla(accents.primary, 1.0)),
                    )
                    .child(
                        div()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(9999.0))
                            .bg(rgb_to_hsla(accents.secondary, 1.0)),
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

/// High-contrast double-ring keyboard `:focus-visible` indicator over bright or dark glass.
#[derive(Debug, Clone, IntoElement)]
pub struct FocusPrismaticRing {
    pub label: SharedString,
    pub focused: bool,
    pub base: BaseProps,
}

impl Default for FocusPrismaticRing {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusPrismaticRing {
    pub const fn component_name() -> &'static str {
        "FocusPrismaticRing"
    }

    pub fn new() -> Self {
        Self {
            label: "Focus Prismatic Ring".into(),
            focused: true,
            base: BaseProps::new(),
        }
    }

    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
}

impl RenderOnce for FocusPrismaticRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let ring_color = rgb_to_hsla(theme.palette.secondary.rgb, 0.92);
        let keyline = rgb_to_hsla(RgbColor::new(15, 23, 42), 0.92);
        let mut outer = div().rounded(px(9999.0)).p(px(2.0));
        if self.focused {
            outer = outer.border(px(2.5)).border_color(ring_color);
        }
        let inner = optical_surface(&theme, SurfaceVariant::Crystal)
            .rounded(px(9999.0))
            .px(px(16.0))
            .py(px(8.0))
            .border(px(1.5))
            .border_color(keyline)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .child(self.label);
        outer.child(inner)
    }
}

/// Dedicated polite & assertive ARIA live-region status container (`REF-5504`).
#[derive(Debug, Clone, IntoElement)]
pub struct LiveAnnouncerRegion {
    pub message: SharedString,
    pub politeness: LiveAnnouncerPoliteness,
    pub base: BaseProps,
}

impl Default for LiveAnnouncerRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveAnnouncerRegion {
    pub const fn component_name() -> &'static str {
        "LiveAnnouncerRegion"
    }

    pub fn new() -> Self {
        Self {
            message: "Ready for assistive announcements".into(),
            politeness: LiveAnnouncerPoliteness::Polite,
            base: BaseProps::new(),
        }
    }

    pub fn message(mut self, msg: impl Into<SharedString>) -> Self {
        self.message = msg.into();
        self
    }
}

impl RenderOnce for LiveAnnouncerRegion {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let fg = color_str_to_hsla(&theme.palette.text.primary, RgbColor::new(24, 32, 44));
        let badge = match self.politeness {
            LiveAnnouncerPoliteness::Polite => "polite",
            LiveAnnouncerPoliteness::Assertive => "assertive",
        };
        let mut el = optical_surface(&theme, SurfaceVariant::Well)
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(suite_header(&theme, "Live Announcer", Some(badge.into())))
            .child(div().text_size(px(12.0)).text_color(fg).child(self.message));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Structured compound optical card API sharing material tier and density context (`REF-5507`).
#[derive(IntoElement)]
pub struct OpticalCard {
    pub tier: OpticalMaterialTier,
    pub density: ThemeDensityMode,
    pub header: Option<SharedString>,
    pub body: Option<SharedString>,
    pub footer: Option<SharedString>,
    pub children: Vec<AnyElement>,
    pub base: BaseProps,
}

impl std::fmt::Debug for OpticalCard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpticalCard")
            .field("tier", &self.tier)
            .field("density", &self.density)
            .field("header", &self.header)
            .field("body", &self.body)
            .field("footer", &self.footer)
            .field("children_count", &self.children.len())
            .field("base", &self.base)
            .finish()
    }
}

impl Default for OpticalCard {
    fn default() -> Self {
        Self::new()
    }
}

impl OpticalCard {
    pub const fn component_name() -> &'static str {
        "OpticalCard"
    }

    pub fn new() -> Self {
        Self {
            tier: OpticalMaterialTier::Lens,
            density: ThemeDensityMode::Comfortable,
            header: Some("Optical Card".into()),
            body: Some("Compound material-tier optical card surface.".into()),
            footer: None,
            children: Vec::new(),
            base: BaseProps::new(),
        }
    }

    pub const fn tier(mut self, tier: OpticalMaterialTier) -> Self {
        self.tier = tier;
        self
    }

    pub const fn density(mut self, density: ThemeDensityMode) -> Self {
        self.density = density;
        self
    }

    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for OpticalCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let pad = 20.0 * self.density.metrics().spacing_scale;
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let divider = color_str_to_hsla(&theme.palette.divider, RgbColor::new(203, 213, 225));
        let variant = match self.tier {
            OpticalMaterialTier::Wafer => SurfaceVariant::Crystal,
            OpticalMaterialTier::Lens | OpticalMaterialTier::Prism => SurfaceVariant::Slab,
        };
        let mut el = optical_surface(&theme, variant)
            .p(px(pad))
            .flex()
            .flex_col()
            .gap(px(8.0));
        if let Some(h) = self.header {
            el = el.child(suite_header(&theme, h, Some(self.tier.as_str().into())));
        }
        if let Some(b) = self.body {
            el = el.child(div().text_size(px(13.0)).text_color(muted).child(b));
        }
        for ch in self.children {
            el = el.child(ch);
        }
        if let Some(f) = self.footer {
            el = el.child(
                div()
                    .pt(px(8.0))
                    .border_t(px(1.0))
                    .border_color(divider)
                    .text_size(px(12.0))
                    .text_color(muted)
                    .child(f),
            );
        }
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Standardized physical glass grade surface (`wafer` | `lens` | `prism`) (`REF-5402`).
#[derive(Debug, Clone, IntoElement)]
pub struct OpticalMaterialSurface {
    pub title: SharedString,
    pub tier: OpticalMaterialTier,
    pub base: BaseProps,
}

impl Default for OpticalMaterialSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl OpticalMaterialSurface {
    pub const fn component_name() -> &'static str {
        "OpticalMaterialSurface"
    }

    pub fn new() -> Self {
        Self {
            title: "Optical Material Surface".into(),
            tier: OpticalMaterialTier::Prism,
            base: BaseProps::new(),
        }
    }

    pub const fn tier(mut self, tier: OpticalMaterialTier) -> Self {
        self.tier = tier;
        self
    }
}

impl RenderOnce for OpticalMaterialSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = active_theme(cx);
        let preset = self.tier.preset();
        let muted = color_str_to_hsla(&theme.palette.text.secondary, RgbColor::new(75, 88, 108));
        let variant = match self.tier {
            OpticalMaterialTier::Wafer => SurfaceVariant::Crystal,
            OpticalMaterialTier::Lens | OpticalMaterialTier::Prism => SurfaceVariant::Slab,
        };
        let mut el = optical_surface(&theme, variant)
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(suite_header(
                &theme,
                self.title,
                Some(preset.tier.as_str().into()),
            ))
            .child(div().text_size(px(12.0)).text_color(muted).child(format!(
                "IOR {:.2} · Blur {:.0}px · Thickness {:.1}px",
                preset.ior, preset.blur_px, preset.thickness_px
            )));
        if let Some(ov) = theme.components.get(Self::component_name()) {
            el = apply_component_override(el, ov);
        }
        if let Some(ref ov) = self.base.style_override {
            el = apply_component_override(el, ov);
        }
        el
    }
}

/// Polymorphic `asChild` composition slot forwarding style overrides without extra wrapper soup (`REF-5506`).
#[derive(IntoElement)]
pub struct Slot {
    pub child: Option<AnyElement>,
    pub base: BaseProps,
}

impl std::fmt::Debug for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Slot")
            .field("has_child", &self.child.is_some())
            .field("base", &self.base)
            .finish()
    }
}

impl Default for Slot {
    fn default() -> Self {
        Self::new()
    }
}

impl Slot {
    pub const fn component_name() -> &'static str {
        "Slot"
    }

    pub fn new() -> Self {
        Self {
            child: None,
            base: BaseProps::new(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
}

impl RenderOnce for Slot {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut wrapper = div();
        if let Some(ref ov) = self.base.style_override {
            wrapper = apply_component_override(wrapper, ov);
        }
        if let Some(ch) = self.child {
            wrapper = wrapper.child(ch);
        }
        wrapper
    }
}
