# Performance Verification Report

## Documentation Portal (Laboratory Diagnostics — Playwright Chromium)
- **DOMContentLoaded:** `179 ms`
- **Load Event:** `215 ms`
- **First Contentful Paint (FCP):** `856 ms` (Target `<= 2500 ms`)
- **Total Wall Load (including parallel JSON catalog fetch):** `1083.6 ms`
- **Cumulative Layout Shift:** Minimal / zero unintended overflow across all 13 viewports.

## Native Framework Performance Architecture
- Precomputed 256-entry `SRGB_LINEAR_LUT` verified by unit benchmarks.
- O(1) `HashMap` + `RESOLVED_CACHE` lookups for all 67 themes and 491 components.
- `ShaderBudget` enforces `MAX_SHADER_DPR = 1.5`, `DEFAULT_MAX_SHADER_DIMENSION_PX = 768`, `HARD_MAX_SHADER_DIMENSION_PX = 1024`.
- `OpticalShaderRegistry` verified for 10/10 zero-leak shader lifecycle disposal.
