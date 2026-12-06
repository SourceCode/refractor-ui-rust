# Verified Defects & Remediation Ledger

| ID | Severity | Affected Area | Root Cause | Remediation | Status |
|---|---|---|---|---|---|
| DEF-001 | P1 | `README.md`, `docs/index.html`, `refractor-cli`, `refractor-xtask`, `apps/*` | Catalog expanded from 339/58 -> 491/76 (v1.3.0) without updating prose, error messages, and desktop app UI strings | Reconciled all counts to 491/76/67/v1.3.0; switched `refractor-cli` to dynamic `all_component_specs().len()`; added `xtask check-docs` drift gate | **Resolved & Verified** |
| DEF-002 | P1 | `docs/index.html` & Component Documentation | Single 16KB landing page lacked per-component docs, verified Rust APIs, search, playground, and AI catalogs | Built complete 22-section + 491-component portal driven by live `xtask export-catalog` + Rust AST API extraction + `doc_examples_compile.rs` | **Resolved & Verified** |
| DEF-003 | P2 | `docs/index.html` (Mobile 390px Topbar) | Brand text + version badge overlapped `Search docs...` button on narrow mobile viewports | Hid brand subtitle/text & version pill below `600px` while retaining `>= 44px` touch targets; verified visually at 390px and programmatically at 320px–2560px | **Resolved & Verified** |
| DEF-004 | P2 | `docs/index.html` (Favicon 404) | Browser requested `/favicon.ico` producing 1 console 404 error | Added inline SVG `<link rel="icon">` data URI; verified 0 console errors in Playwright | **Resolved & Verified** |
| DEF-005 | P2 | `qa/scripts/capture_native_screenshots.ps1` | Non-DPI-aware Win32 `GetWindowRect` cropped high-DPI GPUI windows | Enabled `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)` for full uncropped native HiDPI DX12 PNG captures | **Resolved & Verified** |
