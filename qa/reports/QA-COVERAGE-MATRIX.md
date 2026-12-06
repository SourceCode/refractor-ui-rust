# Testing Environment & Configuration Coverage Matrix

## Native Host Environment
- **OS:** Windows 11 x86_64
- **GPU:** NVIDIA GeForce RTX 4090 (Driver `32.0.16.1088`)
- **Backend:** DirectX 12 (`gpui 0.2.2`)
- **Toolchain:** `rustc 1.99.1`, `cargo 1.99.1`

## Web Documentation Viewport Matrix (13 Viewports, Chromium + Firefox)
| Viewport | Dimensions | Kind | Status | Notes |
|---|---|---|---|---|
| `mobile-320` | 320 × 568 | mobile | PASS | overflow=False |
| `mobile-360` | 360 × 800 | mobile | PASS | overflow=False |
| `mobile-375` | 375 × 667 | mobile | PASS | overflow=False |
| `mobile-390` | 390 × 844 | mobile | PASS | overflow=False |
| `mobile-430` | 430 × 932 | mobile | PASS | overflow=False |
| `mobile-land-568` | 568 × 320 | mobile | PASS | overflow=False |
| `mobile-land-844` | 844 × 390 | mobile | PASS | overflow=False |
| `tablet-768` | 768 × 1024 | tablet | PASS | overflow=False |
| `tablet-1024` | 1024 × 768 | tablet | PASS | overflow=False |
| `desktop-1280` | 1280 × 800 | desktop | PASS | overflow=False |
| `desktop-1440` | 1440 × 900 | desktop | PASS | overflow=False |
| `desktop-1920` | 1920 × 1080 | desktop | PASS | overflow=False |
| `desktop-2560` | 2560 × 1440 | desktop | PASS | overflow=False |
