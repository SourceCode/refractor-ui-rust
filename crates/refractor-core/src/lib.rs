//! Core GPUI + Iced-inspired UI framework engine for **Refractor UI for Rust**.
//!
//! Combines:
//! - **Refractor Optical Glass (`refractor-ui`)** multi-material token & Open-Internals architecture
//! - **Zed GPUI (`gpui`)** GPU-accelerated rendering, flexbox layout, and entity reactivity
//! - **Iced-inspired** declarative `RefractorApp` (`State` + `Message` + `update` + `view` + `Task`) ergonomics

pub mod app;
pub mod astryx;
pub mod fx_overlay;
pub mod gpui_bridge;
pub mod interaction;
pub mod material_gpu;
pub mod motion;
pub mod optical;
pub mod responsive;
pub mod sensory;
pub mod shader;

pub use app::{AppHost, RefractorApp, Subscription, Task, run_app};
pub use astryx::{
    A11yContract, BaseProps, BestPractice, ComponentCategory, ComponentDoc, ControllableState,
    PropDoc, ThemeProps,
};
pub use fx_overlay::{
    FxOverlay, FxOverlaySpec, MAX_OVERLAY_OPACITY, OpticalBackdrop, clamp_overlay_opacity,
};
pub use gpui_bridge::{
    ThemeGlobal, active_theme, color_str_to_hsla, hex_to_hsla, init_theme, rgb_to_hsla,
    rgba_to_hsla, set_theme, set_theme_by_id,
};
pub use interaction::{
    FocusRingSpec, HeadlessDisclosureState, HeadlessTabsState, KeyAction, KeyboardEvent,
    LiveAnnouncer, LiveAnnouncerPoliteness, RovingOrientation, roving_next_enabled_index,
    roving_next_index, roving_typeahead_index, should_handle_key,
};
pub use material_gpu::{
    AdaptiveInkMode, DprMetrics, ExtractedAccents, GpuCapabilityTier, GpuPerformanceGuardrail,
    extract_dominant_accents, hairline_width_px, resolve_adaptive_ink_mode, snap_to_device_pixel,
    step_down_gpu_tier,
};
pub use motion::{
    FrameTimingReport, MotionAuditGrade, MotionToken, SpringConfig, compute_momentum_target,
    compute_motion_score, compute_scale_corrected_radius, compute_scale_corrected_shadow,
    evaluate_frame_timings, evaluate_spring_at, map_scroll_range, simulate_spring,
};
pub use optical::{SurfaceVariant, apply_component_override, optical_surface};
pub use responsive::{
    Breakpoint, DEVICE_VIEWPORTS, DevicePlatform, DeviceViewportSpec, ResponsiveMetrics,
    ResponsiveValue, SafeAreaInsets, ViewportCategory, ViewportOrientation, responsive_stack,
    responsive_wrap_row,
};
pub use sensory::{
    HapticPattern, MicroAudioSpec, MicroSoundPreset, haptic_pulse_ms, synthesize_micro_sound,
};
pub use shader::{
    BlurHostContext, DEFAULT_MAX_SHADER_DIMENSION_PX, HARD_MAX_SHADER_DIMENSION_PX, MAX_SHADER_DPR,
    OpticalShaderKind, OpticalShaderRegistry, PointerCoalescer, ShaderBudget, ShaderUniforms,
    TelemetryRingBuffer,
};

#[cfg(test)]
mod tests {
    use super::*;
    use refractor_tokens::{ComponentStyleOverride, RgbColor, ThemeMaterial};

    #[test]
    fn base_props_and_theme_props_builders_work() {
        let base = BaseProps::new()
            .with_id("primary-cta")
            .with_aria_label("Start project")
            .with_disabled(false)
            .with_data_attr("size", "md")
            .with_style_override(ComponentStyleOverride {
                opacity: Some(0.95),
                ..ComponentStyleOverride::default()
            });
        assert_eq!(base.id.as_deref(), Some("primary-cta"));
        assert_eq!(base.aria_label.as_deref(), Some("Start project"));
        assert!(!base.disabled);
        assert_eq!(base.data_attrs.get("size").map(String::as_str), Some("md"));

        let tp = ThemeProps::new("primary-button").with_state("size", "md");
        assert_eq!(tp.class_name, "refractor-primary-button");
        assert_eq!(
            tp.state_attrs.get("data-size").map(String::as_str),
            Some("md")
        );
    }

    #[test]
    fn controllable_state_respects_controlled_and_uncontrolled_modes() {
        let mut unc = ControllableState::uncontrolled(false);
        assert!(!unc.is_controlled());
        assert!(!*unc.get());
        unc.set(true);
        assert!(*unc.get());

        let mut ctrl = ControllableState::controlled(42_u32);
        assert!(ctrl.is_controlled());
        ctrl.set(99);
        assert_eq!(*ctrl.get(), 42);
    }

    #[test]
    fn all_76_component_categories_have_non_empty_labels() {
        assert_eq!(ComponentCategory::ALL.len(), 76);
        for cat in ComponentCategory::ALL {
            assert_ne!(cat.label(), "");
        }
    }

    #[test]
    fn responsive_breakpoint_engine_covers_all_15_devices_and_adversarial_widths() {
        assert_eq!(DEVICE_VIEWPORTS.len(), 15);
        for vp in DEVICE_VIEWPORTS {
            let m = ResponsiveMetrics::from_width(
                vp.width_px,
                refractor_tokens::ThemeDensityMode::Comfortable,
            );
            assert!(m.columns >= 1 && m.columns <= 4);
            assert!(m.container_padding_px >= 8.0);
            if vp.width_px < 640.0 {
                assert!(m.stack_vertically);
                assert!(m.min_hit_target_px >= 44.0);
            }
        }
        let cols = ResponsiveValue::new(1_usize).md(2).lg(3).xl2(4);
        assert_eq!(cols.resolve_width(344.0), 1);
        assert_eq!(cols.resolve_width(820.0), 2);
        assert_eq!(cols.resolve_width(1280.0), 3);
        assert_eq!(cols.resolve_width(1920.0), 4);
        // Adversarial NaN / negative width falls back safely
        assert_eq!(Breakpoint::from_width(f32::NAN), Breakpoint::Lg);
        assert_eq!(Breakpoint::from_width(-50.0), Breakpoint::Xs);
    }

    #[test]
    fn motion_engine_handles_springs_scale_correction_and_adversarial_nan() {
        let curve = simulate_spring(MotionToken::Ui.spring(), 30);
        assert_eq!(curve.len(), 30);
        assert!(*curve.last().unwrap_or(&0.0) > 0.5);

        let reduced = evaluate_spring_at(
            SpringConfig::lively(),
            f32::NAN,
            refractor_tokens::ReducedMotionMode::Reduced,
        );
        assert!((reduced - 1.0).abs() < f32::EPSILON);

        let (rx, ry) = compute_scale_corrected_radius(16.0, 2.0, 0.5);
        assert!((rx - 8.0).abs() < 0.01);
        assert!((ry - 32.0).abs() < 0.01);

        let target = compute_momentum_target(50.0, 400.0, 0.85, 0.0, 100.0);
        assert!((0.0..=100.0).contains(&target));

        let report = evaluate_frame_timings(&[8.0, 12.0, 15.0, 16.0, f32::NAN]);
        assert_eq!(report.grade, MotionAuditGrade::A);
        assert_eq!(report.dropped_frames, 0);
    }

    #[test]
    fn material_gpu_a11y_and_sensory_primitives_behave_deterministically() {
        assert_eq!(
            resolve_adaptive_ink_mode(RgbColor::new(245, 248, 252)),
            AdaptiveInkMode::DarkInk
        );
        assert_eq!(
            resolve_adaptive_ink_mode(RgbColor::new(15, 23, 42)),
            AdaptiveInkMode::LightInk
        );

        let accents = extract_dominant_accents(&[231, 92, 36, 255, 56, 189, 248, 255]);
        assert!(accents.primary_saturation > 0.5);

        let mut guard = GpuPerformanceGuardrail::new(GpuCapabilityTier::FullShader);
        for _ in 0..5 {
            guard.record_frame(33.0);
        }
        assert_eq!(guard.tier, GpuCapabilityTier::BackdropOnly);
        assert!((snap_to_device_pixel(1.3, 2.0) - 1.5).abs() < 0.01);
        assert!((hairline_width_px(2.0) - 0.5).abs() < 0.01);

        let mut ann = LiveAnnouncer::new();
        ann.announce("Saved", LiveAnnouncerPoliteness::Polite);
        assert_eq!(ann.polite_message, "Saved");
        ann.announce("Saved", LiveAnnouncerPoliteness::Polite);
        assert_eq!(ann.polite_message, "Saved\u{200B}");
        assert_eq!(ann.sequence(LiveAnnouncerPoliteness::Polite), 2);

        let next = roving_next_enabled_index(
            0,
            &[false, true, false],
            KeyAction::ArrowDown,
            RovingOrientation::Vertical,
        );
        assert_eq!(next, 2);
        assert_eq!(
            roving_typeahead_index(&["Alpha", "Beta", "Gamma"], &[false, true, false], "g", 0),
            Some(2)
        );

        let audio = synthesize_micro_sound(MicroSoundPreset::GlassClick);
        assert!(audio.duration_ms > 0);
        assert_ne!(haptic_pulse_ms(HapticPattern::Success), &[] as &[u16]);
    }

    #[test]
    fn color_bridge_and_optical_surface_render_all_13_materials() {
        let hsla = rgb_to_hsla(RgbColor::new(231, 92, 36), 0.9);
        assert!((hsla.a - 0.9).abs() < 0.01);

        let fallback = hex_to_hsla("not-valid");
        assert!(fallback.a > 0.99);

        for material in ThemeMaterial::ALL {
            let mut theme = refractor_themes::alabaster_theme();
            theme.material = material;
            let _btn = optical_surface(&theme, SurfaceVariant::PrimaryButton);
            let _slab = optical_surface(&theme, SurfaceVariant::Slab);
            let _well = optical_surface(&theme, SurfaceVariant::Well);
            let _emerald = optical_surface(&theme, SurfaceVariant::Emerald);
            let ov = ComponentStyleOverride {
                background: Some("#111827".to_owned()),
                foreground: Some("#F8FAFC".to_owned()),
                border_color: Some("#38BDF8".to_owned()),
                border_radius_px: Some(12.0),
                padding_x_px: Some(16.0),
                padding_y_px: Some(8.0),
                opacity: Some(0.9),
            };
            let _applied =
                apply_component_override(optical_surface(&theme, SurfaceVariant::Crystal), &ov);
        }
    }

    #[test]
    fn fx_overlay_spec_clamps_opacity_and_respects_reduced_motion() {
        assert!((clamp_overlay_opacity(f32::NAN) - 0.0).abs() < f32::EPSILON);
        assert!((clamp_overlay_opacity(0.95) - MAX_OVERLAY_OPACITY).abs() < f32::EPSILON);

        let cyberpunk = refractor_themes::resolve_theme_by_id("cyberpunk");
        let full = FxOverlaySpec::from_theme(&cyberpunk, false);
        let reduced = FxOverlaySpec::from_theme(&cyberpunk, true);
        assert!(full.active);
        assert!(reduced.opacity <= full.opacity);

        let alabaster = refractor_themes::alabaster_theme();
        let none = FxOverlaySpec::from_theme(&alabaster, false);
        assert!(!none.active);
    }

    #[test]
    fn keyboard_ime_guard_roving_index_and_focus_ring_work() {
        assert!(!should_handle_key(
            KeyboardEvent::new(KeyAction::Enter).composing(true)
        ));
        assert!(!should_handle_key(
            KeyboardEvent::new(KeyAction::Escape).composing(true)
        ));
        assert!(!should_handle_key(
            KeyboardEvent::new(KeyAction::ArrowDown).disabled(true)
        ));
        assert!(should_handle_key(KeyboardEvent::new(KeyAction::Enter)));

        assert_eq!(roving_next_index(0, 4, KeyAction::ArrowDown), 1);
        assert_eq!(roving_next_index(0, 4, KeyAction::ArrowUp), 3);
        assert_eq!(roving_next_index(2, 4, KeyAction::Home), 0);
        assert_eq!(roving_next_index(1, 4, KeyAction::End), 3);
        assert_eq!(roving_next_index(0, 0, KeyAction::ArrowDown), 0);

        let theme = refractor_themes::alabaster_theme();
        assert!(FocusRingSpec::from_theme(&theme, true, true).visible);
        assert!(!FocusRingSpec::from_theme(&theme, true, false).visible);
        assert!(!FocusRingSpec::from_theme(&theme, false, true).visible);
    }

    #[test]
    fn task_and_subscription_builders_construct_cleanly() {
        let _t: Task<u32> = Task::batch([Task::none(), Task::done(1), Task::done(2)]);
        let _s: Subscription<u32> = Subscription::batch([
            Subscription::none(),
            Subscription::Tick {
                interval_ms: 16,
                on_tick: || 1,
            },
        ]);
    }
}
