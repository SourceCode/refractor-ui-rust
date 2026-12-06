# Changelog

All notable changes to **Refractor UI for Rust** (`refractor-ui-rust`) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.3.1] - 2026-12-06

### Security
- **HTML & URL Sanitizer Hardening (`RUI-25`, `CWE-79` / `CWE-116` / `CWE-601`, `refractor-security`):**
  - Blocked WHATWG backslash protocol-relative URLs (`/\...`, `\/...`) and Unicode bidirectional override controls in `sanitize_url`.
  - Replaced substring `find('>')` and quote-blind `extract_html_attr` in `sanitize_html` with a sequential quote-aware HTML tag/attribute tokenizer so quoted `href=`/`src=` substrings inside unrelated attributes cannot override or synthesize anchor/image targets.
  - Added balanced dangerous-block subtree skipping (`skip_balanced_dangerous_subtree`) with fail-closed truncation on unclosed or malformed `<script>`, `<svg>`, `<iframe>`, and other `DANGEROUS_BLOCK_TAGS`.
- **CLI Swizzle Workspace Confinement & Non-Clobbering Writes (`RUI-26`, `CWE-22` / `CWE-73` / `CWE-59`, `refractor-security` & `refractor-cli`):**
  - Hardened `validate_swizzle_target` to whitelist only `Component::Normal` and `Component::CurDir`, explicitly rejecting absolute paths (`/etc/...`), Windows drive letters (`C:\...`), UNC shares (`\\host\share`), control characters, and Windows reserved device names (`CON`, `NUL`, etc.).
  - Hardened `refractor swizzle` to reject symlinked output directories escaping the canonical workspace root and refuse overwriting existing files unless `--force` is explicitly provided.
- **Active SHA-Pinned CI Workflows & Token-Aware `scan_for_unsafe` (`RUI-27`, `CWE-693` / `CWE-829` / `CWE-250`, `.github/workflows/` & `refractor-xtask`):**
  - Activated `.github/workflows/ci.yml` and `.github/workflows/release.yml` with explicit least-privilege `permissions: { contents: read }`, immutable 40-character commit-SHA pinned actions (`actions/checkout`, `dtolnay/rust-toolchain`), `check-docs`, and `cargo doc` gates.
  - Upgraded `scan_for_unsafe` in `refractor-xtask` to a comment/string-aware Rust token scanner detecting `pub unsafe fn`, `unsafe impl`, `unsafe trait`, `unsafe extern`, multiline `unsafe\n{`, and `allow(unsafe_code)`.
- **Complete OWASP CSV Formula Neutralization (`RUI-28`, `CWE-1236`, `refractor-security`):**
  - Hardened `sanitize_csv_cell` to trim all ASCII/Unicode whitespace and control characters (including `\n`, `\x0B`, `\x0C`) before checking `['=', '+', '-', '@', '|']` and neutralize raw leading `\t`, `\r`, `\n`, and `|`.
- **Canonical Realpath Static Server Containment (`RUI-29`, `CWE-22`, `qa/scripts/qa_docs_playwright.mjs`):**
  - Replaced `startsWith(DOCS_DIR)` with safe `decodeURIComponent`, `fs.realpathSync`, and `path.relative` containment checks eliminating sibling-directory prefix collisions and symlink escapes.

## [1.3.0] - 2026-12-06

### Added
- **First-Class Responsive UI Engine (`refractor-core::responsive`):**
  - Added mobile-first cascading `Breakpoint` (`Xs` `< 640px`, `Sm` `>= 640px`, `Md` `>= 768px`, `Lg` `>= 1024px`, `Xl` `>= 1280px`, `Xl2` `>= 1536px`) with live `Breakpoint::from_window(window)` inspection and `ResponsiveValue<T>`.
  - Added the authoritative 15-device `DEVICE_VIEWPORTS` matrix (`344px` Samsung Galaxy Z Fold7 Cover through `1920px` Desktop Ultrawide), `ResponsiveMetrics`, `SafeAreaInsets`, WCAG `>= 44px` mobile touch-target enforcement, and GPUI layout helpers (`responsive_stack`, `responsive_wrap_row`).
- **1:1 Parity with `refractor-ui` v1.56.0–v1.63.0 (491 Components Across 76 Categories):**
  - **IDE Property Sheets, Type Editors, Visual Form Designers & Debugging Suite (`suites::ide_property_designers`, 23 components):** `TabbedPropertySheet`, `CategoryTreePropertyDialog`, `ConfigurationScopeBar`, `GroupBoxFrame`, `ConfigurationWizard`, `ObjectPropertyGrid`, `EllipsisSubDialogCell`, `BitmaskFlagsChecklist`, `CollectionItemEditor`, `ParameterSignatureBuilder`, `ValueOverrideIndicator`, `ComponentToolboxPalette`, `VisualDesignSurface`, `ComponentTrayShelf`, `TabOrderOverlay`, `AnchorDockSelector`, `EventSignalBindingGrid`, `CompilerFlagMatrix`, `EnvironmentPathEditor`, `WatchLocalsInspector`, `CallStackThreadSwitcher`, `ProblemsDiagnosticsList`, and `ObjectBrowserExplorer`.
  - **Observability, Log Management, APM & Incident Ops Suite (`suites::observability_apm_ops`, 25 components):** `HostContainerHexMap`, `GlobalTimeframePicker`, `TemplateVariableBar`, `QueryThresholdKpiTile`, `RankedBreakdownList`, `PeriodChangeWidget`, `MetricTagQueryBuilder`, `LogExplorerLiveTail`, `LogPatternClusterer`, `EventDeploymentOverlay`, `LogContextDrawer`, `FacetTagSidebar`, `ServiceRedMetricsCard`, `TraceWaterfallInspector`, `ContinuousProfilerView`, `ErrorTrackingGrouper`, `ServiceDependencyMap`, `SloErrorBudgetTracker`, `MonitorStatusMatrix`, `HeartbeatCheckTile`, `SyntheticStepViewer`, `IncidentResponderRail`, `InvestigationNotebook`, `SynchronizedCrosshairBar`, and `CollapsibleWidgetGroup`.
  - **Visual Page Builder, Site Styles/SEO & Infinite Canvas/Multiplayer Suite (`suites::page_builder_canvas`, 51 components):** `FluidGridSnapCanvas`, `SectionWrapperActionBar`, `InsertionDropIndicator`, `FloatingBlockToolbar`, `BoxModelSpacingEditor`, `ImageFocalPointPicker`, `BreakpointViewportSwitcher`, `SectionBlockOutlineTree`, `SectionTemplateCatalog`, `BlockPickerPopover`, `SitePageTreeManager`, `DynamicCollectionBinder`, `SyncedSectionManager`, `ColorThemePaletteMatrix`, `TypographyPairingPicker`, `GlobalButtonStyleCustomizer`, `SectionBackgroundInspector`, `SectionShapeDividerPicker`, `CustomCodeInjectionDrawer`, `PublishScheduleStatusBar`, `SeoOgCardPreviewer`, `MediaAssetLibraryDrawer`, `UrlRedirectMappingTable`, `A11yContrastAuditPanel`, `CanvasMinimapNavigator`, `CanvasZoomFitHud`, `SelectPanModeSwitcher`, `FrameOutlineDrawer`, `CanvasGridSnapPopover`, `DeepLinkFocusHalo`, `FloatingCreationDock`, `StickyNoteBulkCreator`, `SmartConnectorAnchors`, `ArtboardFrameContainer`, `FreehandSmartDrawBar`, `MindMapBranchNode`, `SpatialCardEmbed`, `AutoTidyGridHandles`, `DynamicAlignmentGuides`, `AffinityClusterAction`, `TwoTierObjectLock`, `ObjectTypeTransformer`, `LaserPointerTrail`, `MultiplayerCursorChat`, `FollowMeBroadcastControl`, `SharedWorkshopTimer`, `DotVotingSessionBar`, `BlindBrainstormToggle`, `SpatialPresentationPlayer`, `SpatialCommentPinFilter`, and `StampReactionEmoteWheel`.
  - **Creative Toolbars, Color Grading, Vector/Masking, Diagramming & Frame Animation Studio (`suites::creative_studio_animation`, 33 components):** `ToolOptionsBar`, `ContextualTaskBar`, `ObjectFormattingBar`, `WorkspaceLayoutSwitcher`, `QuickActionsMacroBar`, `HueSaturationRangePanel`, `LevelsBlackWhiteSlider`, `ColorBalanceSplitToning`, `VibranceExposureStrip`, `SelectiveColorChannelMixer`, `ForegroundBackgroundColorWell`, `ColorHarmonySpectrumWheel`, `LutColorPresetBrowser`, `SelectionModeBooleanBar`, `SelectMaskEdgeRefinement`, `VectorPathAnchorBar`, `PathfinderShapeBooleanBar`, `StrokeDashEndpointConfigurator`, `FreeTransformWarpGridBar`, `LayerStylesFxStack`, `ShapeLibraryStencilManager`, `SwimlanePoolConfigurator`, `ConditionalFormattingRuleBuilder`, `DataLinkingFieldsInspector`, `LineRoutingJumpStyleBar`, `HotspotStateLayerManager`, `FrameAnimationStrip`, `OnionSkinningGhostControl`, `FrameTweeningGenerator`, `LoopFrameDisposalBar`, `SpriteSheetPreviewer`, `HistoryStatesSnapshotScrubber`, and `ActionsMacroRecorderPanel`.

### Changed
- **Responsive & Alignment Polish (`v1.55.2`, `v1.62.1`, `v1.62.2` parity):** Added `min_w_0` overflow guards to `TextInput`, `DropdownSelect`, `ModalDialog`, and `WindowSplitter`; enabled mobile vertical stacking on `WindowSplitter` and `Stepper`, responsive wrapping on `PrismTabs` and `Breadcrumbs`, and `max_w(440px)` fluid sizing on `ModalDialog`.
- **Synchronized Catalog, CLI & Governance:** Upgraded `catalog_491.json`, `ComponentCategory::ALL` (76 categories), `refractor-cli`, `refractor-xtask`, and `AGENTS.md` to 491 components across 76 categories and 67 themes.

## [1.2.0] - 2026-11-27

### Added
- **1:1 Parity with `refractor-ui` v1.53.0–v1.55.1 (359 Components Across 61 Categories):**
  - **Motion, Gestures & Scroll Suite (`suites::motion_gestures_scroll`, 7 components):** `AnimatePresence`, `GestureSurface`, `LayoutMotionBox`, `MagneticCursor`, `ScrollLinkedStage`, `SharedElementTransition`, and `SpatialDepthDeck`.
  - **Animated Media & Motion Tooling Suite (`suites::animated_media_tooling`, 6 components):** `AnimateNumber`, `MorphingMediaGallery`, `MotionPerformanceDoctor`, `MotionStudio`, `SplitTextReveal`, and `SvgPathAnimator`.
  - **Optical Material, A11y & Composition Suite (`suites::optical_material_a11y_dx`, 7 components):** `AdaptiveContrastGlass`, `AmbientAccentExtractor`, `FocusPrismaticRing`, `LiveAnnouncerRegion`, `OpticalCard`, `OpticalMaterialSurface`, and `Slot`.
- **Core Motion Engine (`refractor-core::motion`):** Added `SpringConfig`, semantic `MotionToken` (`snap`/`ui`/`gentle`/`lively`/`ambient`), `simulate_spring`, `evaluate_spring_at` (with `ReducedMotionMode::Calm` support), `compute_scale_corrected_radius`, `compute_scale_corrected_shadow`, `compute_momentum_target`, `map_scroll_range`, and `evaluate_frame_timings` / `compute_motion_score` compositor profiler.
- **Optical Material, Density, A11y & GPU Guardrails (`refractor-tokens`, `refractor-core::material_gpu`, `refractor-core::interaction`):** Added `OpticalMaterialTier` (`Wafer`/`Lens`/`Prism`), `ThemeDensityMode` (`Compact`/`Comfortable`/`Touch`), `A11yPreferences`, `resolve_adaptive_ink_mode` (WCAG 2.1 luminance polarity), `extract_dominant_accents`, `GpuPerformanceGuardrail`, `snap_to_device_pixel`/`hairline_width_px`, `LiveAnnouncer` (polite/assertive channels with duplicate nudging), orientation-aware `roving_next_enabled_index` + `roving_typeahead_index`, and headless disclosure/tabs state primitives.
- **Sensory & Tactile Feedback (`refractor-core::sensory`):** Added zero-asset procedural `MicroSoundPreset` / `synthesize_micro_sound` and `HapticPattern` / `haptic_pulse_ms`.

### Changed
- **`DropdownSelect` Optional C-Ring Loader (`v1.55.1` parity):** Removed the permanently rendered 3/4 optical C-ring indicator from default `DropdownSelect` triggers and made it opt-in via `.loading(true)` (default `false`).
- **Synchronized Catalog, CLI & Governance:** Upgraded `catalog_359.json`, `ComponentCategory::ALL` (61 categories), `refractor-cli`, `refractor-xtask`, and `AGENTS.md` to 359 components across 61 categories and 67 themes.

## [1.1.0] - 2026-11-26

### Added
- **1:1 Parity with `refractor-ui` v1.48.0–v1.52.0 (339 Components Across 58 Categories):**
  - **Dynamic Gradient & AI-Glow FX Suite (`suites::gradient_ai_glow_fx`, 8 components):** `PrismaticCursorHalo`, `AiFocusRing`, `FluidMeshCanvas`, `GradientTextSelection`, `AmbientAuraBleed`, `ReactiveInputShimmer`, `IridescentRimSurface`, and `StatefulEnergyRibbon`.
  - **Shader & Optical FX Suite (`suites::shader_optical_fx`, 8 components):** `RefractiveLensContainer`, `ChromaticDispersionEdge`, `CausticLightLayer`, `FrostedGrainOverlay`, `LiquidRippleTrigger`, `HolographicFoilSheen`, `MetaballFluidBackdrop`, and `OpticalDepthVignette`.
  - **Loaders, Skeletons & Data Transitions Suite (`suites::loaders_skeletons_transitions`, 9 components):** `RefractiveSkeleton`, `OrbitalRingSpinner`, `AiThinkingOrb`, `SegmentedGlassProgress`, `StreamingTokenReveal`, `DataGridRowShimmer`, `AcousticActivityBar`, `PipelinePulseLoader`, and `ScanlineRadarSweep`.
- **Optical Shader & High-Performance Frame Engine (`refractor-core::shader`):**
  - Added `OpticalShaderKind` (all 10 shader presets with native WGSL entry-point metadata), `ShaderBudget` (DPR cap `<= 1.5`, dimension clamping `<= 768px`, offscreen/window/reduced-motion/performance-mode guards), `ShaderUniforms`, leak-free `OpticalShaderRegistry`, 60fps `PointerCoalescer`, bounded `TelemetryRingBuffer<T, N>`, and `BlurHostContext` nested blur-elision helper.
- **Three-Tier GPU Performance Profiles & Zero-Allocation Hot Paths (`refractor-tokens`, `refractor-themes`, `refractor-components`):**
  - Added `ThemePerformanceMode` (`Balanced`, `High`, `Max`) integrated into `ThemeOptics`, `optical_surface`, `FxOverlaySpec`, and `ShaderBudget`.
  - Added precomputed 256-entry `SRGB_LINEAR_LUT` in `refractor-tokens::color_math` eliminating hot-path `powf(2.4)` calls.
  - Added O(1) `HashMap` lookup indices, pre-resolved theme caching (`RESOLVED_CACHE`), and precomputed lowercased search corpora (`search_themes`, `search_components`) in `refractor-themes` and `refractor-components::registry`.
- **Visual Parity Harness & Expanded Adversarial/Performance Test Suite:**
  - Added `apps/workbench/examples/parity_harness.rs` and expanded `crates/refractor-components/tests/app_validation.rs` with positive, negative, adversarial (`NaN`/`Infinity`/bounds), 10/10 shader disposal, 200x high-frequency pointer coalescing, and 10,000x sRGB LUT throughput benchmarks.

### Changed
- **GPU Blur Kernel Optimization & Optical Surface Fidelity (`refractor-tokens`, `refractor-themes`, `refractor-core`):** Lowered default optical blur radii (`18px -> 12px` glass/mica/resin, `14px -> 10px` chrome, `22px -> 14px` slabs) and refined concentric SDF optical surfaces and flagship component styling (`buttons`, `inputs`, `display`, `feedback`, `navigation`, `suites`).
- **Synchronized Tooling, Apps & Documentation:** Updated `refractor-cli`, `refractor-xtask`, `apps/workbench`, `apps/studio-showcase`, `README.md`, `AGENTS.md`, and `docs/index.html` to 339 components across 58 categories and 67 themes.

## [1.0.1] - 2026-11-24

### Changed
- **Theme Catalog Maintenance (`refractor-themes`):** Curated the shipped multi-material theme catalog to 62 themes (67 total multi-material themes including the 5 Optical Glass presets) and synchronized catalog counts across CLI, governance checks, desktop apps, and documentation.

## [1.0.0] - 2026-11-22

### Added
- **Refractor Optical Glass UI Framework for Rust (`v1.0.0` Public Release):** Native GPU-accelerated Rust port of the Refractor Optical Glass UI Kit (`glass-ui-v1`) built on **Zed GPUI** (`gpui 0.2.2`) with **Iced-inspired** declarative application ergonomics (`RefractorApp`, `Task`, `Subscription`).
- **Concentric GPU SDF Optical Surface Engine (`refractor-core`):** Hardware-accelerated `gpui::linear_gradient` fills, runtime-exact concentric SDF specular highlight arcs and inner catchlight rims (`gpui::quad`), bottom depth rims, recessed input wells, 3D Win95/Amiga bevels, dual-corner neumorphic extrusions, clay/resin/neon/crt/chrome/pixel physics across all **13 material archetypes**, and multi-layer caustic floor blooms.
- **Studio Stage Backdrop & 9 GPU FX Overlays (`refractor-core`):** Added `OpticalBackdrop` (148deg studio wallpaper gradient + skylight wash + ambient warm/cool caustic light pools) and upgraded `FxOverlay` with native GPU `pattern_slash` (`HazardStripes`, `PaperGrain`), RGB subpixel `CrtRgb`, `Scanlines`, `CyberGrid`, `RetroGrid`, `DotMatrix`, and staggered dual-tone `Noise`.
- **314 Components Across 55 Categories (`refractor-components`):** Native GPUI `RenderOnce` implementations across 7 bespoke domain suites, including:
  - Horizontal desktop menu bar primitives (`MenuBarTrigger`, `MenuDropdownItem`).
  - Configurable `WindowTitlebar` with `WindowChromeStyle` (`None`, `Windows`, `MacTrafficLights`) and `.icon()` optical app badge.
  - Tactile `PrimaryButton`/`SecondaryButton` hover/luminance feedback, `RangeSlider` with 3D porcelain thumb, and semantic `BadgeStatus` tones.
- **68 Multi-Material Themes (`refractor-themes` & `refractor-tokens`):** 5 Optical Glass presets + 63 multi-material themes across 9 collections, WCAG 2.2 AA single-hex derivation (`create_prism_theme`), and cascading `define_theme`.
- **Defense-in-Depth Security (`refractor-security`):** Zero-dependency URL, HTML, OWASP CSV formula neutralization, NaN/Infinity clamping, prototype-key, ReDoS-safe literal highlight, and swizzle path-traversal guards.
- **3 Native GPUI Desktop Applications:**
  - `apps/task-manager`: Interactive Optical Glass Task Manager featuring a horizontal top menu bar (`File`, `Edit`, `View`, `Theme`, `Help`), live **Visual FX & Aesthetic Studio** controls, OWASP-safe CSV export, and embedded multi-resolution Windows `app.ico` (Resource ID `1` via `build.rs`).
  - `apps/workbench`: Interactive Desktop Optical Workbench & 68-Theme Studio.
  - `apps/studio-showcase`: Multi-suite desktop application rendering all 7 bespoke component domain suites.
- **Tooling, Documentation & GitHub Pages Site:**
  - `refractor-cli` (`component`, `docs`, `theme`, `swizzle`, `check`) and `refractor-xtask` (`check-repo`).
  - Live interactive GitHub Pages documentation site at `docs/index.html` (`https://sourcecode.github.io/refractor-ui-rust/`).
  - Authoritative Architecture Decision Records (`docs/adr/ADR-0001` through `ADR-0006`).
