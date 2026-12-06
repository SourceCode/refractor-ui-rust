//! Responsive UI Breakpoint Engine, Multi-Device Viewport Matrix & Adaptive GPUI Layout Helpers
//! (`refractor-ui` v1.63.0 responsive parity).
//!
//! Provides mobile-first cascading [`Breakpoint`] / [`ResponsiveValue`] resolution,
//! the authoritative 15-device [`DEVICE_VIEWPORTS`] validation matrix (344px foldable cover
//! through 1920px desktop), WCAG touch-target sizing, and overflow-safe GPUI layout helpers
//! (`min_w_0` flex guards, responsive stack/row switching, safe-area insets).

use gpui::{Div, Styled, Window, div, px};
use refractor_security::clamp_f32;
use refractor_tokens::ThemeDensityMode;
use serde::{Deserialize, Serialize};

/// Mobile-first responsive breakpoint tiers aligned with Tailwind v4 & `refractor-ui`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Breakpoint {
    /// `< 640px` — ultra-narrow foldables & phones (`344px..639px`).
    Xs,
    /// `640px..767px` — large phones & landscape mobile.
    Sm,
    /// `768px..1023px` — portrait tablets (`iPad Mini`, `iPad Air`).
    Md,
    /// `1024px..1279px` — landscape tablets & compact laptops.
    #[default]
    Lg,
    /// `1280px..1535px` — standard desktop viewports.
    Xl,
    /// `>= 1536px` — wide & 4K desktop displays.
    Xl2,
}

impl Breakpoint {
    pub const ALL: [Self; 6] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl, Self::Xl2];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
            Self::Xl2 => "2xl",
        }
    }

    pub const fn min_width_px(self) -> f32 {
        match self {
            Self::Xs => 0.0,
            Self::Sm => 640.0,
            Self::Md => 768.0,
            Self::Lg => 1024.0,
            Self::Xl => 1280.0,
            Self::Xl2 => 1536.0,
        }
    }

    /// Classifies a logical viewport width in pixels into a [`Breakpoint`].
    pub fn from_width(width_px: f32) -> Self {
        let w = clamp_f32(width_px, 0.0, 16_384.0, 1024.0);
        if w >= 1536.0 {
            Self::Xl2
        } else if w >= 1280.0 {
            Self::Xl
        } else if w >= 1024.0 {
            Self::Lg
        } else if w >= 768.0 {
            Self::Md
        } else if w >= 640.0 {
            Self::Sm
        } else {
            Self::Xs
        }
    }

    /// Reads the live GPUI [`Window`] viewport width and returns the active [`Breakpoint`].
    pub fn from_window(window: &Window) -> Self {
        let width_px: f32 = window.viewport_size().width.into();
        Self::from_width(width_px)
    }

    pub const fn category(self) -> ViewportCategory {
        match self {
            Self::Xs | Self::Sm => ViewportCategory::Mobile,
            Self::Md => ViewportCategory::Tablet,
            Self::Lg | Self::Xl | Self::Xl2 => ViewportCategory::Desktop,
        }
    }

    pub const fn is_mobile(self) -> bool {
        matches!(self, Self::Xs | Self::Sm)
    }

    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Xs | Self::Sm | Self::Md)
    }
}

/// High-level viewport class for adaptive layout switching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewportCategory {
    Mobile,
    Tablet,
    Desktop,
}

/// Device platform family for the multi-device validation matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DevicePlatform {
    Ios,
    Android,
    Desktop,
}

/// Device screen orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewportOrientation {
    Portrait,
    Landscape,
}

/// Specification for one device in the 15-device responsive validation matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceViewportSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub platform: DevicePlatform,
    pub category: ViewportCategory,
    pub width_px: f32,
    pub height_px: f32,
    pub dpr: f32,
    pub orientation: ViewportOrientation,
}

/// Authoritative 15-device responsive viewport matrix matching `refractor-ui` (`344px`–`1920px`).
pub const DEVICE_VIEWPORTS: [DeviceViewportSpec; 15] = [
    DeviceViewportSpec {
        id: "galaxy-z-fold7-cover",
        name: "Samsung Galaxy Z Fold7 Cover",
        platform: DevicePlatform::Android,
        category: ViewportCategory::Mobile,
        width_px: 344.0,
        height_px: 882.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "galaxy-s25",
        name: "Samsung Galaxy S25",
        platform: DevicePlatform::Android,
        category: ViewportCategory::Mobile,
        width_px: 360.0,
        height_px: 780.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "iphone-compact",
        name: "iPhone Compact / SE",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Mobile,
        width_px: 375.0,
        height_px: 667.0,
        dpr: 2.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "iphone-17",
        name: "iPhone 17 / 16",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Mobile,
        width_px: 393.0,
        height_px: 852.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "iphone-17-pro",
        name: "iPhone 17 / 16 Pro",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Mobile,
        width_px: 402.0,
        height_px: 874.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "pixel-10-pro",
        name: "Google Pixel 10 Pro",
        platform: DevicePlatform::Android,
        category: ViewportCategory::Mobile,
        width_px: 410.0,
        height_px: 914.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "pixel-10",
        name: "Google Pixel 10",
        platform: DevicePlatform::Android,
        category: ViewportCategory::Mobile,
        width_px: 412.0,
        height_px: 924.0,
        dpr: 2.625,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "iphone-17-pro-max",
        name: "iPhone 17 / 16 Pro Max",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Mobile,
        width_px: 440.0,
        height_px: 956.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "pixel-10-pro-xl",
        name: "Google Pixel 10 Pro XL",
        platform: DevicePlatform::Android,
        category: ViewportCategory::Mobile,
        width_px: 448.0,
        height_px: 997.0,
        dpr: 3.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "ipad-mini",
        name: "iPad Mini",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Tablet,
        width_px: 744.0,
        height_px: 1133.0,
        dpr: 2.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "ipad-air",
        name: "iPad Air / Pro 11\"",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Tablet,
        width_px: 820.0,
        height_px: 1180.0,
        dpr: 2.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "ipad-pro-13",
        name: "iPad Pro 13\"",
        platform: DevicePlatform::Ios,
        category: ViewportCategory::Tablet,
        width_px: 1024.0,
        height_px: 1366.0,
        dpr: 2.0,
        orientation: ViewportOrientation::Portrait,
    },
    DeviceViewportSpec {
        id: "laptop-13",
        name: "Compact Laptop 13\"",
        platform: DevicePlatform::Desktop,
        category: ViewportCategory::Desktop,
        width_px: 1280.0,
        height_px: 800.0,
        dpr: 2.0,
        orientation: ViewportOrientation::Landscape,
    },
    DeviceViewportSpec {
        id: "desktop-standard",
        name: "Desktop Standard",
        platform: DevicePlatform::Desktop,
        category: ViewportCategory::Desktop,
        width_px: 1440.0,
        height_px: 900.0,
        dpr: 1.0,
        orientation: ViewportOrientation::Landscape,
    },
    DeviceViewportSpec {
        id: "desktop-ultrawide",
        name: "Desktop Full HD / Ultrawide",
        platform: DevicePlatform::Desktop,
        category: ViewportCategory::Desktop,
        width_px: 1920.0,
        height_px: 1080.0,
        dpr: 1.5,
        orientation: ViewportOrientation::Landscape,
    },
];

/// Mobile-first cascading responsive value container (`xs -> sm -> md -> lg -> xl -> 2xl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponsiveValue<T: Copy> {
    pub xs: T,
    pub sm: Option<T>,
    pub md: Option<T>,
    pub lg: Option<T>,
    pub xl: Option<T>,
    pub xl2: Option<T>,
}

impl<T: Copy> ResponsiveValue<T> {
    pub const fn new(xs: T) -> Self {
        Self {
            xs,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xl2: None,
        }
    }

    pub const fn sm(mut self, val: T) -> Self {
        self.sm = Some(val);
        self
    }

    pub const fn md(mut self, val: T) -> Self {
        self.md = Some(val);
        self
    }

    pub const fn lg(mut self, val: T) -> Self {
        self.lg = Some(val);
        self
    }

    pub const fn xl(mut self, val: T) -> Self {
        self.xl = Some(val);
        self
    }

    pub const fn xl2(mut self, val: T) -> Self {
        self.xl2 = Some(val);
        self
    }

    /// Resolves the active value using mobile-first cascade down from `bp`.
    pub const fn resolve(self, bp: Breakpoint) -> T {
        match bp {
            Breakpoint::Xs => self.xs,
            Breakpoint::Sm => match self.sm {
                Some(v) => v,
                None => self.xs,
            },
            Breakpoint::Md => match self.md {
                Some(v) => v,
                None => self.resolve(Breakpoint::Sm),
            },
            Breakpoint::Lg => match self.lg {
                Some(v) => v,
                None => self.resolve(Breakpoint::Md),
            },
            Breakpoint::Xl => match self.xl {
                Some(v) => v,
                None => self.resolve(Breakpoint::Lg),
            },
            Breakpoint::Xl2 => match self.xl2 {
                Some(v) => v,
                None => self.resolve(Breakpoint::Xl),
            },
        }
    }

    pub fn resolve_width(self, width_px: f32) -> T {
        self.resolve(Breakpoint::from_width(width_px))
    }
}

/// Safe-area viewport insets (notch, taskbar, or dock clearance).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SafeAreaInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// Computed adaptive layout & ergonomic metrics for a viewport width and density mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResponsiveMetrics {
    pub breakpoint: Breakpoint,
    pub category: ViewportCategory,
    pub columns: usize,
    pub container_padding_px: f32,
    pub gutter_px: f32,
    pub min_hit_target_px: f32,
    pub stack_vertically: bool,
    pub collapse_sidebar: bool,
}

impl ResponsiveMetrics {
    pub fn from_width(width_px: f32, density: ThemeDensityMode) -> Self {
        let bp = Breakpoint::from_width(width_px);
        let category = bp.category();
        let dm = density.metrics();
        let columns = match bp {
            Breakpoint::Xs | Breakpoint::Sm => 1,
            Breakpoint::Md => 2,
            Breakpoint::Lg | Breakpoint::Xl => 3,
            Breakpoint::Xl2 => 4,
        };
        let base_pad = match bp {
            Breakpoint::Xs => 10.0,
            Breakpoint::Sm => 12.0,
            Breakpoint::Md => 16.0,
            Breakpoint::Lg => 20.0,
            Breakpoint::Xl | Breakpoint::Xl2 => 24.0,
        };
        let base_gutter = match bp {
            Breakpoint::Xs | Breakpoint::Sm => 8.0,
            Breakpoint::Md => 12.0,
            Breakpoint::Lg | Breakpoint::Xl | Breakpoint::Xl2 => 16.0,
        };
        let min_hit_target_px = if bp.is_mobile() {
            dm.min_hit_target_px.max(44.0)
        } else {
            dm.min_hit_target_px
        };

        Self {
            breakpoint: bp,
            category,
            columns,
            container_padding_px: (base_pad * dm.spacing_scale).round(),
            gutter_px: (base_gutter * dm.spacing_scale).round(),
            min_hit_target_px,
            stack_vertically: bp.is_mobile(),
            collapse_sidebar: bp.is_compact(),
        }
    }

    pub fn from_window(window: &Window, density: ThemeDensityMode) -> Self {
        let width_px: f32 = window.viewport_size().width.into();
        Self::from_width(width_px, density)
    }
}

/// Returns a GPUI flex container that stacks vertically on Mobile (`< 768px`)
/// and lays out horizontally on Tablet/Desktop (`>= 768px`), with `min_w_0` overflow protection.
pub fn responsive_stack(window: &Window) -> Div {
    let bp = Breakpoint::from_window(window);
    if bp.is_mobile() {
        div().w_full().min_w_0().flex().flex_col().gap(px(8.0))
    } else {
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
    }
}

/// Returns a responsive wrapping toolbar/chip row with `min_w_0` overflow safety.
pub fn responsive_wrap_row(window: &Window) -> Div {
    let bp = Breakpoint::from_window(window);
    let gap = if bp.is_mobile() { 6.0 } else { 10.0 };
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(gap))
}
