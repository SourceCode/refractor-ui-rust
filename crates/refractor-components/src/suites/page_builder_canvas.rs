//! Suite 16: Visual Page Builder, Global Site Styles/SEO, Infinite Canvas & Multiplayer Facilitation
//! (51 bespoke responsive GPUI components — `refractor-ui` v1.61.0–v1.62.0 parity).

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};
use refractor_core::{
    BaseProps, Breakpoint, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, optical_surface,
};
use refractor_security::clamp_f32;
use refractor_tokens::RgbColor;

use super::{gpu_matrix_canvas, gpu_meter, gpu_scatter_canvas, kv_rows, pill_strip, suite_header};

#[derive(Debug, Clone, Copy)]
enum BuilderKind {
    PageBlock,
    StyleSeo,
    SpatialCanvas,
    Multiplayer,
}

macro_rules! bespoke_builder_widget {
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
                    level: 0.78,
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
                let bp = Breakpoint::from_window(window);
                let pad = if bp.is_mobile() { 12.0 } else { 16.0 };
                let fg = color_str_to_hsla(&theme.palette.text.primary, RgbColor::new(15, 23, 42));
                let mut root = optical_surface(&theme, SurfaceVariant::Slab)
                    .w_full()
                    .min_w_0()
                    .p(px(pad))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(suite_header(&theme, self.title, Some(self.badge)));

                root = match BuilderKind::$kind {
                    BuilderKind::PageBlock => root
                        .child(pill_strip(
                            &theme,
                            vec!["Mobile".into(), "Tablet".into(), "Desktop".into()],
                            Some(match bp {
                                Breakpoint::Xs | Breakpoint::Sm => 0,
                                Breakpoint::Md => 1,
                                _ => 2,
                            }),
                        ))
                        .child(kv_rows(&theme, vec![("Active".into(), self.value)])),
                    BuilderKind::StyleSeo => root
                        .child(kv_rows(
                            &theme,
                            vec![
                                ("Audit".into(), self.value),
                                ("WCAG".into(), "AA 4.5:1+".into()),
                            ],
                        ))
                        .child(gpu_meter(&theme, self.level, true)),
                    BuilderKind::SpatialCanvas => root
                        .child(gpu_scatter_canvas(&theme, Vec::new(), 56.0))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                    BuilderKind::Multiplayer => root
                        .child(gpu_matrix_canvas(&theme, 2, 6, Vec::new(), 44.0))
                        .child(pill_strip(
                            &theme,
                            vec!["3 Online".into(), "Sync Live".into()],
                            Some(0),
                        )),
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

// Visual Page Builder & Section Blocks (13)
bespoke_builder_widget!(
    FluidGridSnapCanvas,
    "Fluid Grid Snap Canvas",
    "Grid",
    "12-col fluid snap",
    PageBlock
);
bespoke_builder_widget!(
    SectionWrapperActionBar,
    "Section Wrapper Action Bar",
    "Section",
    "Hero · Move / Duplicate",
    PageBlock
);
bespoke_builder_widget!(
    InsertionDropIndicator,
    "Insertion Drop Indicator",
    "Drop",
    "Insert block here",
    PageBlock
);
bespoke_builder_widget!(
    FloatingBlockToolbar,
    "Floating Block Toolbar",
    "Toolbar",
    "Align · Layer · Lock",
    PageBlock
);
bespoke_builder_widget!(
    BoxModelSpacingEditor,
    "Box Model Spacing Editor",
    "Box",
    "M:16 P:20",
    PageBlock
);
bespoke_builder_widget!(
    ImageFocalPointPicker,
    "Image Focal Point Picker",
    "Focal",
    "50% × 42%",
    PageBlock
);
bespoke_builder_widget!(
    BreakpointViewportSwitcher,
    "Breakpoint Viewport Switcher",
    "Responsive",
    "344px · 820px · 1440px",
    PageBlock
);
bespoke_builder_widget!(
    SectionBlockOutlineTree,
    "Section Block Outline Tree",
    "Outline",
    "Header / Hero / Grid",
    PageBlock
);
bespoke_builder_widget!(
    SectionTemplateCatalog,
    "Section Template Catalog",
    "Templates",
    "24 optical sections",
    PageBlock
);
bespoke_builder_widget!(
    BlockPickerPopover,
    "Block Picker Popover",
    "Blocks",
    "Text · Card · Chart",
    PageBlock
);
bespoke_builder_widget!(
    SitePageTreeManager,
    "Site Page Tree Manager",
    "Pages",
    "/ · /docs · /pricing",
    PageBlock
);
bespoke_builder_widget!(
    DynamicCollectionBinder,
    "Dynamic Collection Binder",
    "CMS",
    "Bound: projects[]",
    PageBlock
);
bespoke_builder_widget!(
    SyncedSectionManager,
    "Synced Section Manager",
    "Synced",
    "Global Footer (12 uses)",
    PageBlock
);

// Site Styles, Publishing & SEO (11)
bespoke_builder_widget!(
    ColorThemePaletteMatrix,
    "Color Theme Palette Matrix",
    "Palette",
    "67 presets",
    StyleSeo
);
bespoke_builder_widget!(
    TypographyPairingPicker,
    "Typography Pairing Picker",
    "Type",
    "Plus Jakarta + JetBrains",
    StyleSeo
);
bespoke_builder_widget!(
    GlobalButtonStyleCustomizer,
    "Global Button Customizer",
    "Buttons",
    "Capsule 9999px",
    StyleSeo
);
bespoke_builder_widget!(
    SectionBackgroundInspector,
    "Section Background Inspector",
    "Surface",
    "Optical Slab",
    StyleSeo
);
bespoke_builder_widget!(
    SectionShapeDividerPicker,
    "Section Shape Divider",
    "Divider",
    "Prism Wave",
    StyleSeo
);
bespoke_builder_widget!(
    CustomCodeInjectionDrawer,
    "Custom Code Injection",
    "Head/Body",
    "Sanitized CSP",
    StyleSeo
);
bespoke_builder_widget!(
    PublishScheduleStatusBar,
    "Publish Schedule Status Bar",
    "Deploy",
    "Live · Scheduled",
    StyleSeo
);
bespoke_builder_widget!(
    SeoOgCardPreviewer,
    "SEO & OpenGraph Previewer",
    "SEO",
    "1200×630 OG Card",
    StyleSeo
);
bespoke_builder_widget!(
    MediaAssetLibraryDrawer,
    "Media Asset Library",
    "Assets",
    "48 optimized PNG/SVG",
    StyleSeo
);
bespoke_builder_widget!(
    UrlRedirectMappingTable,
    "URL Redirect Mapping Table",
    "301/302",
    "14 active routes",
    StyleSeo
);
bespoke_builder_widget!(
    A11yContrastAuditPanel,
    "A11y Contrast Audit Panel",
    "WCAG",
    "100% AA pass",
    StyleSeo
);

// Infinite Canvas & Spatial Primitives (13)
bespoke_builder_widget!(
    CanvasMinimapNavigator,
    "Canvas Minimap Navigator",
    "Minimap",
    "Viewport 100%",
    SpatialCanvas
);
bespoke_builder_widget!(
    CanvasZoomFitHud,
    "Canvas Zoom Fit HUD",
    "Zoom",
    "100% · Fit All",
    SpatialCanvas
);
bespoke_builder_widget!(
    SelectPanModeSwitcher,
    "Select / Pan Mode Switcher",
    "Mode",
    "Select (V) | Hand (H)",
    SpatialCanvas
);
bespoke_builder_widget!(
    FrameOutlineDrawer,
    "Frame Outline Drawer",
    "Frames",
    "6 artboards",
    SpatialCanvas
);
bespoke_builder_widget!(
    CanvasGridSnapPopover,
    "Canvas Grid Snap Popover",
    "Snap",
    "8px dot grid",
    SpatialCanvas
);
bespoke_builder_widget!(
    DeepLinkFocusHalo,
    "Deep Link Focus Halo",
    "Anchor",
    "#frame-hero",
    SpatialCanvas
);
bespoke_builder_widget!(
    FloatingCreationDock,
    "Floating Creation Dock",
    "Create",
    "Note · Shape · Text",
    SpatialCanvas
);
bespoke_builder_widget!(
    StickyNoteBulkCreator,
    "Sticky Note Bulk Creator",
    "Notes",
    "6 notes ready",
    SpatialCanvas
);
bespoke_builder_widget!(
    SmartConnectorAnchors,
    "Smart Connector Anchors",
    "Links",
    "Orthogonal elbow",
    SpatialCanvas
);
bespoke_builder_widget!(
    ArtboardFrameContainer,
    "Artboard Frame Container",
    "Artboard",
    "1440 × 900",
    SpatialCanvas
);
bespoke_builder_widget!(
    FreehandSmartDrawBar,
    "Freehand Smart Draw Bar",
    "Ink",
    "Smooth 2px pen",
    SpatialCanvas
);
bespoke_builder_widget!(
    MindMapBranchNode,
    "Mind Map Branch Node",
    "Branch",
    "3 child nodes",
    SpatialCanvas
);
bespoke_builder_widget!(
    SpatialCardEmbed,
    "Spatial Card Embed",
    "Embed",
    "Live preview",
    SpatialCanvas
);

// Spatial Organization & Multiplayer Facilitation (14)
bespoke_builder_widget!(
    AutoTidyGridHandles,
    "Auto Tidy Grid Handles",
    "Tidy",
    "16px spacing",
    Multiplayer
);
bespoke_builder_widget!(
    DynamicAlignmentGuides,
    "Dynamic Alignment Guides",
    "Guides",
    "Center X/Y locked",
    Multiplayer
);
bespoke_builder_widget!(
    AffinityClusterAction,
    "Affinity Cluster Action",
    "Cluster",
    "Group by tag",
    Multiplayer
);
bespoke_builder_widget!(
    TwoTierObjectLock,
    "Two-Tier Object Lock",
    "Lock",
    "Position locked",
    Multiplayer
);
bespoke_builder_widget!(
    ObjectTypeTransformer,
    "Object Type Transformer",
    "Convert",
    "Note → Card",
    Multiplayer
);
bespoke_builder_widget!(
    LaserPointerTrail,
    "Laser Pointer Trail",
    "Laser",
    "Fade 1.2s",
    Multiplayer
);
bespoke_builder_widget!(
    MultiplayerCursorChat,
    "Multiplayer Cursor Chat",
    "Chat",
    "Live typing",
    Multiplayer
);
bespoke_builder_widget!(
    FollowMeBroadcastControl,
    "Follow Me Broadcast",
    "Follow",
    "3 followers",
    Multiplayer
);
bespoke_builder_widget!(
    SharedWorkshopTimer,
    "Shared Workshop Timer",
    "Timer",
    "04:30 remaining",
    Multiplayer
);
bespoke_builder_widget!(
    DotVotingSessionBar,
    "Dot Voting Session Bar",
    "Vote",
    "5 votes left",
    Multiplayer
);
bespoke_builder_widget!(
    BlindBrainstormToggle,
    "Blind Brainstorm Toggle",
    "Private",
    "Cards hidden",
    Multiplayer
);
bespoke_builder_widget!(
    SpatialPresentationPlayer,
    "Spatial Presentation Player",
    "Slides",
    "Frame 2 / 8",
    Multiplayer
);
bespoke_builder_widget!(
    SpatialCommentPinFilter,
    "Spatial Comment Pin Filter",
    "Pins",
    "4 open threads",
    Multiplayer
);
bespoke_builder_widget!(
    StampReactionEmoteWheel,
    "Stamp Reaction Emote Wheel",
    "React",
    "6 stamps",
    Multiplayer
);
