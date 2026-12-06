# Visual Effects & Shaders Scorecard (10 Shaders + 9 Overlays)

| Type | ID | Rust Enum | Detail | Guardrails | Score |
|---|---|---|---|---|---|
| Shader | `fluid-mesh` | `OpticalShaderKind::FluidMesh` | `fs_fluid_mesh` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `refractive-lens` | `OpticalShaderKind::RefractiveLens` | `fs_refractive_lens` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `chromatic-dispersion` | `OpticalShaderKind::ChromaticDispersion` | `fs_chromatic_dispersion` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `caustic-light` | `OpticalShaderKind::CausticLight` | `fs_caustic_light` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `frosted-grain` | `OpticalShaderKind::FrostedGrain` | `fs_frosted_grain` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `liquid-ripple` | `OpticalShaderKind::LiquidRipple` | `fs_liquid_ripple` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `holographic-foil` | `OpticalShaderKind::HolographicFoil` | `fs_holographic_foil` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `metaball-fluid` | `OpticalShaderKind::MetaballFluid` | `fs_metaball_fluid` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `optical-vignette` | `OpticalShaderKind::OpticalVignette` | `fs_optical_vignette` | DPR <= 1.5, <= 768px | 9.7/10 |
| Shader | `thinking-orb` | `OpticalShaderKind::ThinkingOrb` | `fs_thinking_orb` | DPR <= 1.5, <= 768px | 9.7/10 |
| Overlay | `none` | `ThemeOverlayFx::None` | pitch `0.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `noise` | `ThemeOverlayFx::Noise` | pitch `6.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `scanlines` | `ThemeOverlayFx::Scanlines` | pitch `4.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `cyber-grid` | `ThemeOverlayFx::CyberGrid` | pitch `36.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `retro-grid` | `ThemeOverlayFx::RetroGrid` | pitch `28.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `dot-matrix` | `ThemeOverlayFx::DotMatrix` | pitch `8.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `paper-grain` | `ThemeOverlayFx::PaperGrain` | pitch `10.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `crt-rgb` | `ThemeOverlayFx::CrtRgb` | pitch `4.0px` | opacity <= 0.4 | 9.7/10 |
| Overlay | `hazard-stripes` | `ThemeOverlayFx::HazardStripes` | pitch `24.0px` | opacity <= 0.4 | 9.7/10 |
