# Accessibility Verification Report (WCAG 2.2 AA & ADR-0006)

## Documentation Portal
- Proper semantic landmarks (`header[role="banner"]`, `nav`, `main#main-content`, `footer[role="contentinfo"]`) verified across all 25 routes.
- Skip-to-main-content link, visible `:focus-visible` outlines, `aria-current="page"`, `aria-expanded`, and `prefers-reduced-motion` media query support implemented.
- All interactive mobile topbar controls verified `>= 44px` height across all 13 viewports.

## Native Framework
- Deterministic WCAG 2.2 AA contrast derivation (`refractor-tokens::accessible_contrast_text` & `contrast_ratio`) verified across all 67 themes.
- `LiveAnnouncer` (polite/assertive channels), `A11yPreferences`, `ReducedMotionMode`, and orientation-aware roving tabindex (`roving_next_enabled_index`, `roving_typeahead_index`) implemented and unit tested.
- **Architectural Boundary:** Native OS accessibility tree integration (Windows UIA / macOS NSAccessibility / Linux AT-SPI) depends on upstream `gpui 0.2.2` platform support and is transparently documented in `docs/#accessibility`.
