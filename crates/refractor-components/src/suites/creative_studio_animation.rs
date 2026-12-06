//! Suite 17: Creative Toolbars, Color Grading, Vector/Masking, Diagramming & Frame Animation Studio
//! (33 bespoke responsive GPUI components — `refractor-ui` v1.63.0 parity).

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};
use refractor_core::{
    BaseProps, Breakpoint, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, optical_surface,
};
use refractor_security::clamp_f32;
use refractor_tokens::RgbColor;

use super::{gpu_bar_canvas, gpu_meter, gpu_tracks_canvas, kv_rows, pill_strip, suite_header};

#[derive(Debug, Clone, Copy)]
enum CreativeKind {
    Toolbar,
    ColorGrade,
    VectorMask,
    Diagram,
    Animation,
}

macro_rules! bespoke_creative_widget {
    ($name:ident, $default_title:literal, $badge:literal, $default_val:literal, $kind:ident) => {
        #[derive(Debug, Clone, IntoElement)]
        pub struct $name {
            pub title: SharedString,
            pub badge: SharedString,
            pub value: SharedString,
            pub level: f32,
            pub base: BaseProps,
        }

        impl $name {
            pub fn new() -> Self {
                Self {
                    title: SharedString::from($default_title),
                    badge: SharedString::from($badge),
                    value: SharedString::from($default_val),
                    level: 0.68,
                    base: BaseProps::new(),
                }
            }

            pub fn title(mut self, title: impl Into<SharedString>) -> Self {
                self.title = title.into();
                self
            }

            pub fn value(mut self, value: impl Into<SharedString>) -> Self {
                self.value = value.into();
                self
            }

            pub fn level(mut self, level: f32) -> Self {
                self.level = clamp_f32(level, 0.0, 1.0, 0.5);
                self
            }

            pub const fn disabled(mut self, disabled: bool) -> Self {
                self.base.disabled = disabled;
                self
            }

            pub const fn component_name() -> &'static str {
                stringify!($name)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                let theme = active_theme(cx);
                let compact = Breakpoint::from_window(window).is_mobile();
                let pad = if compact { 12.0 } else { 16.0 };
                let fg = color_str_to_hsla(&theme.palette.text.primary, RgbColor::new(15, 23, 42));
                let mut root = optical_surface(&theme, SurfaceVariant::Slab)
                    .w_full()
                    .min_w_0()
                    .p(px(pad))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(suite_header(&theme, self.title, Some(self.badge)));

                root = match CreativeKind::$kind {
                    CreativeKind::Toolbar => root
                        .child(pill_strip(
                            &theme,
                            vec!["Move".into(), "Pen".into(), "Mask".into(), "Crop".into()],
                            Some(0),
                        ))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                    CreativeKind::ColorGrade => root
                        .child(gpu_bar_canvas(&theme, Vec::new(), 44.0, false))
                        .child(gpu_meter(&theme, self.level, true)),
                    CreativeKind::VectorMask => root
                        .child(pill_strip(
                            &theme,
                            vec!["Unite".into(), "Subtract".into(), "Intersect".into()],
                            Some(0),
                        ))
                        .child(kv_rows(&theme, vec![("Geometry".into(), self.value)])),
                    CreativeKind::Diagram => root.child(kv_rows(
                        &theme,
                        vec![
                            ("Routing".into(), self.value),
                            ("Jump".into(), "Arc".into()),
                        ],
                    )),
                    CreativeKind::Animation => root
                        .child(gpu_tracks_canvas(
                            &theme,
                            Vec::new(),
                            Some(self.level),
                            50.0,
                        ))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                };

                if self.base.disabled {
                    root = root.opacity(0.55);
                }
                if let Some(ov) = theme.components.get(Self::component_name()) {
                    root = apply_component_override(root, ov);
                }
                if let Some(ref ov) = self.base.style_override {
                    root = apply_component_override(root, ov);
                }
                root
            }
        }
    };
}

// Dynamic Tool & Contextual Configuration Bars (5)
bespoke_creative_widget!(
    ToolOptionsBar,
    "Tool Options Bar",
    "Tool",
    "Brush 24px · 90%",
    Toolbar
);
bespoke_creative_widget!(
    ContextualTaskBar,
    "Contextual Task Bar",
    "Context",
    "Select Subject · Feather",
    Toolbar
);
bespoke_creative_widget!(
    ObjectFormattingBar,
    "Object Formatting Bar",
    "Format",
    "Fill · Stroke 2px",
    Toolbar
);
bespoke_creative_widget!(
    WorkspaceLayoutSwitcher,
    "Workspace Layout Switcher",
    "Layout",
    "Studio Essentials",
    Toolbar
);
bespoke_creative_widget!(
    QuickActionsMacroBar,
    "Quick Actions Macro Bar",
    "Macros",
    "Export 2x PNG",
    Toolbar
);

// Color, Hue, Saturation & Tonal Adjustment Tools (8)
bespoke_creative_widget!(
    HueSaturationRangePanel,
    "Hue / Saturation Range",
    "HSL",
    "H:+8 S:+12 L:0",
    ColorGrade
);
bespoke_creative_widget!(
    LevelsBlackWhiteSlider,
    "Levels Black/White Slider",
    "Levels",
    "12 / 1.04 / 248",
    ColorGrade
);
bespoke_creative_widget!(
    ColorBalanceSplitToning,
    "Color Balance Split Toning",
    "Tone",
    "Highlights +14 Warm",
    ColorGrade
);
bespoke_creative_widget!(
    VibranceExposureStrip,
    "Vibrance & Exposure Strip",
    "Exposure",
    "+0.35 EV · Vib +18",
    ColorGrade
);
bespoke_creative_widget!(
    SelectiveColorChannelMixer,
    "Selective Color Mixer",
    "CMYK",
    "Cyan -6% · Magenta +4%",
    ColorGrade
);
bespoke_creative_widget!(
    ForegroundBackgroundColorWell,
    "FG / BG Color Well",
    "Swatches",
    "#E75C24 / #38BDF8",
    ColorGrade
);
bespoke_creative_widget!(
    ColorHarmonySpectrumWheel,
    "Color Harmony Wheel",
    "Harmony",
    "Triadic · Complementary",
    ColorGrade
);
bespoke_creative_widget!(
    LutColorPresetBrowser,
    "LUT Color Preset Browser",
    "LUT",
    "Kodak 2383 · Optical",
    ColorGrade
);

// Selection, Vector & Masking Controls (7)
bespoke_creative_widget!(
    SelectionModeBooleanBar,
    "Selection Mode Boolean Bar",
    "Select",
    "New | Add | Subtract",
    VectorMask
);
bespoke_creative_widget!(
    SelectMaskEdgeRefinement,
    "Select & Mask Edge Refine",
    "Mask",
    "Radius 3px · Smooth 12",
    VectorMask
);
bespoke_creative_widget!(
    VectorPathAnchorBar,
    "Vector Path Anchor Bar",
    "Bezier",
    "Smooth symmetric handles",
    VectorMask
);
bespoke_creative_widget!(
    PathfinderShapeBooleanBar,
    "Pathfinder Shape Boolean",
    "Boolean",
    "Unite · Exclude",
    VectorMask
);
bespoke_creative_widget!(
    StrokeDashEndpointConfigurator,
    "Stroke Dash & Endpoint",
    "Stroke",
    "2px · Round Cap · 6/4",
    VectorMask
);
bespoke_creative_widget!(
    FreeTransformWarpGridBar,
    "Free Transform Warp Grid",
    "Warp",
    "3×3 Mesh Envelope",
    VectorMask
);
bespoke_creative_widget!(
    LayerStylesFxStack,
    "Layer Styles FX Stack",
    "FX",
    "Inner Glow + Drop Shadow",
    VectorMask
);

// Diagramming, Shape & Smart-Container Controls (6)
bespoke_creative_widget!(
    ShapeLibraryStencilManager,
    "Shape Library Stencil",
    "Stencils",
    "Flowchart · Cloud · UI",
    Diagram
);
bespoke_creative_widget!(
    SwimlanePoolConfigurator,
    "Swimlane Pool Config",
    "Swimlane",
    "3 lanes · Horizontal",
    Diagram
);
bespoke_creative_widget!(
    ConditionalFormattingRuleBuilder,
    "Conditional Format Rules",
    "Rules",
    "If latency > 50ms → Amber",
    Diagram
);
bespoke_creative_widget!(
    DataLinkingFieldsInspector,
    "Data Linking Inspector",
    "Data",
    "CSV Row #4 bound",
    Diagram
);
bespoke_creative_widget!(
    LineRoutingJumpStyleBar,
    "Line Routing & Jump Style",
    "Routing",
    "Orthogonal · Arc jump",
    Diagram
);
bespoke_creative_widget!(
    HotspotStateLayerManager,
    "Hotspot State Manager",
    "States",
    "Hover / Active / Overlay",
    Diagram
);

// Frame Animation, History & Automation Controls (7)
bespoke_creative_widget!(
    FrameAnimationStrip,
    "Frame Animation Strip",
    "Frames",
    "24 fps · Frame 8/24",
    Animation
);
bespoke_creative_widget!(
    OnionSkinningGhostControl,
    "Onion Skinning Control",
    "Ghost",
    "-2 / +2 frames · 35%",
    Animation
);
bespoke_creative_widget!(
    FrameTweeningGenerator,
    "Frame Tweening Generator",
    "Tween",
    "Insert 6 eased frames",
    Animation
);
bespoke_creative_widget!(
    LoopFrameDisposalBar,
    "Loop & Frame Disposal Bar",
    "Loop",
    "Forever · Dispose Bg",
    Animation
);
bespoke_creative_widget!(
    SpriteSheetPreviewer,
    "Sprite Sheet Previewer",
    "Atlas",
    "8×4 · 64×64px",
    Animation
);
bespoke_creative_widget!(
    HistoryStatesSnapshotScrubber,
    "History Snapshot Scrubber",
    "History",
    "State 18 / 24",
    Animation
);
bespoke_creative_widget!(
    ActionsMacroRecorderPanel,
    "Actions Macro Recorder",
    "Record",
    "Batch Optimize (5 steps)",
    Animation
);
