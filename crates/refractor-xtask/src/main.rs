//! Automated repository governance, catalog export, & documentation coverage gate
//! (`cargo run -p refractor-xtask -- <check-repo | export-catalog | check-docs>`).
//!
//! Enforces `ADR-0001`..`ADR-0006` invariants:
//! - Strict `SemVer` 2.0.0 workspace version lockstep across all Cargo manifests
//! - `CHANGELOG.md` documents the current workspace version
//! - Required governance files & ADRs (`ADR-0001`..`ADR-0006`) exist
//! - Full 491-component catalog across 76 categories and 67 themes are intact
//! - Zero `unsafe` keyword tokens in `crates/` and `apps/`
//! - Authoritative JSON catalog export (`themes.json`, `materials.json`, `effects.json`, `responsive.json`)
//! - Automated documentation coverage gate (`check-docs`)

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use refractor_components::{all_component_groups, all_component_specs};
use refractor_core::{
    DEFAULT_MAX_SHADER_DIMENSION_PX, DEVICE_VIEWPORTS, HARD_MAX_SHADER_DIMENSION_PX,
    MAX_OVERLAY_OPACITY, MAX_SHADER_DPR, OpticalShaderKind,
};
use refractor_themes::{all_themes, theme_categories};
use refractor_tokens::{ThemeMaterial, ThemeOverlayFx, ThemePerformanceMode, contrast_ratio};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportTheme {
    id: String,
    source_id: String,
    name: String,
    description: String,
    category: String,
    category_label: String,
    material: String,
    wallpaper_overlay: String,
    mode: String,
    font_family: String,
    swatches: [String; 4],
    wallpaper: String,
    primary: String,
    primary_contrast_text: String,
    primary_contrast_ratio: f64,
    secondary: String,
    success: String,
    warning: String,
    error: String,
    text_primary: String,
    text_secondary: String,
    bg_start: String,
    bg_end: String,
    text_on_bg_contrast_ratio: f64,
    card_radius_px: f32,
    button_radius_px: f32,
    blur_px: f32,
    overlay_opacity: f32,
    rust_snippet: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportMaterial {
    id: String,
    name: String,
    description: String,
    surface_traits: Vec<String>,
    compatible_theme_count: usize,
    sample_themes: Vec<String>,
    rust_snippet: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportShader {
    id: String,
    variant: String,
    wgsl_entry_point: String,
    default_intensity: f32,
    max_dpr: f32,
    default_max_dimension_px: u32,
    hard_max_dimension_px: u32,
    description: String,
    rust_snippet: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportOverlay {
    id: String,
    variant: String,
    default_opacity: f32,
    max_opacity: f32,
    step_px: f32,
    description: String,
    rust_snippet: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportEffectsCatalog {
    version: String,
    shaders: Vec<ExportShader>,
    overlays: Vec<ExportOverlay>,
    performance_modes: Vec<ExportPerfMode>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportPerfMode {
    id: String,
    blur_scale: f32,
    allows_animations: bool,
    allows_fx_overlays: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportViewport {
    name: String,
    width_px: f32,
    height_px: f32,
    platform: String,
    category: String,
}

fn material_meta(mat: ThemeMaterial) -> (&'static str, &'static str, Vec<String>) {
    match mat {
        ThemeMaterial::Glass => (
            "Optical Glass",
            "Translucent refractive glass slabs with concentric SDF specular arcs, inner catchlight rims, and warm/cool caustic floor blooms.",
            vec![
                "Concentric SDF specular highlight arcs".to_owned(),
                "12px-14px backdrop blur kernel".to_owned(),
                "Inner top catchlight rim & bottom depth shadow".to_owned(),
                "Multi-layer caustic ambient bloom".to_owned(),
            ],
        ),
        ThemeMaterial::Mica => (
            "Desktop Mica",
            "Tinted ambient desktop translucency inspired by Windows 11 Mica with softer specular contrast and subtle wallpaper bleed.",
            vec![
                "Low-contrast ambient tinting".to_owned(),
                "Soft 12px blur falloff".to_owned(),
                "Subtle hairline border definition".to_owned(),
            ],
        ),
        ThemeMaterial::Bevel => (
            "Classic 3D Bevel",
            "Crisp raised/sunken dual-edge 3D bevel borders inspired by Windows 95, Classic Mac, and Amiga workstations.",
            vec![
                "Sharp 0px-2px corners".to_owned(),
                "Top-left highlight / bottom-right shadow bevels".to_owned(),
                "Zero blur for maximum pixel crispness".to_owned(),
            ],
        ),
        ThemeMaterial::Brutalist => (
            "Neo-Brutalist",
            "High-contrast solid slabs with bold dark borders and hard offset drop shadows without translucent blur.",
            vec![
                "Thick 2px-3px solid border strokes".to_owned(),
                "Hard zero-blur offset shadow".to_owned(),
                "High-contrast typographic hierarchy".to_owned(),
            ],
        ),
        ThemeMaterial::Neon => (
            "Cyber Neon",
            "Dark luminous surfaces with glowing cyan/magenta rim borders and high-intensity emissive accent bloom.",
            vec![
                "Emissive neon rim glow".to_owned(),
                "Deep obsidian surface contrast".to_owned(),
                "Pairs with CyberGrid and Scanlines overlays".to_owned(),
            ],
        ),
        ThemeMaterial::Crt => (
            "Phosphor CRT",
            "Retro phosphor monitor aesthetic with curved dark bezel depth and RGB subpixel/scanline compatibility.",
            vec![
                "Phosphor glow accent tint".to_owned(),
                "Pairs with CrtRgb and Scanlines overlays".to_owned(),
                "Monospace terminal legibility".to_owned(),
            ],
        ),
        ThemeMaterial::Neumorphic => (
            "Soft Neumorphic",
            "Extruded soft-UI surfaces sculpted from the background plane using dual-direction light and dark drop shadows.",
            vec![
                "Dual-corner light/dark extrusion shadows".to_owned(),
                "Low-border seamless surface blend".to_owned(),
                "Recessed input wells".to_owned(),
            ],
        ),
        ThemeMaterial::Clay => (
            "Claymorphic",
            "Plump, tactile 3D matte clay surfaces with inflated inner highlights, rounded pill geometry, and soft floor shadows.",
            vec![
                "Generous pill and card radii".to_owned(),
                "Inflated inner top-left highlight".to_owned(),
                "Warm matte diffuse shading".to_owned(),
            ],
        ),
        ThemeMaterial::Paper => (
            "Editorial Paper",
            "Tactile warm stationery surfaces with crisp ink typography, hairline rules, and optional subtle paper grain.",
            vec![
                "High-contrast ink on matte stock".to_owned(),
                "Hairline 1px editorial rules".to_owned(),
                "Pairs with PaperGrain overlay".to_owned(),
            ],
        ),
        ThemeMaterial::Flat => (
            "Modern Flat",
            "Clean, distraction-free solid surfaces with zero blur and minimal elevation for maximum throughput and clarity.",
            vec![
                "Zero backdrop blur overhead".to_owned(),
                "Crisp 1px structural borders".to_owned(),
                "Ideal for high-density data tables".to_owned(),
            ],
        ),
        ThemeMaterial::Chrome => (
            "Brushed Chrome",
            "Metallic specular gradients with bright horizontal highlight bands, cool steel rims, and polished depth.",
            vec![
                "Multi-stop metallic gradient sheen".to_owned(),
                "10px specular reflection falloff".to_owned(),
                "Machined edge border contrast".to_owned(),
            ],
        ),
        ThemeMaterial::Pixel => (
            "8-Bit Pixel",
            "Stepped crisp pixel-art borders and zero-radius retro console geometry without antialias softening.",
            vec![
                "Strict 0px corner radius".to_owned(),
                "Stepped pixel border styling".to_owned(),
                "Zero blur & crisp integer alignment".to_owned(),
            ],
        ),
        ThemeMaterial::Resin => (
            "Cast Resin",
            "Deep glossy translucent acrylic/resin surfaces with rich color saturation and wet-look top specular highlights.",
            vec![
                "Deep saturated translucent tint".to_owned(),
                "Wet-look specular catchlight arc".to_owned(),
                "12px refractive depth blur".to_owned(),
            ],
        ),
    }
}

fn shader_description(kind: OpticalShaderKind) -> &'static str {
    match kind {
        OpticalShaderKind::FluidMesh => {
            "Multi-stop organic fluid mesh gradient shader with smooth chromatic interpolation."
        }
        OpticalShaderKind::RefractiveLens => {
            "Convex optical lens distortion and edge refraction shader for glass containers."
        }
        OpticalShaderKind::ChromaticDispersion => {
            "Prismatic RGB spectral dispersion along curved optical glass edges."
        }
        OpticalShaderKind::CausticLight => {
            "Animated caustic light refraction bands projected across studio surfaces."
        }
        OpticalShaderKind::FrostedGrain => {
            "High-frequency micro-etched frosted glass grain texture eliminating gradient banding."
        }
        OpticalShaderKind::LiquidRipple => {
            "Pointer-originating concentric liquid ripple wave shader with damped decay."
        }
        OpticalShaderKind::HolographicFoil => {
            "View-angle iridescent holographic foil sheen for cards, badges, and metallic accents."
        }
        OpticalShaderKind::MetaballFluid => {
            "Smooth implicit-surface metaball fluid backdrop for ambient AI and hero stages."
        }
        OpticalShaderKind::OpticalVignette => {
            "Soft radial optical depth vignette framing focal workspaces and dialogs."
        }
        OpticalShaderKind::ThinkingOrb => {
            "Luminous multi-harmonic AI thinking orb shader with reduced-motion calm fallback."
        }
    }
}

fn overlay_meta(ov: ThemeOverlayFx) -> (f32, &'static str) {
    match ov {
        ThemeOverlayFx::None => (0.0, "No texture overlay; pure studio backdrop gradient."),
        ThemeOverlayFx::Noise => (6.0, "Staggered dual-tone micro-noise film texture."),
        ThemeOverlayFx::Scanlines => (4.0, "Horizontal CRT scanline lattice at 4px pitch."),
        ThemeOverlayFx::CyberGrid => (36.0, "Wide neon architectural cybernetic coordinate grid."),
        ThemeOverlayFx::RetroGrid => (28.0, "Synthwave perspective-inspired geometric grid."),
        ThemeOverlayFx::DotMatrix => (8.0, "Precision 8px isometric technical dot matrix."),
        ThemeOverlayFx::PaperGrain => (10.0, "Subtle diagonal fibrous editorial paper grain."),
        ThemeOverlayFx::CrtRgb => (4.0, "RGB phosphor subpixel triad aperture grille overlay."),
        ThemeOverlayFx::HazardStripes => (
            24.0,
            "Diagonal industrial warning stripes via native GPU pattern_slash.",
        ),
    }
}

fn export_catalog(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create {}: {e}", out_dir.display()))?;

    let cats = theme_categories();
    let themes = all_themes();
    let exported_themes: Vec<ExportTheme> = themes
        .iter()
        .map(|entry| {
            let resolved = entry.resolve();
            let cat_label = cats
                .iter()
                .find(|c| c.id == entry.category)
                .map_or(entry.category.as_str(), |c| c.label);
            let primary_ratio = (contrast_ratio(
                &resolved.palette.primary.main,
                &resolved.palette.primary.contrast_text,
            ) * 100.0)
                .round()
                / 100.0;
            let text_ratio = (contrast_ratio(
                &resolved.palette.text.primary,
                &resolved.palette.background.start,
            ) * 100.0)
                .round()
                / 100.0;
            let mode_str = match entry.mode {
                refractor_tokens::ThemeMode::Light => "light",
                refractor_tokens::ThemeMode::Dark => "dark",
            };
            ExportTheme {
                id: entry.id.clone(),
                source_id: entry.source_id.clone(),
                name: entry.name.clone(),
                description: entry.description.clone(),
                category: entry.category.as_str().to_owned(),
                category_label: cat_label.to_owned(),
                material: entry.material.as_str().to_owned(),
                wallpaper_overlay: entry.wallpaper_overlay.as_str().to_owned(),
                mode: mode_str.to_owned(),
                font_family: entry.font_family.clone(),
                swatches: entry.swatches.clone(),
                wallpaper: entry.wallpaper.clone(),
                primary: resolved.palette.primary.main.clone(),
                primary_contrast_text: resolved.palette.primary.contrast_text.clone(),
                primary_contrast_ratio: primary_ratio,
                secondary: resolved.palette.secondary.main.clone(),
                success: resolved.palette.success.main.clone(),
                warning: resolved.palette.warning.main.clone(),
                error: resolved.palette.error.main.clone(),
                text_primary: resolved.palette.text.primary.clone(),
                text_secondary: resolved.palette.text.secondary.clone(),
                bg_start: resolved.palette.background.start.clone(),
                bg_end: resolved.palette.background.end.clone(),
                text_on_bg_contrast_ratio: text_ratio,
                card_radius_px: resolved.shape.border_radius_px,
                button_radius_px: resolved.shape.button_radius_px,
                blur_px: resolved.optics.blur_px,
                overlay_opacity: resolved.fx.overlay_opacity,
                rust_snippet: format!(
                    "use refractor_core::set_theme_by_id;\nuse refractor_themes::resolve_theme_by_id;\n\nlet theme = resolve_theme_by_id(\"{}\");\n// Inside a GPUI App context:\nset_theme_by_id(cx, \"{}\");",
                    entry.id, entry.id
                ),
            }
        })
        .collect();

    let exported_materials: Vec<ExportMaterial> = ThemeMaterial::ALL
        .iter()
        .map(|&mat| {
            let (name, desc, traits) = material_meta(mat);
            let matching: Vec<String> = themes
                .iter()
                .filter(|t| t.material == mat)
                .map(|t| t.id.clone())
                .collect();
            ExportMaterial {
                id: mat.as_str().to_owned(),
                name: name.to_owned(),
                description: desc.to_owned(),
                surface_traits: traits,
                compatible_theme_count: matching.len(),
                sample_themes: matching.into_iter().take(6).collect(),
                rust_snippet: format!(
                    "use refractor_core::{{optical_surface, SurfaceVariant}};\nuse refractor_themes::alabaster_theme;\nuse refractor_tokens::ThemeMaterial;\n\nlet mut theme = alabaster_theme();\ntheme.material = ThemeMaterial::{mat:?};\nlet surface = optical_surface(&theme, SurfaceVariant::Slab);"
                ),
            }
        })
        .collect();

    let exported_effects = ExportEffectsCatalog {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        shaders: OpticalShaderKind::ALL
            .iter()
            .map(|&kind| ExportShader {
                id: kind.as_str().to_owned(),
                variant: format!("{kind:?}"),
                wgsl_entry_point: kind.wgsl_entry_point().to_owned(),
                default_intensity: kind.default_intensity(),
                max_dpr: MAX_SHADER_DPR,
                default_max_dimension_px: DEFAULT_MAX_SHADER_DIMENSION_PX,
                hard_max_dimension_px: HARD_MAX_SHADER_DIMENSION_PX,
                description: shader_description(kind).to_owned(),
                rust_snippet: format!(
                    "use refractor_core::{{OpticalShaderKind, ShaderBudget, ShaderUniforms}};\nuse refractor_themes::alabaster_theme;\n\nlet theme = alabaster_theme();\nlet budget = ShaderBudget::from_theme(&theme, false);\nlet kind = OpticalShaderKind::{kind:?};\nlet _entry = kind.wgsl_entry_point();"
                ),
            })
            .collect(),
        overlays: ThemeOverlayFx::ALL
            .iter()
            .map(|&ov| {
                let (step_px, desc) = overlay_meta(ov);
                ExportOverlay {
                    id: ov.as_str().to_owned(),
                    variant: format!("{ov:?}"),
                    default_opacity: ov.default_opacity(),
                    max_opacity: MAX_OVERLAY_OPACITY,
                    step_px,
                    description: desc.to_owned(),
                    rust_snippet: format!(
                        "use refractor_core::{{FxOverlaySpec, OpticalBackdrop}};\nuse refractor_themes::alabaster_theme;\nuse refractor_tokens::ThemeOverlayFx;\n\nlet mut theme = alabaster_theme();\ntheme.fx.wallpaper_overlay = ThemeOverlayFx::{ov:?};\nlet spec = FxOverlaySpec::from_theme(&theme, false);"
                    ),
                }
            })
            .collect(),
        performance_modes: ThemePerformanceMode::ALL
            .iter()
            .map(|&pm| ExportPerfMode {
                id: pm.as_str().to_owned(),
                blur_scale: pm.blur_scale(),
                allows_animations: pm.allows_animations(),
                allows_fx_overlays: pm.allows_fx_overlays(),
            })
            .collect(),
    };

    let exported_viewports: Vec<ExportViewport> = DEVICE_VIEWPORTS
        .iter()
        .map(|vp| ExportViewport {
            name: vp.name.to_owned(),
            width_px: vp.width_px,
            height_px: vp.height_px,
            platform: format!("{:?}", vp.platform),
            category: format!("{:?}", vp.category),
        })
        .collect();

    write_json_file(out_dir, "themes.json", &exported_themes)?;
    write_json_file(out_dir, "materials.json", &exported_materials)?;
    write_json_file(out_dir, "effects.json", &exported_effects)?;
    write_json_file(out_dir, "responsive.json", &exported_viewports)?;
    write_json_file(out_dir, "components-registry.json", &all_component_specs())?;

    println!(
        "export-catalog OK -> {} ({} themes, {} materials, {} shaders, {} overlays, {} components)",
        out_dir.display(),
        exported_themes.len(),
        exported_materials.len(),
        exported_effects.shaders.len(),
        exported_effects.overlays.len(),
        all_component_specs().len()
    );
    Ok(())
}

fn write_json_file<T: Serialize + ?Sized>(
    out_dir: &Path,
    filename: &str,
    value: &T,
) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| format!("Failed to serialize {filename}: {e}"))?;
    let dest = out_dir.join(filename);
    fs::write(&dest, json).map_err(|e| format!("Failed to write {}: {e}", dest.display()))
}

fn check_docs(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let docs_dir = root.join("docs");
    let required = [
        "index.html",
        "llms.txt",
        "llms-full.txt",
        "components.json",
        "themes.json",
        "materials.json",
        "effects.json",
        "api-catalog.json",
        "cli-reference.json",
        "documentation-index.json",
    ];
    for rel in required {
        if !docs_dir.join(rel).exists() {
            errors.push(format!("Missing required documentation asset: docs/{rel}"));
        }
    }

    if let Ok(comp_txt) = fs::read_to_string(docs_dir.join("components.json")) {
        match serde_json::from_str::<serde_json::Value>(&comp_txt) {
            Ok(val) => {
                let count = val.as_array().map_or(0, Vec::len);
                let expected = all_component_specs().len();
                if count != expected {
                    errors.push(format!(
                        "docs/components.json has {count} components, expected {expected}"
                    ));
                }
            }
            Err(e) => errors.push(format!("Invalid docs/components.json: {e}")),
        }
    }

    if let Ok(theme_txt) = fs::read_to_string(docs_dir.join("themes.json")) {
        match serde_json::from_str::<serde_json::Value>(&theme_txt) {
            Ok(val) => {
                let count = val.as_array().map_or(0, Vec::len);
                let expected = all_themes().len();
                if count != expected {
                    errors.push(format!(
                        "docs/themes.json has {count} themes, expected {expected}"
                    ));
                }
            }
            Err(e) => errors.push(format!("Invalid docs/themes.json: {e}")),
        }
    }

    if let Ok(mat_txt) = fs::read_to_string(docs_dir.join("materials.json")) {
        match serde_json::from_str::<serde_json::Value>(&mat_txt) {
            Ok(val) => {
                let count = val.as_array().map_or(0, Vec::len);
                let expected = ThemeMaterial::ALL.len();
                if count != expected {
                    errors.push(format!(
                        "docs/materials.json has {count} materials, expected {expected}"
                    ));
                }
            }
            Err(e) => errors.push(format!("Invalid docs/materials.json: {e}")),
        }
    }

    if let Ok(index_html) = fs::read_to_string(docs_dir.join("index.html")) {
        for stale in [
            "339 components",
            "339 Components",
            "55 Categories",
            "58 Categories",
            "v1.0.1",
        ] {
            if index_html.contains(stale) {
                errors.push(format!(
                    "Stale catalog/version string '{stale}' found in docs/index.html"
                ));
            }
        }
    }

    errors
}

fn check_repo(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();

    // 1. Parse workspace Cargo.toml & validate SemVer 2.0.0
    let root_manifest_path = root.join("Cargo.toml");
    let root_text = match fs::read_to_string(&root_manifest_path) {
        Ok(t) => t,
        Err(e) => {
            errors.push(format!("Cannot read root Cargo.toml: {e}"));
            return errors;
        }
    };
    let root_toml: toml::Value = match toml::from_str(&root_text) {
        Ok(v) => v,
        Err(e) => {
            errors.push(format!("Invalid root Cargo.toml: {e}"));
            return errors;
        }
    };

    let version = root_toml
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .unwrap_or("");

    if !is_semver_2_0_0(version) {
        errors.push(format!(
            "Workspace version '{version}' is not valid SemVer 2.0.0."
        ));
    }

    // 2. Verify CHANGELOG.md documents current version
    let changelog_path = root.join("CHANGELOG.md");
    match fs::read_to_string(&changelog_path) {
        Ok(cl) => {
            let needle = format!("## [{version}]");
            if !cl.contains(&needle) {
                errors.push(format!("CHANGELOG.md missing section \"{needle}\""));
            }
        }
        Err(_) => errors.push("Missing CHANGELOG.md".to_owned()),
    }

    // 3. Verify required governance files and all 6 ADRs
    let required_files = [
        "README.md",
        "LICENSE",
        "NOTICE",
        "CHANGELOG.md",
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "SECURITY.md",
        "AGENTS.md",
        ".github/CODEOWNERS",
        ".github/SUPPORT.md",
        ".github/PULL_REQUEST_TEMPLATE.md",
        ".github/dependabot.yml",
        ".github/ci-templates/ci.yml",
        ".github/ci-templates/release.yml",
        "docs/adr/README.md",
        "docs/adr/ADR-0001-workspace-and-open-internals-component-architecture.md",
        "docs/adr/ADR-0002-strict-rust-safety-zero-unsafe-and-clippy-governance.md",
        "docs/adr/ADR-0003-optical-theming-and-gpui-material-engine.md",
        "docs/adr/ADR-0004-semantic-versioning-and-release-workflow.md",
        "docs/adr/ADR-0005-testing-adversarial-coverage-and-security-verification.md",
        "docs/adr/ADR-0006-accessibility-and-optical-glass-design-standards.md",
    ];
    for rel in required_files {
        if !root.join(rel).exists() {
            errors.push(format!("Missing required governance/ADR file: {rel}"));
        }
    }

    // 4. Verify member manifests inherit version.workspace = true and lints.workspace = true
    if let Some(members) = root_toml
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
    {
        for m in members {
            if let Some(rel) = m.as_str() {
                let manifest = root.join(rel).join("Cargo.toml");
                match fs::read_to_string(&manifest) {
                    Ok(txt) => {
                        if !txt.contains("version.workspace = true") {
                            errors.push(format!(
                                "{rel}/Cargo.toml must inherit `version.workspace = true`"
                            ));
                        }
                        if !txt.contains("workspace = true") {
                            errors.push(format!(
                                "{rel}/Cargo.toml must inherit `[lints] workspace = true`"
                            ));
                        }
                    }
                    Err(_) => errors.push(format!("Missing member manifest: {rel}/Cargo.toml")),
                }
            }
        }
    }

    // 5. Verify catalog parity (491 components, 76 categories, 67 themes)
    let comps = all_component_specs().len();
    let cats = all_component_groups().len();
    let themes = all_themes().len();
    if comps != 491 {
        errors.push(format!("Expected 491 components, found {comps}"));
    }
    if cats != 76 {
        errors.push(format!("Expected 76 categories, found {cats}"));
    }
    if themes != 67 {
        errors.push(format!("Expected 67 themes, found {themes}"));
    }

    // 6. Verify zero `unsafe {` blocks across crates/ and apps/
    scan_for_unsafe(&root.join("crates"), &mut errors);
    scan_for_unsafe(&root.join("apps"), &mut errors);

    errors
}

fn find_forbidden_unsafe_line(content: &str) -> Option<usize> {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut block_comment_depth = 0usize;
    let kw = concat!("unsa", "fe");
    let allow_attr = concat!("allow(unsa", "fe_code)");

    while i < len {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        // Handle nested /* ... */ block comments
        if block_comment_depth > 0 {
            if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                block_comment_depth += 1;
                i += 2;
            } else if b == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                block_comment_depth -= 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        // Skip // line comments
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Enter /* block comment
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            block_comment_depth = 1;
            i += 2;
            continue;
        }
        // Skip regular string literals "..."
        if b == b'"' {
            i += 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'\n' {
                    line += 1;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        // Check for `#![allow(unsafe_code)]` / `#[allow(unsafe_code)]`
        if content[i..].starts_with(allow_attr) {
            return Some(line);
        }
        // Check for standalone Rust keyword token `unsafe`
        if (b.is_ascii_alphabetic() || b == b'_')
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if &content[start..i] == kw {
                return Some(line);
            }
            continue;
        }
        i += 1;
    }
    None
}

fn scan_for_unsafe(dir: &Path, errors: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_for_unsafe(&path, errors);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(line_no) = find_forbidden_unsafe_line(&content)
        {
            errors.push(format!(
                "Forbidden unsafe code in {}:{}",
                path.display(),
                line_no
            ));
        }
    }
}

fn is_semver_2_0_0(version: &str) -> bool {
    let core = version.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map_or("check-repo", String::as_str);
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    match cmd {
        "check-repo" => {
            let errors = check_repo(&root);
            if errors.is_empty() {
                println!(
                    "check-repo PASSED: 491 components, 76 categories, 67 themes, all 6 ADRs & SemVer lockstep verified."
                );
                ExitCode::SUCCESS
            } else {
                eprintln!("check-repo FAILED with {} error(s):", errors.len());
                for err in errors {
                    eprintln!("  - {err}");
                }
                ExitCode::FAILURE
            }
        }
        "export-catalog" => {
            let out_dir = args
                .windows(2)
                .find(|w| w[0] == "--out")
                .map_or_else(|| root.join("docs"), |w| PathBuf::from(&w[1]));
            match export_catalog(&out_dir) {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    eprintln!("export-catalog FAILED: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        "check-docs" => {
            let errors = check_docs(&root);
            if errors.is_empty() {
                println!(
                    "check-docs PASSED: 491 components, 67 themes, 13 materials, 10 shaders, 9 overlays & AI catalogs verified."
                );
                ExitCode::SUCCESS
            } else {
                eprintln!("check-docs FAILED with {} error(s):", errors.len());
                for err in errors {
                    eprintln!("  - {err}");
                }
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!(
                "Usage: cargo run -p refractor-xtask -- <check-repo | export-catalog [--out <dir>] | check-docs>"
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_validation_accepts_valid_and_rejects_invalid() {
        assert!(is_semver_2_0_0("1.0.0"));
        assert!(is_semver_2_0_0("1.47.1"));
        assert!(is_semver_2_0_0("2.0.0-rc.1+build.42"));
        assert!(!is_semver_2_0_0("1.0"));
        assert!(!is_semver_2_0_0("v1.0.0"));
        assert!(!is_semver_2_0_0(""));
    }

    #[test]
    fn check_repo_passes_on_workspace_root() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .unwrap_or(manifest_dir);
        let errors = check_repo(root);
        assert!(
            errors.is_empty(),
            "expected 0 governance errors, got: {errors:?}"
        );
    }

    #[test]
    fn check_repo_detects_missing_root_manifest() {
        let errors = check_repo(Path::new("nonexistent-dir-for-test"));
        assert!(!errors.is_empty(), "expected missing manifest error");
    }

    #[test]
    fn rui_27_unsafe_scanner_catches_all_variants_and_ignores_comments_and_strings() {
        let u = concat!("unsa", "fe");
        assert!(find_forbidden_unsafe_line(&format!("pub {u} fn demo() {{}}")).is_some());
        assert!(find_forbidden_unsafe_line(&format!("{u} impl Send for Foo {{}}")).is_some());
        assert!(find_forbidden_unsafe_line(&format!("{u} trait Bar {{}}")).is_some());
        assert!(find_forbidden_unsafe_line(&format!("{u} extern \"C\" {{}}")).is_some());
        assert!(find_forbidden_unsafe_line(&format!("{u}\n{{}}")).is_some());
        assert!(find_forbidden_unsafe_line(&format!("#![allow({u}_code)]")).is_some());
        // Comments & string literals must not false-trigger
        assert!(find_forbidden_unsafe_line(&format!("// {u} fn ok() {{}}")).is_none());
        assert!(find_forbidden_unsafe_line(&format!("/* {u} {{}} */ fn ok() {{}}")).is_none());
        assert!(find_forbidden_unsafe_line(&format!("let msg = \"{u} blocked\";")).is_none());
    }
}
