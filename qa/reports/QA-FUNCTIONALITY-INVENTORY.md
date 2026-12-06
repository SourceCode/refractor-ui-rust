# Framework Functionality Inventory — v1.3.0

## Workspace Crates (7 Crates)
| Crate | Responsibility | Structs | Enums | Traits | Functions |
|---|---|---|---|---|---|
| `refractor-security` | Defense-in-depth sanitization, URL/HTML/CSV/NaN/path-traversal guards (zero dependencies). | 1 | 1 | 0 | 9 |
| `refractor-tokens` | Pure Rust color math, WCAG 2.2 AA contrast derivation, PrismTheme, 13 materials, 9 overlays. | 23 | 11 | 0 | 18 |
| `refractor-themes` | 67 shipped multi-material & optical glass themes across 9 collections. | 2 | 0 | 0 | 12 |
| `refractor-core` | GPUI ThemeGlobal, concentric SDF optical_surface, OpticalBackdrop, FxOverlay, OpticalShaderKind, Responsive Engine, Motion Engine, RefractorApp. | 33 | 18 | 1 | 33 |
| `refractor-components` | 491 native GPUI RenderOnce components across 76 categories and 17 bespoke suites. | 100 | 23 | 0 | 5 |
| `refractor-cli` | Agent-ready CLI for component discovery, theme inspection, docs, swizzling, and validation. | 0 | 0 | 0 | 0 |
| `refractor-xtask` | Repository governance, ADR enforcement, SemVer lockstep, catalog export, and documentation coverage gate. | 0 | 0 | 0 | 0 |

## CLI & Governance Commands
- `refractor` (`refractor-cli`): 8 documented commands (`help`, `component --list`, `component <Name>`, `docs theme`, `theme list`, `theme inspect`, `swizzle`, `check`).
- `refractor-xtask`: 3 documented commands (`check-repo`, `export-catalog`, `check-docs`).
