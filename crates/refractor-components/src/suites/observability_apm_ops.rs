//! Suite 15: Infrastructure Observability, Log Management, APM & Incident Ops
//! (25 bespoke responsive GPUI components — `refractor-ui` v1.60.0 parity).

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};
use refractor_core::{
    BaseProps, Breakpoint, SurfaceVariant, active_theme, apply_component_override,
    color_str_to_hsla, optical_surface,
};
use refractor_security::clamp_f32;
use refractor_tokens::RgbColor;

use super::{
    gpu_bar_canvas, gpu_matrix_canvas, gpu_meter, gpu_tracks_canvas, kv_rows, pill_strip,
    suite_header,
};

#[derive(Debug, Clone, Copy)]
enum ObsKind {
    MetricTile,
    HexMap,
    LogStream,
    TraceWaterfall,
    IncidentRail,
}

macro_rules! bespoke_obs_widget {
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
                    level: 0.84,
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

                root = match ObsKind::$kind {
                    ObsKind::MetricTile => root
                        .child(div().text_size(px(20.0)).text_color(fg).child(self.value))
                        .child(gpu_bar_canvas(&theme, Vec::new(), 44.0, true)),
                    ObsKind::HexMap => root
                        .child(gpu_matrix_canvas(&theme, 4, 8, Vec::new(), 60.0))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                    ObsKind::LogStream => root
                        .child(pill_strip(
                            &theme,
                            vec![
                                "env:prod".into(),
                                "region:us-west-2".into(),
                                "service:*".into(),
                            ],
                            Some(0),
                        ))
                        .child(kv_rows(&theme, vec![("Status".into(), self.value)])),
                    ObsKind::TraceWaterfall => root
                        .child(gpu_tracks_canvas(
                            &theme,
                            Vec::new(),
                            Some(self.level),
                            54.0,
                        ))
                        .child(div().text_size(px(12.0)).text_color(fg).child(self.value)),
                    ObsKind::IncidentRail => root
                        .child(kv_rows(
                            &theme,
                            vec![
                                ("SLO".into(), self.value),
                                ("Budget".into(), "99.95%".into()),
                            ],
                        ))
                        .child(gpu_meter(&theme, self.level, true)),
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

// Observability & Metric Dashboards (7)
bespoke_obs_widget!(
    HostContainerHexMap,
    "Host Container Hex Map",
    "Infra",
    "128 healthy nodes",
    HexMap
);
bespoke_obs_widget!(
    GlobalTimeframePicker,
    "Global Timeframe Picker",
    "Time",
    "Last 15m · Live",
    LogStream
);
bespoke_obs_widget!(
    TemplateVariableBar,
    "Template Variable Bar",
    "Scope",
    "env:prod · us-west-2",
    LogStream
);
bespoke_obs_widget!(
    QueryThresholdKpiTile,
    "Query Threshold KPI Tile",
    "KPI",
    "99.98% OK",
    MetricTile
);
bespoke_obs_widget!(
    RankedBreakdownList,
    "Ranked Breakdown List",
    "Top-N",
    "api-gateway (42%)",
    MetricTile
);
bespoke_obs_widget!(
    PeriodChangeWidget,
    "Period Change Widget",
    "Delta",
    "+14.2% vs 7d",
    MetricTile
);
bespoke_obs_widget!(
    MetricTagQueryBuilder,
    "Metric Tag Query Builder",
    "PromQL",
    "avg:cpu.user{prod}",
    LogStream
);

// Log Management, APM & Incident Ops (18)
bespoke_obs_widget!(
    LogExplorerLiveTail,
    "Log Explorer Live Tail",
    "Logs",
    "1,420 lines/s",
    LogStream
);
bespoke_obs_widget!(
    LogPatternClusterer,
    "Log Pattern Clusterer",
    "ML",
    "12 signatures",
    LogStream
);
bespoke_obs_widget!(
    EventDeploymentOverlay,
    "Event Deployment Overlay",
    "Deploy",
    "v1.63.0 rolled out",
    TraceWaterfall
);
bespoke_obs_widget!(
    LogContextDrawer,
    "Log Context Drawer",
    "Trace",
    "±25 surrounding lines",
    LogStream
);
bespoke_obs_widget!(
    FacetTagSidebar,
    "Facet Tag Sidebar",
    "Facets",
    "status:200 (98%)",
    LogStream
);
bespoke_obs_widget!(
    ServiceRedMetricsCard,
    "Service RED Metrics Card",
    "APM",
    "420 rps · 12ms p95",
    MetricTile
);
bespoke_obs_widget!(
    TraceWaterfallInspector,
    "Trace Waterfall Inspector",
    "Span",
    "38.4ms · 14 spans",
    TraceWaterfall
);
bespoke_obs_widget!(
    ContinuousProfilerView,
    "Continuous Profiler View",
    "CPU",
    "paint_quad 14.2%",
    TraceWaterfall
);
bespoke_obs_widget!(
    ErrorTrackingGrouper,
    "Error Tracking Grouper",
    "Errors",
    "0 regressions",
    IncidentRail
);
bespoke_obs_widget!(
    ServiceDependencyMap,
    "Service Dependency Map",
    "Graph",
    "8 upstream · 4 downstream",
    HexMap
);
bespoke_obs_widget!(
    SloErrorBudgetTracker,
    "SLO Error Budget Tracker",
    "SLO",
    "99.95% target",
    IncidentRail
);
bespoke_obs_widget!(
    MonitorStatusMatrix,
    "Monitor Status Matrix",
    "Monitors",
    "42 OK · 0 Alert",
    HexMap
);
bespoke_obs_widget!(
    HeartbeatCheckTile,
    "Heartbeat Check Tile",
    "Uptime",
    "100% · 18ms",
    IncidentRail
);
bespoke_obs_widget!(
    SyntheticStepViewer,
    "Synthetic Step Viewer",
    "E2E",
    "6/6 assertions pass",
    TraceWaterfall
);
bespoke_obs_widget!(
    IncidentResponderRail,
    "Incident Responder Rail",
    "On-Call",
    "SEV-3 mitigated",
    IncidentRail
);
bespoke_obs_widget!(
    InvestigationNotebook,
    "Investigation Notebook",
    "Postmortem",
    "4 pinned snapshots",
    LogStream
);
bespoke_obs_widget!(
    SynchronizedCrosshairBar,
    "Synchronized Crosshair Bar",
    "Sync",
    "T+00:14:22.400",
    TraceWaterfall
);
bespoke_obs_widget!(
    CollapsibleWidgetGroup,
    "Collapsible Widget Group",
    "Group",
    "6 panels expanded",
    IncidentRail
);
