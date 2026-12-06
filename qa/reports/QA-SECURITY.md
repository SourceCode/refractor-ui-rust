# Security & Rust Safety Verification Report (ADR-0002 & ADR-0005)

- `#![forbid(unsafe_code)]` enforced workspace-wide and verified by `refractor-xtask check-repo` (0 `unsafe` blocks).
- `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, `clippy::todo`, `clippy::unimplemented` denied workspace-wide (`cargo clippy --workspace --all-targets -- -D warnings` = 0 warnings).
- `refractor-security` (zero external dependencies) verified for URL protocol allowlisting, HTML tag/event stripping, OWASP CSV formula neutralization, NaN/Infinity clamping, prototype-key rejection, ReDoS-free literal highlighting, and swizzle path-traversal protection.
