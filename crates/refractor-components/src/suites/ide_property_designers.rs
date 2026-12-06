//! Suite 14: Property Sheets, Type Editors, Visual Form Designers & IDE Debugging Panels
//! (23 bespoke responsive GPUI components — `refractor-ui` v1.56.0–v1.59.0 parity).

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};
use refractor_core::{
    BaseProps, Breakpoint, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, optical_surface,
};
use refractor_security::clamp_f32;
use refractor_tokens::RgbColor;

use super::{gpu_matrix_canvas, gpu_meter, kv_rows, pill_strip, suite_header};

#[derive(Debug, Clone, Copy)]
enum IdeKind {
    PropertySheet,
    TypeInspector,
    FormDesigner,
    BuildDebugger,
}

macro_rules! bespoke_ide_widget {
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
                    level: 0.72,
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

                root = match IdeKind::$kind {
                    IdeKind::PropertySheet => root
                        .child(pill_strip(
                            &theme,
                            vec!["General".into(), "Build".into(), "Advanced".into()],
                            Some(0),
                        ))
                        .child(kv_rows(
                            &theme,
                            vec![
                                ("Context".into(), self.value),
                                ("Scope".into(), "Release | x64".into()),
                            ],
                        )),
                    IdeKind::TypeInspector => root
                        .child(kv_rows(
                            &theme,
                            vec![
                                ("Property".into(), self.value),
                                ("Override".into(), "Local".into()),
                            ],
                        ))
                        .child(gpu_meter(&theme, self.level, true)),
                    IdeKind::FormDesigner => root
                        .child(gpu_matrix_canvas(&theme, 3, 6, Vec::new(), 56.0))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                    IdeKind::BuildDebugger => root
                        .child(pill_strip(
                            &theme,
                            vec![
                                "Errors (0)".into(),
                                "Warnings (0)".into(),
                                "Info (2)".into(),
                            ],
                            Some(0),
                        ))
                        .child(kv_rows(
                            &theme,
                            vec![
                                ("Target".into(), self.value),
                                ("Thread".into(), "main #1".into()),
                            ],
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

// Property Sheets & Classic Configuration Dialogs (5)
bespoke_ide_widget!(
    TabbedPropertySheet,
    "Tabbed Property Sheet",
    "Dialog",
    "OK / Apply",
    PropertySheet
);
bespoke_ide_widget!(
    CategoryTreePropertyDialog,
    "Category Tree Dialog",
    "Tree",
    "Common Properties",
    PropertySheet
);
bespoke_ide_widget!(
    ConfigurationScopeBar,
    "Configuration Scope Bar",
    "Scope",
    "Release · x64",
    PropertySheet
);
bespoke_ide_widget!(
    GroupBoxFrame,
    "Group Box Frame",
    "Fieldset",
    "Optical Surface",
    PropertySheet
);
bespoke_ide_widget!(
    ConfigurationWizard,
    "Configuration Wizard",
    "Wizard",
    "Step 2 of 4",
    PropertySheet
);

// Property Inspectors & Type Editors (6)
bespoke_ide_widget!(
    ObjectPropertyGrid,
    "Object Property Grid",
    "Inspector",
    "Categorized",
    TypeInspector
);
bespoke_ide_widget!(
    EllipsisSubDialogCell,
    "Ellipsis Sub-Dialog Cell",
    "Editor",
    "Font / Color…",
    TypeInspector
);
bespoke_ide_widget!(
    BitmaskFlagsChecklist,
    "Bitmask Flags Checklist",
    "Bitmask",
    "0x0000000F",
    TypeInspector
);
bespoke_ide_widget!(
    CollectionItemEditor,
    "Collection Item Editor",
    "List",
    "4 items",
    TypeInspector
);
bespoke_ide_widget!(
    ParameterSignatureBuilder,
    "Parameter Signature Builder",
    "Signature",
    "fn(ctx: &App)",
    TypeInspector
);
bespoke_ide_widget!(
    ValueOverrideIndicator,
    "Value Override Indicator",
    "Override",
    "Modified",
    TypeInspector
);

// Visual Form Designers & Component Configuration (6)
bespoke_ide_widget!(
    ComponentToolboxPalette,
    "Component Toolbox Palette",
    "Toolbox",
    "491 widgets",
    FormDesigner
);
bespoke_ide_widget!(
    VisualDesignSurface,
    "Visual Design Surface",
    "WYSIWYG",
    "Snap 8px",
    FormDesigner
);
bespoke_ide_widget!(
    ComponentTrayShelf,
    "Component Tray Shelf",
    "Services",
    "Timer · Watcher",
    FormDesigner
);
bespoke_ide_widget!(
    TabOrderOverlay,
    "Tab Order Overlay",
    "A11y",
    "1 → 2 → 3",
    FormDesigner
);
bespoke_ide_widget!(
    AnchorDockSelector,
    "Anchor & Dock Selector",
    "Layout",
    "Top | Left | Fill",
    FormDesigner
);
bespoke_ide_widget!(
    EventSignalBindingGrid,
    "Event Signal Binding Grid",
    "Signals",
    "OnClick → submit",
    FormDesigner
);

// IDE Build, Environment & Debugging Panels (6)
bespoke_ide_widget!(
    CompilerFlagMatrix,
    "Compiler Flag Matrix",
    "CLI",
    "--release -D warnings",
    BuildDebugger
);
bespoke_ide_widget!(
    EnvironmentPathEditor,
    "Environment Path Editor",
    "ENV",
    "PATH (12 entries)",
    BuildDebugger
);
bespoke_ide_widget!(
    WatchLocalsInspector,
    "Watch & Locals Inspector",
    "Debug",
    "frame_ms = 6.9",
    BuildDebugger
);
bespoke_ide_widget!(
    CallStackThreadSwitcher,
    "Call Stack Thread Switcher",
    "Stack",
    "render() :142",
    BuildDebugger
);
bespoke_ide_widget!(
    ProblemsDiagnosticsList,
    "Problems Diagnostics List",
    "Lint",
    "0 errors",
    BuildDebugger
);
bespoke_ide_widget!(
    ObjectBrowserExplorer,
    "Object Browser Explorer",
    "Symbols",
    "refractor_core",
    BuildDebugger
);
