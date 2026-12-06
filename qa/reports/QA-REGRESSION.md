# Regression Verification Report

- `cargo fmt --all -- --check`: Verified
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 warnings, 0 errors**
- `cargo test --workspace`: **All unit, integration, adversarial, and 491/491 `doc_examples_compile` tests PASSED**
- `cargo run -p refractor-xtask -- check-repo`: **PASSED**
- `cargo run -p refractor-xtask -- check-docs`: **PASSED**
- `python qa/scripts/qa_docs_playwright.py`: **PASSED (25/25 routes, 13/13 viewports, 2 browsers, 0 console errors)**
- CI quality gates updated in `.github/ci-templates/ci.yml` to enforce `check-repo`, `check-docs`, and `cargo doc --workspace --no-deps`.
