/* Refractor UI for Rust — Production Documentation Portal Runtime
 * Loads authoritative machine-readable JSON catalogs exported from the compiled Rust crates
 * and renders all 22 documentation sections plus all 491 individual component pages.
 */

(function () {
  "use strict";

  const REPO_URL = "https://github.com/SourceCode/refractor-ui-rust";
  const STATE = {
    components: [],
    themes: [],
    materials: [],
    effects: { shaders: [], overlays: [], performanceModes: [] },
    apiCatalog: { crates: [] },
    cliRef: { binaries: [] },
    responsive: [],
    docIndex: null,
    compFilter: { q: "", group: "ALL", suite: "ALL", page: 1 },
    themeFilter: { q: "", category: "ALL", mode: "ALL", material: "ALL" },
    compareThemes: ["alabaster", "obsidian", "cyberpunk"],
    playground: { component: "PrimaryButton", theme: "alabaster", disabled: false, customTitle: "" },
    searchActiveIdx: 0,
  };

  const NAV_GROUPS = [
    {
      title: "Start Here",
      items: [
        { id: "overview", label: "Overview" },
        { id: "getting-started", label: "Getting Started" },
        { id: "examples", label: "Examples & Showcase", badge: "3 apps" },
      ],
    },
    {
      title: "Components",
      items: [
        { id: "components", label: "Component Gallery", badge: "491" },
        { id: "suites", label: "Component Suites", badge: "17" },
        { id: "playground", label: "Component Playground" },
      ],
    },
    {
      title: "Visual System",
      items: [
        { id: "themes", label: "Theme Catalog", badge: "67" },
        { id: "materials", label: "Material Archetypes", badge: "13" },
        { id: "effects", label: "Shaders & GPU FX", badge: "19" },
        { id: "tokens", label: "Design Tokens" },
        { id: "layout", label: "Layout & Responsive" },
      ],
    },
    {
      title: "Framework",
      items: [
        { id: "architecture", label: "Application Architecture" },
        { id: "window-management", label: "Window Management" },
        { id: "customization", label: "Open Internals & Swizzle" },
        { id: "accessibility", label: "Accessibility (WCAG 2.2)" },
        { id: "performance", label: "GPU Performance" },
        { id: "security", label: "Security Primitives" },
      ],
    },
    {
      title: "Reference",
      items: [
        { id: "cli", label: "CLI & xtask Reference" },
        { id: "api", label: "Rust API Reference", badge: "7 crates" },
        { id: "platforms", label: "Platforms & Troubleshooting" },
        { id: "adrs", label: "Architecture & ADRs", badge: "6" },
        { id: "releases", label: "Releases & AI Catalogs" },
      ],
    },
  ];

  const ALL_SECTION_IDS = NAV_GROUPS.flatMap((g) => g.items.map((i) => i.id));

  function esc(str) {
    return String(str == null ? "" : str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function codeBlock(code, lang) {
    const id = "code-" + Math.random().toString(36).slice(2, 9);
    return (
      '<div class="code-wrap">' +
      '<button type="button" class="copy-btn" data-copy-target="' + id + '">Copy</button>' +
      '<pre class="code" id="' + id + '" data-lang="' + esc(lang || "rust") + '"><code>' + esc(code) + "</code></pre>" +
      "</div>"
    );
  }

  function nativeImg(src, alt, caption) {
    return (
      '<figure class="screenshot-frame">' +
      '<img src="./' + esc(src) + '" alt="' + esc(alt) + '" loading="lazy" />' +
      '<figcaption class="screenshot-caption">' +
      '<span><span class="chip badge-native">Native GPUI Capture</span> ' + esc(caption) + "</span>" +
      "<span>Windows DX12 · RTX 4090 · v1.3.0</span>" +
      "</figcaption>" +
      "</figure>"
    );
  }

  function renderNav(activeId) {
    const container = document.getElementById("nav-container");
    if (!container) return;
    let html = "";
    for (const group of NAV_GROUPS) {
      html += '<div class="nav-group"><div class="nav-group-title">' + esc(group.title) + "</div>";
      for (const item of group.items) {
        const isCurrent = item.id === activeId || (activeId === "component" && item.id === "components");
        html +=
          '<a class="nav-link" href="#' + esc(item.id) + '"' +
          (isCurrent ? ' aria-current="page"' : "") + ">" +
          "<span>" + esc(item.label) + "</span>" +
          (item.badge ? '<span class="nav-badge">' + esc(item.badge) + "</span>" : "") +
          "</a>";
      }
      html += "</div>";
    }
    container.innerHTML = html;
  }

  function pagerFor(sectionId) {
    const idx = ALL_SECTION_IDS.indexOf(sectionId);
    if (idx === -1) return "";
    const prev = idx > 0 ? ALL_SECTION_IDS[idx - 1] : null;
    const next = idx < ALL_SECTION_IDS.length - 1 ? ALL_SECTION_IDS[idx + 1] : null;
    const labelOf = (id) => {
      for (const g of NAV_GROUPS) {
        const found = g.items.find((i) => i.id === id);
        if (found) return found.label;
      }
      return id;
    };
    return (
      '<nav class="pager" aria-label="Page navigation">' +
      (prev ? '<a class="btn" href="#' + esc(prev) + '">← ' + esc(labelOf(prev)) + "</a>" : "<span></span>") +
      (next ? '<a class="btn btn-primary" href="#' + esc(next) + '">' + esc(labelOf(next)) + " →</a>" : "<span></span>") +
      "</nav>"
    );
  }

  /* ==================== SECTION RENDERERS ==================== */

  function renderOverview() {
    const c = STATE.docIndex ? STATE.docIndex.counts : { components: 491, categories: 76, themes: 67, materials: 13, shaders: 10, overlays: 9, apps: 3, adrs: 6 };
    return (
      '<section class="slab">' +
      '<div class="kicker">Native GPUI · Iced Ergonomics · Open-Internals · v1.3.1</div>' +
      "<h1>Refractor UI for Rust Documentation</h1>" +
      '<p class="prose">Authoritative developer and AI-agent documentation for <strong>Refractor UI for Rust</strong> — a 100% native, GPU-accelerated Rust desktop UI framework built on Zed\'s <strong>GPUI</strong> (<code>gpui 0.2.2</code>) with Iced-inspired declarative ergonomics (<code>RefractorApp</code>), strict <code>#![forbid(unsafe_code)]</code> governance, and zero panic escape hatches.</p>' +
      '<div class="btn-row">' +
      '<a class="btn btn-primary" href="#getting-started">Get Started</a>' +
      '<a class="btn" href="#components">Browse ' + c.components + " Components</a>" +
      '<a class="btn" href="#themes">Explore ' + c.themes + " Themes</a>" +
      '<a class="btn" href="#playground">Component Playground</a>' +
      "</div>" +
      "</section>" +

      '<section class="kpi-grid" aria-label="Framework metrics">' +
      '<div class="kpi-card"><div class="kpi-label">Native GPUI Components</div><div class="kpi-value">' + c.components + '</div><div class="kpi-sub">' + c.categories + " Categories · 17 Suites</div></div>" +
      '<div class="kpi-card"><div class="kpi-label">Multi-Material Themes</div><div class="kpi-value">' + c.themes + '</div><div class="kpi-sub">' + c.materials + " Material Archetypes</div></div>" +
      '<div class="kpi-card"><div class="kpi-label">Optical Shaders &amp; FX</div><div class="kpi-value">' + (c.shaders + c.overlays) + '</div><div class="kpi-sub">' + c.shaders + " Shaders · " + c.overlays + " GPU Overlays</div></div>" +
      '<div class="kpi-card"><div class="kpi-label">Rust Safety Policy</div><div class="kpi-value">0 unsafe</div><div class="kpi-sub">ADR-0001..0006 Verified</div></div>' +
      "</section>" +

      '<section class="slab">' +
      '<div class="kicker">Real Native GPUI Execution</div>' +
      "<h2>Verified Native Component &amp; Application Captures</h2>" +
      '<p class="prose">Every screenshot below is captured directly from compiled native Rust GPUI windows running on Windows DX12 — never HTML/CSS approximations.</p>' +
      '<div class="grid-2">' +
      nativeImg("assets/native/parity-sheet-1-alabaster.png", "Native GPUI Sheet 1 Alabaster", "Buttons, Inputs, Toggles, Sliders, Badges (Alabaster Optical Glass)") +
      nativeImg("assets/native/parity-sheet-1-obsidian.png", "Native GPUI Sheet 1 Obsidian", "Buttons, Inputs, Toggles, Sliders, Badges (Obsidian Dark Glass)") +
      "</div>" +
      "</section>" +

      '<section class="slab">' +
      '<div class="kicker">Workspace Crates</div>' +
      "<h2>Modular 7-Crate Cargo Workspace</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Crate</th><th>Responsibility</th><th>Public Items</th></tr></thead><tbody>' +
      STATE.apiCatalog.crates.map((cr) =>
        "<tr><td><code>" + esc(cr.crate) + "</code></td><td>" + esc(cr.description) + "</td><td>" +
        cr.counts.structs + " structs · " + cr.counts.enums + " enums · " + cr.counts.functions + " fns</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "</section>" +
      pagerFor("overview")
    );
  }

  function renderGettingStarted() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Quick Start · Rust 1.88+ · Edition 2024</div>' +
      "<h1>Getting Started with Refractor UI for Rust</h1>" +
      '<p class="prose">Refractor UI for Rust requires Rust <strong>1.88+</strong> (Edition 2024) and builds native GPU-accelerated desktop binaries on Windows (DX12), macOS (Metal), and Linux (Vulkan).</p>' +
      "<h2>1. Add Dependencies to Cargo.toml</h2>" +
      codeBlock(
        '[dependencies]\ngpui = "0.2.2"\nrefractor-tokens = "1.3.0"\nrefractor-themes = "1.3.0"\nrefractor-core = "1.3.0"\nrefractor-components = "1.3.0"\nrefractor-security = "1.3.0"',
        "toml"
      ) +
      "<h2>2. Build Your First Declarative Desktop App (RefractorApp)</h2>" +
      codeBlock(
        'use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, px};\n' +
        'use refractor_components::{ButtonSize, PrimaryButton, PrismCard};\n' +
        'use refractor_core::{AppHost, OpticalBackdrop, RefractorApp, Task, run_app};\n' +
        'use refractor_themes::alabaster_theme;\n' +
        'use refractor_tokens::PrismTheme;\n\n' +
        'struct HelloApp { clicks: u32 }\n\n' +
        '#[derive(Clone)]\nenum Msg { Increment }\n\n' +
        'impl RefractorApp for HelloApp {\n' +
        '    type Message = Msg;\n' +
        '    fn new() -> (Self, Task<Msg>) { (Self { clicks: 0 }, Task::none()) }\n' +
        '    fn title(&self) -> String { "Hello Refractor".to_owned() }\n' +
        '    fn theme(&self) -> PrismTheme { alabaster_theme() }\n' +
        '    fn update(&mut self, msg: Msg) -> Task<Msg> {\n' +
        '        match msg { Msg::Increment => self.clicks += 1 }\n' +
        '        Task::none()\n' +
        '    }\n' +
        '    fn view(&self, _theme: &PrismTheme, _w: &mut Window, _cx: &mut Context<\'_, AppHost<Self>>) -> AnyElement {\n' +
        '        div().relative().size_full().p(px(24.0))\n' +
        '            .child(OpticalBackdrop::new())\n' +
        '            .child(\n' +
        '                PrismCard::new()\n' +
        '                    .kicker("REFRACTOR v1.3.0")\n' +
        '                    .title(format!("Clicks: {}", self.clicks))\n' +
        '                    .child(PrimaryButton::new("Increment").size(ButtonSize::Md))\n' +
        '            )\n' +
        '            .into_any_element()\n' +
        '    }\n' +
        '}\n\n' +
        'fn main() { run_app::<HelloApp>(); }',
        "rust"
      ) +
      "<h2>3. Run Verification &amp; Showcase Applications</h2>" +
      codeBlock(
        "cargo clippy --workspace --all-targets -- -D warnings\ncargo test --workspace\ncargo run -p refractor-xtask -- check-repo\ncargo run -p refractor-xtask -- check-docs\n\n# Launch native GPUI desktop apps\ncargo run -p refractor-task-manager\ncargo run -p refractor-workbench\ncargo run -p refractor-studio-showcase",
        "bash"
      ) +
      "</section>" +
      pagerFor("getting-started")
    );
  }

  function renderComponentsGallery() {
    const groups = Array.from(new Set(STATE.components.map((c) => c.group))).sort();
    const suites = Array.from(new Set(STATE.components.map((c) => c.suite))).sort();
    const q = STATE.compFilter.q.trim().toLowerCase();

    const filtered = STATE.components.filter((c) => {
      if (STATE.compFilter.group !== "ALL" && c.group !== STATE.compFilter.group) return false;
      if (STATE.compFilter.suite !== "ALL" && c.suite !== STATE.compFilter.suite) return false;
      if (!q) return true;
      return (
        c.name.toLowerCase().includes(q) ||
        c.displayName.toLowerCase().includes(q) ||
        c.group.toLowerCase().includes(q) ||
        c.description.toLowerCase().includes(q) ||
        c.keywords.some((k) => k.toLowerCase().includes(q))
      );
    });

    const pageSize = 36;
    const totalPages = Math.max(1, Math.ceil(filtered.length / pageSize));
    const page = Math.min(STATE.compFilter.page, totalPages);
    const slice = filtered.slice((page - 1) * pageSize, page * pageSize);

    return (
      '<section class="slab">' +
      '<div class="kicker">100% Public Inventory · Verified Rust APIs</div>' +
      "<h1>Component Gallery (" + STATE.components.length + " Components)</h1>" +
      '<p class="prose">Every single component in <code>refractor-components</code> is a compiled native GPUI <code>RenderOnce</code> struct. Click any card to open its full documentation, verified Rust API reference, compilable examples, and native GPUI capture.</p>' +
      '<div class="filter-bar">' +
      '<label for="comp-search" class="skip-link">Filter components</label>' +
      '<input id="comp-search" class="input" type="search" value="' + esc(STATE.compFilter.q) + '" placeholder="Filter 491 components by name, keyword, or description…" />' +
      '<label for="comp-group" class="skip-link">Filter by category</label>' +
      '<select id="comp-group" class="select">' +
      '<option value="ALL">All ' + groups.length + " Categories</option>" +
      groups.map((g) => '<option value="' + esc(g) + '"' + (STATE.compFilter.group === g ? " selected" : "") + ">" + esc(g) + "</option>").join("") +
      "</select>" +
      '<label for="comp-suite" class="skip-link">Filter by module or suite</label>' +
      '<select id="comp-suite" class="select">' +
      '<option value="ALL">All ' + suites.length + " Modules &amp; Suites</option>" +
      suites.map((s) => '<option value="' + esc(s) + '"' + (STATE.compFilter.suite === s ? " selected" : "") + ">" + esc(s) + "</option>").join("") +
      "</select>" +
      "</div>" +
      '<p class="prose">Showing <strong>' + filtered.length + "</strong> matching components (Page " + page + " of " + totalPages + ").</p>" +
      '<div class="card-grid">' +
      slice.map((c) =>
        '<a class="item-card" href="#component/' + encodeURIComponent(c.name) + '">' +
        '<div class="chip-row"><span class="chip">' + esc(c.group) + '</span><span class="chip">' + esc(c.suite) + "</span></div>" +
        "<h3>" + esc(c.name) + "</h3>" +
        "<p>" + esc(c.description) + "</p>" +
        "</a>"
      ).join("") +
      "</div>" +
      '<div class="pager">' +
      (page > 1 ? '<button type="button" class="btn" data-comp-page="' + (page - 1) + '">← Previous Page</button>' : "<span></span>") +
      '<span class="chip">Page ' + page + " / " + totalPages + "</span>" +
      (page < totalPages ? '<button type="button" class="btn btn-primary" data-comp-page="' + (page + 1) + '">Next Page →</button>' : "<span></span>") +
      "</div>" +
      "</section>" +
      pagerFor("components")
    );
  }

  function renderComponentDetail(name) {
    const idx = STATE.components.findIndex((c) => c.name.toLowerCase() === name.toLowerCase());
    if (idx === -1) {
      return (
        '<section class="slab"><h1>Component Not Found</h1>' +
        '<p class="prose">No component named <code>' + esc(name) + '</code> exists in the 491-component catalog.</p>' +
        '<a class="btn btn-primary" href="#components">Back to Component Gallery</a></section>'
      );
    }
    const c = STATE.components[idx];
    const prev = idx > 0 ? STATE.components[idx - 1] : null;
    const next = idx < STATE.components.length - 1 ? STATE.components[idx + 1] : null;
    const related = STATE.components.filter((o) => o.group === c.group && o.name !== c.name).slice(0, 8);

    return (
      '<nav class="breadcrumbs" aria-label="Breadcrumb">' +
      '<a href="#overview">Home</a> <span>/</span> <a href="#components">Components</a> <span>/</span> ' +
      '<span>' + esc(c.group) + '</span> <span>/</span> <strong>' + esc(c.name) + "</strong>" +
      "</nav>" +

      '<section class="slab">' +
      '<div class="chip-row" style="margin-bottom:8px;">' +
      '<span class="chip">' + esc(c.group) + "</span>" +
      '<span class="chip">' + esc(c.owningCrate) + "::" + esc(c.suite) + "</span>" +
      '<span class="chip badge-native">Compile-Verified v1.3.0</span>' +
      "</div>" +
      "<h1>" + esc(c.displayName) + " (<code>" + esc(c.name) + "</code>)</h1>" +
      '<p class="prose">' + esc(c.description) + "</p>" +
      '<div class="btn-row">' +
      '<a class="btn btn-primary" href="#playground" data-play-comp="' + esc(c.name) + '">Open in Playground</a>' +
      '<a class="btn" href="' + REPO_URL + "/blob/main/" + esc(c.sourceFile) + '" target="_blank" rel="noopener">View Rust Source</a>' +
      "</div>" +
      "</section>" +

      '<section class="slab">' +
      "<h2>Native GPUI Preview</h2>" +
      '<p class="prose">Actual native GPUI rendering captures for <code>' + esc(c.name) + "</code> in Alabaster (Light Optical Glass) and Obsidian (Dark Optical Glass).</p>" +
      '<div class="grid-2">' +
      nativeImg(c.nativePreview.light, c.name + " native Alabaster preview", c.name + " — Alabaster Light") +
      nativeImg(c.nativePreview.dark, c.name + " native Obsidian preview", c.name + " — Obsidian Dark") +
      "</div>" +
      "</section>" +

      '<section class="slab">' +
      "<h2>Installation &amp; Imports</h2>" +
      codeBlock('use ' + c.importPath + ';', "rust") +
      "<h2>Quick Start Example (Compile-Verified)</h2>" +
      codeBlock(c.quickStart, "rust") +
      "<h2>Complete Usage Example</h2>" +
      codeBlock(c.completeExample, "rust") +
      "</section>" +

      '<section class="slab">' +
      "<h2>Verified Rust API Reference</h2>" +
      '<p class="prose">Extracted directly from <code>' + esc(c.sourceFile) + "</code>. All public fields are directly accessible per ADR-0001 Open-Internals.</p>" +
      '<div class="table-scroll"><table><thead><tr><th>Member</th><th>Kind</th><th>Rust Type / Params</th><th>Required</th><th>Description</th></tr></thead><tbody>' +
      c.rustApi.map((row) =>
        "<tr><td><code>" + esc(row.member) + "</code></td><td>" + esc(row.kind) + "</td><td><code>" + esc(row.rustType) + "</code></td><td>" + esc(row.required) + "</td><td>" + esc(row.description) + "</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "</section>" +

      '<section class="grid-2">' +
      '<div class="slab">' +
      "<h2>States, Themes &amp; Layout</h2>" +
      "<p><strong>Supported States:</strong> " + esc(c.states.join(", ")) + "</p>" +
      "<p><strong>Themes &amp; Materials:</strong> " + esc(c.themesSupported) + "</p>" +
      "<p><strong>Platforms:</strong> " + esc(c.platformSupport.join(" · ")) + "</p>" +
      "<p><strong>Responsiveness:</strong> Integrates with <code>Breakpoint::from_window(window)</code>, <code>min_w_0</code> overflow guards, and fluid container sizing.</p>" +
      "</div>" +
      '<div class="slab">' +
      "<h2>Best Practices</h2>" +
      (c.bestPractices.length
        ? "<ul>" + c.bestPractices.map((bp) => "<li><strong>" + (bp.guidance ? "DO:" : "DON'T:") + "</strong> " + esc(bp.description) + "</li>").join("") + "</ul>"
        : '<p class="prose">Follow ADR-0001 Open-Internals and ADR-0006 WCAG 2.2 AA standards.</p>') +
      "</div>" +
      "</section>" +

      '<section class="slab">' +
      "<h2>Accessibility (WCAG 2.2 AA)</h2>" +
      (c.accessibility.length
        ? '<div class="table-scroll"><table><thead><tr><th>Contract</th><th>WCAG Criterion</th><th>Requirement</th><th>Notes</th></tr></thead><tbody>' +
          c.accessibility.map((a) => "<tr><td><strong>" + esc(a.name) + "</strong></td><td>" + esc(a.criterion) + "</td><td>" + esc(a.requirement) + "</td><td>" + esc(a.description) + "</td></tr>").join("") +
          "</tbody></table></div>"
        : '<p class="prose">Meets WCAG 2.2 AA contrast thresholds via <code>refractor-tokens</code> derivation and supports <code>BaseProps::with_aria_label</code> and <code>ReducedMotionMode</code>.</p>') +
      "</section>" +

      (related.length
        ? '<section class="slab"><h2>Related Components in ' + esc(c.group) + '</h2><div class="chip-row">' +
          related.map((r) => '<a class="btn" href="#component/' + encodeURIComponent(r.name) + '">' + esc(r.name) + "</a>").join("") +
          "</div></section>"
        : "") +

      '<nav class="pager" aria-label="Component navigation">' +
      (prev ? '<a class="btn" href="#component/' + encodeURIComponent(prev.name) + '">← ' + esc(prev.name) + "</a>" : '<a class="btn" href="#components">← All Components</a>') +
      (next ? '<a class="btn btn-primary" href="#component/' + encodeURIComponent(next.name) + '">' + esc(next.name) + " →</a>" : '<a class="btn btn-primary" href="#components">All Components →</a>') +
      "</nav>"
    );
  }

  function renderSuites() {
    const bySuite = {};
    for (const c of STATE.components) {
      if (!bySuite[c.suite]) bySuite[c.suite] = [];
      bySuite[c.suite].push(c);
    }
    const keys = Object.keys(bySuite).sort();
    return (
      '<section class="slab">' +
      '<div class="kicker">Domain Architecture</div>' +
      "<h1>Component Suites &amp; Core Modules (" + keys.length + " Modules)</h1>" +
      '<p class="prose">Refractor organizes all 491 native GPUI components into 6 flagship core modules and 17 specialized domain suites.</p>' +
      '<div class="card-grid">' +
      keys.map((s) => {
        const list = bySuite[s];
        const sample = list.slice(0, 4).map((x) => x.name).join(", ");
        return (
          '<div class="item-card">' +
          '<div class="chip-row"><span class="chip">' + list.length + " components</span></div>" +
          "<h3><code>" + esc(s) + "</code></h3>" +
          "<p>Includes: " + esc(sample) + (list.length > 4 ? "…" : "") + "</p>" +
          '<a class="btn" href="#components" data-filter-suite="' + esc(s) + '">Browse Suite</a>' +
          "</div>"
        );
      }).join("") +
      "</div>" +
      "</section>" +
      pagerFor("suites")
    );
  }

  function renderPlayground() {
    const comp = STATE.components.find((c) => c.name === STATE.playground.component) || STATE.components[0];
    const theme = STATE.themes.find((t) => t.id === STATE.playground.theme) || STATE.themes[0];
    const custom = STATE.playground.customTitle.trim();
    let snippet = comp ? comp.quickStart : "";
    if (custom && comp && comp.rustApi.some((r) => r.member.startsWith(".title("))) {
      snippet += '\nlet customized = element.title("' + custom.replace(/"/g, '\\"') + '")' + (STATE.playground.disabled ? ".disabled(true);" : ";");
    }
    return (
      '<section class="slab">' +
      '<div class="kicker">Interactive Explorer</div>' +
      "<h1>Component Playground</h1>" +
      '<p class="prose"><span class="chip badge-sim">Browser-Based Preview</span> Interactive configuration generates <strong>100% verified Rust code</strong> from the authoritative <code>components.json</code> inventory. Real native GPUI execution is shown alongside via verified screenshots.</p>' +
      '<div class="filter-bar">' +
      '<label for="pg-comp" class="skip-link">Select component</label>' +
      '<select id="pg-comp" class="select">' +
      STATE.components.map((c) => '<option value="' + esc(c.name) + '"' + (comp && c.name === comp.name ? " selected" : "") + ">" + esc(c.name) + " (" + esc(c.group) + ")</option>").join("") +
      "</select>" +
      '<label for="pg-theme" class="skip-link">Select theme</label>' +
      '<select id="pg-theme" class="select">' +
      STATE.themes.map((t) => '<option value="' + esc(t.id) + '"' + (theme && t.id === theme.id ? " selected" : "") + ">" + esc(t.name) + " (" + esc(t.material) + ")</option>").join("") +
      "</select>" +
      '<label for="pg-title" class="skip-link">Custom title</label>' +
      '<input id="pg-title" class="input" type="text" value="' + esc(STATE.playground.customTitle) + '" placeholder="Optional custom title…" />' +
      "</div>" +
      (comp
        ? '<div class="grid-2">' +
          '<div class="slab">' +
          '<span class="chip badge-sim">Browser Preview</span>' +
          '<div style="margin-top:12px;padding:18px;border-radius:14px;border:1px solid var(--border);background:' + esc(theme ? theme.bgStart : "#f3f5f8") + ";color:" + esc(theme ? theme.textPrimary : "#111") + ';">' +
          '<div style="font-size:11px;font-weight:700;opacity:0.75;">' + esc(comp.group) + " · " + esc(theme ? theme.name : "Alabaster") + "</div>" +
          '<div style="font-size:18px;font-weight:800;margin:4px 0;">' + esc(custom || comp.displayName) + "</div>" +
          '<div style="font-size:13px;opacity:0.85;">' + esc(comp.description) + "</div>" +
          '<div style="margin-top:12px;"><span style="display:inline-block;padding:8px 16px;border-radius:999px;font-weight:700;font-size:13px;background:' + esc(theme ? theme.primary : "#e75c24") + ";color:" + esc(theme ? theme.primaryContrastText : "#fff") + ';">' + esc(comp.name) + "</span></div>" +
          "</div>" +
          '<div class="btn-row" style="margin-top:12px;"><a class="btn btn-primary" href="#component/' + encodeURIComponent(comp.name) + '">Full API Docs for ' + esc(comp.name) + "</a></div>" +
          "</div>" +
          '<div class="slab">' +
          "<h2>Generated Rust Code (Verified API)</h2>" +
          codeBlock(
            'use refractor_core::set_theme_by_id;\n' + snippet + '\n// Apply theme inside GPUI context:\n// set_theme_by_id(cx, "' + (theme ? theme.id : "alabaster") + '");',
            "rust"
          ) +
          "</div>" +
          "</div>"
        : "") +
      "</section>" +
      pagerFor("playground")
    );
  }

  function renderThemes() {
    const cats = Array.from(new Set(STATE.themes.map((t) => t.categoryLabel))).sort();
    const mats = Array.from(new Set(STATE.themes.map((t) => t.material))).sort();
    const q = STATE.themeFilter.q.trim().toLowerCase();
    const filtered = STATE.themes.filter((t) => {
      if (STATE.themeFilter.category !== "ALL" && t.categoryLabel !== STATE.themeFilter.category) return false;
      if (STATE.themeFilter.mode !== "ALL" && t.mode !== STATE.themeFilter.mode) return false;
      if (STATE.themeFilter.material !== "ALL" && t.material !== STATE.themeFilter.material) return false;
      if (!q) return true;
      return t.name.toLowerCase().includes(q) || t.id.toLowerCase().includes(q) || t.material.toLowerCase().includes(q) || t.description.toLowerCase().includes(q);
    });

    const cmp = STATE.compareThemes.map((id) => STATE.themes.find((t) => t.id === id)).filter(Boolean);

    return (
      '<section class="slab">' +
      '<div class="kicker">67 Shipped Themes · 9 Collections · 13 Materials</div>' +
      "<h1>Complete Theme Catalog (" + STATE.themes.length + " Themes)</h1>" +
      '<p class="prose">Generated directly from <code>refractor_themes::all_themes()</code> with live WCAG 2.2 AA contrast ratios, surface material archetypes, and GPU FX overlays.</p>' +
      '<div class="filter-bar">' +
      '<input id="theme-search" class="input" type="search" value="' + esc(STATE.themeFilter.q) + '" placeholder="Search 67 themes by name, id, or material…" aria-label="Search themes" />' +
      '<select id="theme-cat" class="select" aria-label="Filter by collection"><option value="ALL">All ' + cats.length + " Collections</option>" +
      cats.map((c) => '<option value="' + esc(c) + '"' + (STATE.themeFilter.category === c ? " selected" : "") + ">" + esc(c) + "</option>").join("") +
      "</select>" +
      '<select id="theme-mode" class="select" aria-label="Filter by mode"><option value="ALL">Light &amp; Dark</option>' +
      '<option value="light"' + (STATE.themeFilter.mode === "light" ? " selected" : "") + '>Light</option>' +
      '<option value="dark"' + (STATE.themeFilter.mode === "dark" ? " selected" : "") + ">Dark</option>" +
      "</select>" +
      '<select id="theme-mat" class="select" aria-label="Filter by material"><option value="ALL">All ' + mats.length + " Materials</option>" +
      mats.map((m) => '<option value="' + esc(m) + '"' + (STATE.themeFilter.material === m ? " selected" : "") + ">" + esc(m) + "</option>").join("") +
      "</select>" +
      "</div>" +
      '<p class="prose">Showing <strong>' + filtered.length + "</strong> of " + STATE.themes.length + " themes.</p>" +
      '<div class="card-grid">' +
      filtered.map((t) =>
        '<div class="item-card">' +
        '<div class="chip-row"><span class="chip">' + esc(t.categoryLabel) + '</span><span class="chip">' + esc(t.material) + '</span><span class="chip">' + esc(t.mode) + "</span></div>" +
        "<h3>" + esc(t.name) + " (<code>" + esc(t.id) + "</code>)</h3>" +
        '<div class="swatch-bar">' + t.swatches.map((s) => '<span class="swatch" style="background:' + esc(s) + ';" title="' + esc(s) + '"></span>').join("") + "</div>" +
        "<p>" + esc(t.description) + "</p>" +
        '<div style="font-size:12px;color:var(--text-secondary);">Overlay: <code>' + esc(t.wallpaperOverlay) + "</code> · Radius: " + t.cardRadiusPx + "px · Blur: " + t.blurPx + "px · Contrast: " + t.primaryContrastRatio + ":1</div>" +
        codeBlock(t.rustSnippet, "rust") +
        "</div>"
      ).join("") +
      "</div>" +
      "</section>" +

      '<section class="slab">' +
      "<h2>Side-by-Side Theme Comparison</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Token / Metric</th>' +
      cmp.map((t) => "<th>" + esc(t.name) + "</th>").join("") +
      "</tr></thead><tbody>" +
      "<tr><td>Material</td>" + cmp.map((t) => "<td><code>" + esc(t.material) + "</code></td>").join("") + "</tr>" +
      "<tr><td>Overlay FX</td>" + cmp.map((t) => "<td><code>" + esc(t.wallpaperOverlay) + "</code></td>").join("") + "</tr>" +
      "<tr><td>Primary Color</td>" + cmp.map((t) => "<td><code>" + esc(t.primary) + "</code></td>").join("") + "</tr>" +
      "<tr><td>Primary Contrast Ratio</td>" + cmp.map((t) => "<td>" + t.primaryContrastRatio + ":1</td>").join("") + "</tr>" +
      "<tr><td>Card Radius / Blur</td>" + cmp.map((t) => "<td>" + t.cardRadiusPx + "px / " + t.blurPx + "px</td>").join("") + "</tr>" +
      "</tbody></table></div>" +
      "</section>" +
      pagerFor("themes")
    );
  }

  function renderMaterials() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Concentric GPU SDF Engine · refractor-core::optical</div>' +
      "<h1>Material Archetypes (" + STATE.materials.length + " Materials)</h1>" +
      '<p class="prose">Every surface renders via <code>refractor_core::optical_surface(&amp;theme, SurfaceVariant)</code> with material-specific gradients, concentric SDF specular arcs, bevels, shadows, and blur radii.</p>' +
      '<div class="card-grid">' +
      STATE.materials.map((m) =>
        '<div class="item-card">' +
        '<div class="chip-row"><span class="chip"><code>' + esc(m.id) + '</code></span><span class="chip">' + m.compatibleThemeCount + " themes</span></div>" +
        "<h3>" + esc(m.name) + "</h3>" +
        "<p>" + esc(m.description) + "</p>" +
        '<ul style="margin:4px 0 8px 18px;padding:0;font-size:12.5px;color:var(--text-secondary);">' +
        m.surfaceTraits.map((tr) => "<li>" + esc(tr) + "</li>").join("") +
        "</ul>" +
        codeBlock(m.rustSnippet, "rust") +
        "</div>"
      ).join("") +
      "</div>" +
      "</section>" +
      pagerFor("materials")
    );
  }

  function renderEffects() {
    return (
      '<section class="slab">' +
      '<div class="kicker">GPU Shader &amp; Overlay Engine · refractor-core::shader &amp; fx_overlay</div>' +
      "<h1>Optical Shaders (10) &amp; GPU FX Overlays (9)</h1>" +
      '<p class="prose">All optical shaders enforce DPR capping (<code>&lt;= 1.5</code>), dimension clamping (<code>&lt;= 768px</code> default, <code>1024px</code> hard cap), reduced-motion fallback, and 3-tier GPU performance scaling.</p>' +
      "<h2>10 Precision-Bounded Optical Shaders</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Shader ID</th><th>Rust Enum</th><th>WGSL Entry</th><th>Default Intensity</th><th>Description</th></tr></thead><tbody>' +
      STATE.effects.shaders.map((s) =>
        "<tr><td><code>" + esc(s.id) + "</code></td><td><code>OpticalShaderKind::" + esc(s.variant) + "</code></td><td><code>" + esc(s.wgslEntryPoint) + "</code></td><td>" + s.defaultIntensity + "</td><td>" + esc(s.description) + "</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "<h2>9 GPU FX Wallpaper Overlays</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Overlay ID</th><th>Rust Enum</th><th>Default Opacity</th><th>Max Cap</th><th>Pitch (px)</th><th>Description</th></tr></thead><tbody>' +
      STATE.effects.overlays.map((o) =>
        "<tr><td><code>" + esc(o.id) + "</code></td><td><code>ThemeOverlayFx::" + esc(o.variant) + "</code></td><td>" + o.defaultOpacity + "</td><td>" + o.maxOpacity + "</td><td>" + o.stepPx + "</td><td>" + esc(o.description) + "</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "<h2>3-Tier GPU Performance Profiles</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Profile</th><th>Blur Scale</th><th>Animations</th><th>FX Overlays</th></tr></thead><tbody>' +
      STATE.effects.performanceModes.map((p) =>
        "<tr><td><code>" + esc(p.id) + "</code></td><td>" + p.blurScale + "x</td><td>" + (p.allowsAnimations ? "Enabled" : "Paused") + "</td><td>" + (p.allowsFxOverlays ? "Enabled" : "Disabled") + "</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "</section>" +
      pagerFor("effects")
    );
  }

  function renderTokens() {
    return (
      '<section class="slab">' +
      '<div class="kicker">refractor-tokens · Pure Rust Color Math</div>' +
      "<h1>Design Tokens &amp; WCAG 2.2 AA Derivation</h1>" +
      '<p class="prose"><code>refractor-tokens</code> computes deterministic palettes, WCAG 2.2 AA contrast text (<code>&gt;= 4.5:1</code>), optical material presets (<code>Wafer</code>, <code>Lens</code>, <code>Prism</code>), density modes (<code>Compact</code>, <code>Comfortable</code>, <code>Touch</code>), and cascading theme inheritance via <code>create_prism_theme</code> and <code>define_theme</code>.</p>' +
      codeBlock(
        'use refractor_tokens::{create_prism_theme, PrismThemeOptions, ThemeMode};\n\n' +
        'let custom = create_prism_theme("#2563eb", PrismThemeOptions {\n' +
        '    mode: ThemeMode::Dark,\n' +
        '    ..PrismThemeOptions::default()\n' +
        '});\n' +
        'assert_eq!(custom.palette.primary.main, "#2563eb");',
        "rust"
      ) +
      "</section>" +
      pagerFor("tokens")
    );
  }

  function renderLayout() {
    return (
      '<section class="slab">' +
      '<div class="kicker">refractor-core::responsive · v1.3.0</div>' +
      "<h1>Layout &amp; Responsive UI Engine</h1>" +
      '<p class="prose">Mobile-first cascading <code>Breakpoint</code> (<code>Xs</code> &lt; 640px, <code>Sm</code> &gt;= 640px, <code>Md</code> &gt;= 768px, <code>Lg</code> &gt;= 1024px, <code>Xl</code> &gt;= 1280px, <code>Xl2</code> &gt;= 1536px) with <code>ResponsiveValue&lt;T&gt;</code>, <code>ResponsiveMetrics</code>, <code>SafeAreaInsets</code>, and GPUI helpers <code>responsive_stack</code> &amp; <code>responsive_wrap_row</code>.</p>' +
      codeBlock(
        'use refractor_core::{Breakpoint, ResponsiveValue};\n\n' +
        'let columns = ResponsiveValue::new(1_usize).md(2).lg(3).xl2(4);\n' +
        'let active_cols = columns.resolve_width(1280.0); // 3',
        "rust"
      ) +
      "<h2>15 Built-In Reference Device Viewports (<code>DEVICE_VIEWPORTS</code>)</h2>" +
      '<div class="table-scroll"><table><thead><tr><th>Device</th><th>Dimensions</th><th>Platform</th><th>Category</th></tr></thead><tbody>' +
      STATE.responsive.map((v) =>
        "<tr><td>" + esc(v.name) + "</td><td>" + v.widthPx + " × " + v.heightPx + "</td><td>" + esc(v.platform) + "</td><td>" + esc(v.category) + "</td></tr>"
      ).join("") +
      "</tbody></table></div>" +
      "</section>" +
      pagerFor("layout")
    );
  }

  function renderArchitecture() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Dual Ergonomics · GPUI Native + Iced-Inspired</div>' +
      "<h1>Application Architecture</h1>" +
      '<p class="prose">Refractor supports both <strong>Iced-inspired declarative architecture</strong> (<code>RefractorApp</code>, <code>Task&lt;M&gt;</code>, <code>Subscription&lt;M&gt;</code>, <code>AppHost&lt;A&gt;</code>, <code>run_app</code>) and <strong>native GPUI</strong> (<code>Application</code>, <code>Window</code>, <code>Entity&lt;T&gt;</code>, <code>Render</code>, <code>ThemeGlobal</code>).</p>' +
      "<h2>Runtime Theme Switching</h2>" +
      codeBlock(
        'use refractor_core::{active_theme, init_theme, set_theme_by_id};\n\n' +
        '// Initialize at startup:\ninit_theme(cx, refractor_themes::alabaster_theme());\n' +
        '// Switch live at runtime:\nset_theme_by_id(cx, "obsidian");\n' +
        '// Read inside any RenderOnce:\nlet theme = active_theme(cx);',
        "rust"
      ) +
      "</section>" +
      pagerFor("architecture")
    );
  }

  function renderWindowManagement() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Native Desktop Integration</div>' +
      "<h1>Window Management &amp; Native Chrome</h1>" +
      '<p class="prose">Build native desktop applications with <code>WindowTitlebar</code> (<code>WindowChromeStyle::None | Windows | MacTrafficLights</code>), horizontal desktop menu bars (<code>MenuBarTrigger</code>, <code>MenuDropdownItem</code>), <code>WindowSplitter</code>, <code>ModalDialog</code>, and zero-dependency Windows <code>app.ico</code> Resource ID <code>1</code> embedding via <code>build.rs</code>.</p>' +
      codeBlock(
        'use refractor_components::{MenuBarTrigger, WindowChromeStyle, WindowTitlebar};\n\n' +
        'let titlebar = WindowTitlebar::new("Refractor Studio")\n' +
        '    .chrome_style(WindowChromeStyle::Windows)\n' +
        '    .icon("R");\n' +
        'let file_menu = MenuBarTrigger::new("File").open(false);',
        "rust"
      ) +
      "</section>" +
      pagerFor("window-management")
    );
  }

  function renderAccessibility() {
    return (
      '<section class="slab">' +
      '<div class="kicker">ADR-0006 · WCAG 2.2 AA</div>' +
      "<h1>Accessibility</h1>" +
      '<p class="prose">Refractor enforces WCAG 2.2 AA contrast derivation (<code>&gt;= 4.5:1</code> normal text, <code>&gt;= 3:1</code> large text &amp; UI controls), <code>A11yPreferences</code>, <code>ReducedMotionMode</code>, <code>LiveAnnouncer</code> (polite/assertive channels with duplicate nudging), orientation-aware roving tabindex (<code>roving_next_enabled_index</code>, <code>roving_typeahead_index</code>), and <code>&gt;= 44px</code> mobile touch targets.</p>' +
      '<p class="prose"><strong>Native Platform Note:</strong> Underlying GPUI <code>0.2.2</code> native OS accessibility tree bindings (Windows UIA / macOS NSAccessibility / Linux AT-SPI) are evolving upstream; Refractor provides full semantic metadata via <code>BaseProps::with_aria_label</code> and <code>LiveAnnouncer</code> while documenting this upstream boundary transparently.</p>' +
      "</section>" +
      pagerFor("accessibility")
    );
  }

  function renderPerformance() {
    return (
      '<section class="slab">' +
      '<div class="kicker">GPU &amp; Frame-Budget Engineering</div>' +
      "<h1>Performance &amp; Resource Management</h1>" +
      '<p class="prose">Engineered for 60–120 FPS native desktop rendering with zero-allocation hot paths:</p>' +
      "<ul>" +
      "<li><strong>Precomputed 256-entry <code>SRGB_LINEAR_LUT</code></strong> eliminating per-pixel <code>powf(2.4)</code> calls in <code>refractor-tokens</code>.</li>" +
      "<li><strong>O(1) HashMap &amp; <code>RESOLVED_CACHE</code></strong> lookups in <code>refractor-themes</code> and <code>refractor-components::registry</code>.</li>" +
      "<li><strong><code>ShaderBudget</code></strong> capping DPR to <code>&lt;= 1.5</code> and shader backing dimensions to <code>&lt;= 768px</code> (1024px hard cap).</li>" +
      "<li><strong><code>GpuPerformanceGuardrail</code></strong> automatic tier step-down when frame times exceed budget, plus <code>PointerCoalescer</code> and bounded <code>TelemetryRingBuffer</code>.</li>" +
      "<li><strong><code>OpticalShaderRegistry</code></strong> deterministic lifecycle management verified for 10/10 zero-leak shader disposal.</li>" +
      "</ul>" +
      "</section>" +
      pagerFor("performance")
    );
  }

  function renderSecurity() {
    return (
      '<section class="slab">' +
      '<div class="kicker">ADR-0002 &amp; ADR-0005 · Zero Dependencies · #![forbid(unsafe_code)]</div>' +
      "<h1>Security Primitives (<code>refractor-security</code>)</h1>" +
      '<p class="prose">Every workspace crate forbids <code>unsafe</code> code and denies <code>unwrap</code>, <code>expect</code>, <code>panic!</code>, <code>todo!</code>, and <code>unimplemented!</code>. <code>refractor-security</code> provides zero-dependency defense-in-depth utilities:</p>' +
      '<div class="table-scroll"><table><thead><tr><th>Function</th><th>Threat Mitigated</th><th>Verified Behavior</th></tr></thead><tbody>' +
      "<tr><td><code>sanitize_url(raw, allow_raster)</code></td><td>XSS / Protocol Injection</td><td>Allows <code>http:</code>, <code>https:</code>, <code>mailto:</code>, relative paths; rejects <code>javascript:</code>, <code>vbscript:</code>, <code>//</code>, <code>data:text/html</code>.</td></tr>" +
      "<tr><td><code>sanitize_html(raw)</code></td><td>HTML / Script Injection</td><td>Strict 19-tag allowlist; strips <code>&lt;script&gt;</code>, <code>&lt;iframe&gt;</code>, <code>&lt;svg&gt;</code>, comments, and inline <code>on*</code> handlers.</td></tr>" +
      "<tr><td><code>sanitize_csv_cell</code> / <code>build_safe_csv</code></td><td>OWASP CSV Formula Injection</td><td>Neutralizes leading <code>=</code>, <code>+</code>, <code>-</code>, <code>@</code>, tab, CR payloads with RFC 4180 escaping.</td></tr>" +
      "<tr><td><code>clamp_f32</code> / <code>clamp_f64</code></td><td>NaN / Infinity Layout Corruption</td><td>Returns finite fallback clamped to <code>[min, max]</code>.</td></tr>" +
      "<tr><td><code>is_safe_object_key</code></td><td>Prototype Pollution Keys</td><td>Rejects <code>__proto__</code>, <code>constructor</code>, <code>prototype</code>.</td></tr>" +
      "<tr><td><code>split_literal_highlight</code></td><td>ReDoS</td><td>Zero-regex linear-time literal substring highlighter.</td></tr>" +
      "<tr><td><code>validate_swizzle_target</code></td><td>Path Traversal (<code>..</code>)</td><td>Enforces allowlisted component identifiers and safe destination paths.</td></tr>" +
      "</tbody></table></div>" +
      "</section>" +
      pagerFor("security")
    );
  }

  function renderCli() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Developer &amp; AI Agent Tooling</div>' +
      "<h1>CLI &amp; Governance Reference</h1>" +
      STATE.cliRef.binaries.map((bin) =>
        "<h2><code>" + esc(bin.name) + "</code> (<code>" + esc(bin.crate) + "</code>)</h2>" +
        '<p class="prose">Invocation: <code>' + esc(bin.invocation) + "</code></p>" +
        '<div class="table-scroll"><table><thead><tr><th>Command</th><th>Syntax</th><th>Flags</th><th>Description</th></tr></thead><tbody>' +
        bin.commands.map((cmd) =>
          "<tr><td><code>" + esc(cmd.command) + "</code></td><td><code>" + esc(cmd.syntax) + "</code></td><td>" + esc(cmd.flags.join(", ") || "—") + "</td><td>" + esc(cmd.description) + "</td></tr>"
        ).join("") +
        "</tbody></table></div>"
      ).join("") +
      "</section>" +
      pagerFor("cli")
    );
  }

  function renderCustomization() {
    return (
      '<section class="slab">' +
      '<div class="kicker">ADR-0001 · Open-Internals 5-Step Escalation Path</div>' +
      "<h1>Customization &amp; Swizzling</h1>" +
      "<ol>" +
      "<li><strong>Typed Props &amp; Fluent Builders:</strong> Configure sizes, tones, icons, and disabled states directly.</li>" +
      "<li><strong>Theme Tokens:</strong> Use <code>create_prism_theme(\"#hex\", opts)</code> or cascading <code>define_theme</code>.</li>" +
      "<li><strong>Per-Component Theme Overrides:</strong> Attach <code>ComponentStyleOverride</code> in <code>theme.components</code>.</li>" +
      "<li><strong>BaseProps &amp; OpticalSurface:</strong> Pass <code>BaseProps::with_style_override(...)</code> or compose <code>optical_surface</code> directly.</li>" +
      "<li><strong>Swizzle Local Copy:</strong> Run <code>cargo run -p refractor-cli -- swizzle PrimaryButton --out src/ui</code> to own the source locally.</li>" +
      "</ol>" +
      "</section>" +
      pagerFor("customization")
    );
  }

  function renderExamples() {
    return (
      '<section class="slab">' +
      '<div class="kicker">3 Native Desktop Applications</div>' +
      "<h1>Examples &amp; Native Showcase Applications</h1>" +
      '<div class="grid-2">' +
      '<div class="slab"><h3>1. Optical Glass Task Manager</h3><p class="prose">Horizontal desktop menu bar, live Visual FX Studio controls, OWASP-safe CSV export, and embedded Windows <code>app.ico</code>.</p>' + codeBlock("cargo run -p refractor-task-manager", "bash") + nativeImg("assets/native/task-manager-alabaster.png", "Refractor Task Manager native capture", "apps/task-manager (Alabaster)") + "</div>" +
      '<div class="slab"><h3>2. 67-Theme Optical Workbench</h3><p class="prose">Interactive theme studio, component previewer, and live token inspector across all 67 themes.</p>' + codeBlock("cargo run -p refractor-workbench", "bash") + nativeImg("assets/native/workbench-alabaster.png", "Refractor Workbench native capture", "apps/workbench (Alabaster)") + "</div>" +
      "</div>" +
      '<div class="slab"><h3>3. Multi-Suite Studio Showcase</h3><p class="prose">Renders bespoke domain suites natively on GPUI with live theme switching.</p>' + codeBlock("cargo run -p refractor-studio-showcase", "bash") + nativeImg("assets/native/studio-showcase-alabaster.png", "Refractor Studio Showcase native capture", "apps/studio-showcase (Alabaster)") + "</div>" +
      "</section>" +
      pagerFor("examples")
    );
  }

  function renderApi() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Generated from Workspace Source · v1.3.0</div>' +
      "<h1>Public Rust API Reference</h1>" +
      STATE.apiCatalog.crates.map((cr) =>
        '<div class="slab" style="margin-top:14px;">' +
        "<h2><code>" + esc(cr.crate) + "</code></h2>" +
        '<p class="prose">' + esc(cr.description) + "</p>" +
        "<p><strong>Structs (" + cr.counts.structs + "):</strong> " + esc(cr.publicStructs.slice(0, 24).join(", ")) + (cr.counts.structs > 24 ? " … (+ " + (cr.counts.structs - 24) + " more in components.json)" : "") + "</p>" +
        (cr.counts.enums ? "<p><strong>Enums (" + cr.counts.enums + "):</strong> " + esc(cr.publicEnums.join(", ")) + "</p>" : "") +
        (cr.counts.traits ? "<p><strong>Traits (" + cr.counts.traits + "):</strong> " + esc(cr.publicTraits.join(", ")) + "</p>" : "") +
        (cr.counts.functions ? "<p><strong>Functions (" + cr.counts.functions + "):</strong> " + esc(cr.publicFunctions.join(", ")) + "</p>" : "") +
        "</div>"
      ).join("") +
      "</section>" +
      pagerFor("api")
    );
  }

  function renderPlatforms() {
    return (
      '<section class="slab">' +
      '<div class="kicker">Cross-Platform Desktop Matrix</div>' +
      "<h1>Platform Support &amp; Troubleshooting</h1>" +
      '<div class="table-scroll"><table><thead><tr><th>Platform</th><th>GPU Backend</th><th>QA Verification Status</th></tr></thead><tbody>' +
      "<tr><td>Windows 11 (x86_64)</td><td>DirectX 12 (GPUI 0.2.2)</td><td><strong>Verified Native Execution</strong> (NVIDIA RTX 4090, native screenshots &amp; full test suite)</td></tr>" +
      "<tr><td>macOS (Apple Silicon / Intel)</td><td>Metal (GPUI 0.2.2)</td><td>Supported by GPUI &amp; CI matrix (<code>macos-latest</code>); native visual capture pending macOS host</td></tr>" +
      "<tr><td>Linux (X11 / Wayland)</td><td>Vulkan (GPUI 0.2.2)</td><td>Supported by GPUI &amp; CI matrix (<code>ubuntu-latest</code>); native visual capture pending Linux host</td></tr>" +
      "</tbody></table></div>" +
      "<h2>Common Troubleshooting</h2>" +
      "<ul>" +
      "<li><strong>Shader / GPU driver issues:</strong> Switch to <code>ThemePerformanceMode::High</code> or <code>ThemePerformanceMode::Max</code> to disable blur and overlays cleanly.</li>" +
      "<li><strong>Clippy pedantic warnings:</strong> Run <code>cargo clippy --workspace --all-targets -- -D warnings</code> and avoid <code>unwrap()</code>/<code>expect()</code>.</li>" +
      "<li><strong>Documentation drift:</strong> Run <code>cargo run -p refractor-xtask -- export-catalog --out docs &amp;&amp; python qa/scripts/generate_catalogs.py &amp;&amp; cargo run -p refractor-xtask -- check-docs</code>.</li>" +
      "</ul>" +
      "</section>" +
      pagerFor("platforms")
    );
  }

  function renderAdrs() {
    const adrs = [
      ["ADR-0001", "Workspace & Open-Internals Component Architecture", "docs/adr/ADR-0001-workspace-and-open-internals-component-architecture.md"],
      ["ADR-0002", "Strict Rust Safety, Zero Unsafe & Clippy Governance", "docs/adr/ADR-0002-strict-rust-safety-zero-unsafe-and-clippy-governance.md"],
      ["ADR-0003", "Optical Theming & GPUI Material Engine", "docs/adr/ADR-0003-optical-theming-and-gpui-material-engine.md"],
      ["ADR-0004", "Semantic Versioning & Release Workflow", "docs/adr/ADR-0004-semantic-versioning-and-release-workflow.md"],
      ["ADR-0005", "Testing, Adversarial Coverage & Security Verification", "docs/adr/ADR-0005-testing-adversarial-coverage-and-security-verification.md"],
      ["ADR-0006", "Accessibility & Optical Glass Design Standards", "docs/adr/ADR-0006-accessibility-and-optical-glass-design-standards.md"],
    ];
    return (
      '<section class="slab">' +
      '<div class="kicker">Authoritative Governance</div>' +
      "<h1>Architecture Decision Records (ADR-0001..0006)</h1>" +
      '<div class="card-grid">' +
      adrs.map(([id, title, path]) =>
        '<a class="item-card" href="' + REPO_URL + "/blob/main/" + path + '" target="_blank" rel="noopener">' +
        '<span class="chip">' + id + "</span><h3>" + title + "</h3><p>View canonical ADR specification on GitHub →</p></a>"
      ).join("") +
      "</div>" +
      "</section>" +
      pagerFor("adrs")
    );
  }

  function renderReleases() {
    return (
      '<section class="slab">' +
      '<div class="kicker">SemVer 2.0.0 · Machine-Readable AI Discovery</div>' +
      "<h1>Releases, Contributing &amp; AI Agent Catalogs</h1>" +
      "<h2>Recent Releases</h2>" +
      "<ul>" +
      "<li><strong>v1.3.1 (2026-12-06):</strong> Security hardening release resolving RUI-25..RUI-29 (HTML/URL sanitizer hardening, CLI swizzle workspace confinement &amp; non-clobbering writes, active SHA-pinned least-privilege CI workflows, token-aware <code>scan_for_unsafe</code>, OWASP CSV LF/pipe neutralization, and canonical realpath static server containment).</li>" +
      "<li><strong>v1.3.0 (2026-12-06):</strong> 491 components across 76 categories, first-class Responsive UI Engine (<code>Breakpoint</code>, 15 <code>DEVICE_VIEWPORTS</code>), 4 new enterprise/creative suites (132 components), full documentation portal &amp; automated QA gates.</li>" +
      "<li><strong>v1.2.0 (2026-11-27):</strong> 359 components across 61 categories, Core Motion Engine (<code>SpringConfig</code>), Optical Material tiers, Sensory micro-audio/haptics.</li>" +
      "<li><strong>v1.1.0 (2026-11-26):</strong> 339 components across 58 categories, 10 Optical Shaders, 3-tier GPU performance profiles, <code>SRGB_LINEAR_LUT</code>.</li>" +
      "<li><strong>v1.0.0 (2026-11-22):</strong> Initial public GPUI + Iced-ergonomics Optical Glass release.</li>" +
      "</ul>" +
      "<h2>Machine-Readable AI Agent Discovery Files</h2>" +
      '<div class="chip-row">' +
      '<a class="btn" href="./llms.txt">llms.txt</a>' +
      '<a class="btn" href="./llms-full.txt">llms-full.txt</a>' +
      '<a class="btn" href="./components.json">components.json</a>' +
      '<a class="btn" href="./themes.json">themes.json</a>' +
      '<a class="btn" href="./materials.json">materials.json</a>' +
      '<a class="btn" href="./effects.json">effects.json</a>' +
      '<a class="btn" href="./api-catalog.json">api-catalog.json</a>' +
      '<a class="btn" href="./cli-reference.json">cli-reference.json</a>' +
      '<a class="btn" href="./documentation-index.json">documentation-index.json</a>' +
      "</div>" +
      "</section>" +
      pagerFor("releases")
    );
  }

  /* ==================== ROUTER & EVENTS ==================== */

  function parseRoute() {
    const raw = (window.location.hash || "#overview").replace(/^#/, "");
    if (raw.startsWith("component/")) {
      return { page: "component", param: decodeURIComponent(raw.slice("component/".length)) };
    }
    if (ALL_SECTION_IDS.includes(raw)) {
      return { page: raw, param: "" };
    }
    return { page: "overview", param: "" };
  }

  function renderRoute() {
    const { page, param } = parseRoute();
    renderNav(page);
    const root = document.getElementById("view-root");
    if (!root) return;

    const views = {
      overview: renderOverview,
      "getting-started": renderGettingStarted,
      components: renderComponentsGallery,
      component: () => renderComponentDetail(param),
      suites: renderSuites,
      playground: renderPlayground,
      themes: renderThemes,
      materials: renderMaterials,
      effects: renderEffects,
      tokens: renderTokens,
      layout: renderLayout,
      architecture: renderArchitecture,
      "window-management": renderWindowManagement,
      accessibility: renderAccessibility,
      performance: renderPerformance,
      security: renderSecurity,
      cli: renderCli,
      customization: renderCustomization,
      examples: renderExamples,
      api: renderApi,
      platforms: renderPlatforms,
      adrs: renderAdrs,
      releases: renderReleases,
    };

    root.innerHTML = (views[page] || renderOverview)();
    bindViewEvents();
    window.scrollTo({ top: 0, behavior: "instant" });

    // Close mobile sidebar after route change
    const sidebar = document.getElementById("sidebar-nav");
    const toggle = document.getElementById("menu-toggle");
    if (sidebar && sidebar.classList.contains("open")) {
      sidebar.classList.remove("open");
      if (toggle) toggle.setAttribute("aria-expanded", "false");
    }
  }

  function bindViewEvents() {
    // Copy buttons
    document.querySelectorAll("[data-copy-target]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const target = document.getElementById(btn.getAttribute("data-copy-target"));
        if (!target) return;
        navigator.clipboard?.writeText(target.textContent || "").then(() => {
          btn.textContent = "Copied!";
          setTimeout(() => { btn.textContent = "Copy"; }, 1400);
        }).catch(() => {});
      });
    });

    // Component gallery filters
    const cs = document.getElementById("comp-search");
    if (cs) {
      cs.addEventListener("input", (e) => {
        STATE.compFilter.q = e.target.value;
        STATE.compFilter.page = 1;
        renderRoute();
        const next = document.getElementById("comp-search");
        if (next) { next.focus(); next.setSelectionRange(next.value.length, next.value.length); }
      });
    }
    const cg = document.getElementById("comp-group");
    if (cg) cg.addEventListener("change", (e) => { STATE.compFilter.group = e.target.value; STATE.compFilter.page = 1; renderRoute(); });
    const csu = document.getElementById("comp-suite");
    if (csu) csu.addEventListener("change", (e) => { STATE.compFilter.suite = e.target.value; STATE.compFilter.page = 1; renderRoute(); });
    document.querySelectorAll("[data-comp-page]").forEach((b) => {
      b.addEventListener("click", () => { STATE.compFilter.page = Number(b.getAttribute("data-comp-page")); renderRoute(); });
    });
    document.querySelectorAll("[data-filter-suite]").forEach((a) => {
      a.addEventListener("click", () => { STATE.compFilter.suite = a.getAttribute("data-filter-suite"); STATE.compFilter.page = 1; });
    });
    document.querySelectorAll("[data-play-comp]").forEach((a) => {
      a.addEventListener("click", () => { STATE.playground.component = a.getAttribute("data-play-comp"); });
    });

    // Playground controls
    const pgc = document.getElementById("pg-comp");
    if (pgc) pgc.addEventListener("change", (e) => { STATE.playground.component = e.target.value; renderRoute(); });
    const pgt = document.getElementById("pg-theme");
    if (pgt) pgt.addEventListener("change", (e) => { STATE.playground.theme = e.target.value; renderRoute(); });
    const pgi = document.getElementById("pg-title");
    if (pgi) pgi.addEventListener("input", (e) => {
      STATE.playground.customTitle = e.target.value;
      renderRoute();
      const next = document.getElementById("pg-title");
      if (next) { next.focus(); next.setSelectionRange(next.value.length, next.value.length); }
    });

    // Theme filters
    const ts = document.getElementById("theme-search");
    if (ts) ts.addEventListener("input", (e) => {
      STATE.themeFilter.q = e.target.value;
      renderRoute();
      const next = document.getElementById("theme-search");
      if (next) { next.focus(); next.setSelectionRange(next.value.length, next.value.length); }
    });
    const tc = document.getElementById("theme-cat");
    if (tc) tc.addEventListener("change", (e) => { STATE.themeFilter.category = e.target.value; renderRoute(); });
    const tm = document.getElementById("theme-mode");
    if (tm) tm.addEventListener("change", (e) => { STATE.themeFilter.mode = e.target.value; renderRoute(); });
    const tmat = document.getElementById("theme-mat");
    if (tmat) tmat.addEventListener("change", (e) => { STATE.themeFilter.material = e.target.value; renderRoute(); });
  }

  /* ==================== GLOBAL SEARCH ==================== */

  function runGlobalSearch(query) {
    const q = query.trim().toLowerCase();
    const hits = [];

    // Sections
    for (const g of NAV_GROUPS) {
      for (const item of g.items) {
        if (!q || item.label.toLowerCase().includes(q) || item.id.includes(q)) {
          hits.push({ title: item.label, meta: "Section · " + g.title, href: "#" + item.id, score: item.label.toLowerCase().startsWith(q) ? 10 : 5 });
        }
      }
    }
    // Components
    for (const c of STATE.components) {
      const nl = c.name.toLowerCase();
      if (q && (nl.includes(q) || c.displayName.toLowerCase().includes(q) || c.group.toLowerCase().includes(q) || c.keywords.some((k) => k.toLowerCase().includes(q)))) {
        hits.push({
          title: c.name + " — " + c.displayName,
          meta: "Component · " + c.group,
          href: "#component/" + encodeURIComponent(c.name),
          score: nl === q ? 100 : nl.startsWith(q) ? 50 : 20,
        });
      }
    }
    // Themes
    for (const t of STATE.themes) {
      if (q && (t.name.toLowerCase().includes(q) || t.id.toLowerCase().includes(q) || t.material.toLowerCase().includes(q))) {
        hits.push({ title: t.name + " (" + t.id + ")", meta: "Theme · " + t.material + " · " + t.mode, href: "#themes", score: 15 });
      }
    }
    // Materials & Effects
    for (const m of STATE.materials) {
      if (q && (m.name.toLowerCase().includes(q) || m.id.toLowerCase().includes(q))) {
        hits.push({ title: m.name + " Material", meta: "Material Archetype", href: "#materials", score: 18 });
      }
    }
    for (const s of STATE.effects.shaders) {
      if (q && (s.id.includes(q) || s.variant.toLowerCase().includes(q))) {
        hits.push({ title: s.variant + " Shader", meta: "Optical Shader · " + s.wgslEntryPoint, href: "#effects", score: 18 });
      }
    }

    hits.sort((a, b) => b.score - a.score);
    const top = hits.slice(0, 24);
    const box = document.getElementById("search-results");
    if (!box) return;
    if (!top.length) {
      box.innerHTML = '<div class="search-hit"><div class="search-hit-meta">No results for "' + esc(query) + '". Try "PrimaryButton", "obsidian", "glass", or "shader".</div></div>';
      return;
    }
    box.innerHTML = top.map((h, i) =>
      '<a class="search-hit' + (i === 0 ? " active" : "") + '" href="' + esc(h.href) + '" role="option">' +
      "<strong>" + esc(h.title) + "</strong>" +
      '<span class="search-hit-meta">' + esc(h.meta) + "</span>" +
      "</a>"
    ).join("");
    box.querySelectorAll("a").forEach((a) => a.addEventListener("click", closeSearch));
  }

  function openSearch() {
    const modal = document.getElementById("search-modal");
    const input = document.getElementById("search-input");
    if (!modal || !input) return;
    modal.classList.add("open");
    input.value = "";
    runGlobalSearch("");
    input.focus();
  }

  function closeSearch() {
    const modal = document.getElementById("search-modal");
    if (modal) modal.classList.remove("open");
  }

  /* ==================== BOOTSTRAP ==================== */

  async function init() {
    // Wire topbar controls
    const switcher = document.getElementById("theme-switcher");
    if (switcher) {
      switcher.addEventListener("change", (e) => {
        document.documentElement.setAttribute("data-theme", e.target.value);
      });
    }
    const toggle = document.getElementById("menu-toggle");
    const sidebar = document.getElementById("sidebar-nav");
    if (toggle && sidebar) {
      toggle.addEventListener("click", () => {
        const open = sidebar.classList.toggle("open");
        toggle.setAttribute("aria-expanded", open ? "true" : "false");
      });
    }
    document.getElementById("search-open")?.addEventListener("click", openSearch);
    document.getElementById("search-close")?.addEventListener("click", closeSearch);
    document.getElementById("search-modal")?.addEventListener("click", (e) => {
      if (e.target.id === "search-modal") closeSearch();
    });
    document.getElementById("search-input")?.addEventListener("input", (e) => runGlobalSearch(e.target.value));
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        openSearch();
      } else if (e.key === "Escape") {
        closeSearch();
      }
    });

    // Load all authoritative JSON catalogs in parallel
    try {
      const [comps, themes, mats, fx, api, cli, resp, idx] = await Promise.all([
        fetch("./components.json").then((r) => r.json()),
        fetch("./themes.json").then((r) => r.json()),
        fetch("./materials.json").then((r) => r.json()),
        fetch("./effects.json").then((r) => r.json()),
        fetch("./api-catalog.json").then((r) => r.json()),
        fetch("./cli-reference.json").then((r) => r.json()),
        fetch("./responsive.json").then((r) => r.json()),
        fetch("./documentation-index.json").then((r) => r.json()),
      ]);
      STATE.components = comps;
      STATE.themes = themes;
      STATE.materials = mats;
      STATE.effects = fx;
      STATE.apiCatalog = api;
      STATE.cliRef = cli;
      STATE.responsive = resp;
      STATE.docIndex = idx;
    } catch (err) {
      const root = document.getElementById("view-root");
      if (root) {
        root.innerHTML = '<section class="slab"><h1>Catalog Load Error</h1><p class="prose">Serve <code>docs/</code> over HTTP/HTTPS (e.g., GitHub Pages or local HTTP server) to load JSON catalogs. Error: ' + esc(err) + "</p></section>";
      }
      return;
    }

    window.addEventListener("hashchange", renderRoute);
    renderRoute();
  }

  document.addEventListener("DOMContentLoaded", init);
})();
