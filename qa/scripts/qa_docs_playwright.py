#!/usr/bin/env python3
"""
Multi-Browser Playwright QA Suite for Refractor UI for Rust Documentation Portal.
Tests Chromium + Firefox across responsive viewports (320px to 2560px), all 25 routes,
GitHub Pages base path `/refractor-ui-rust/`, global search, 5 themes, zero horizontal overflow,
broken image checks, touch target sizing (>= 44px), WCAG landmarks, and Web Vitals timing.
"""

import functools
import http.server
import json
import pathlib
import socketserver
import threading
import time
from datetime import datetime, timezone
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[2]
DOCS_DIR = ROOT / "docs"
ARTIFACTS_DIR = ROOT / "qa" / "artifacts" / "documentation"
REPORTS_DIR = ROOT / "qa" / "reports"
ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
REPORTS_DIR.mkdir(parents=True, exist_ok=True)


class BasePathHandler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path: str) -> str:
        clean = path.split("?", 1)[0]
        if clean.startswith("/refractor-ui-rust/"):
            clean = clean[len("/refractor-ui-rust"):]
        elif clean == "/refractor-ui-rust":
            clean = "/"
        self.path = clean
        return super().translate_path(clean)

    def log_message(self, format, *args):
        pass


def start_server():
    handler = functools.partial(BasePathHandler, directory=str(DOCS_DIR))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    return httpd, port


VIEWPORTS = [
    {"name": "mobile-320", "width": 320, "height": 568, "kind": "mobile"},
    {"name": "mobile-360", "width": 360, "height": 800, "kind": "mobile"},
    {"name": "mobile-375", "width": 375, "height": 667, "kind": "mobile"},
    {"name": "mobile-390", "width": 390, "height": 844, "kind": "mobile"},
    {"name": "mobile-430", "width": 430, "height": 932, "kind": "mobile"},
    {"name": "mobile-land-568", "width": 568, "height": 320, "kind": "mobile"},
    {"name": "mobile-land-844", "width": 844, "height": 390, "kind": "mobile"},
    {"name": "tablet-768", "width": 768, "height": 1024, "kind": "tablet"},
    {"name": "tablet-1024", "width": 1024, "height": 768, "kind": "tablet"},
    {"name": "desktop-1280", "width": 1280, "height": 800, "kind": "desktop"},
    {"name": "desktop-1440", "width": 1440, "height": 900, "kind": "desktop"},
    {"name": "desktop-1920", "width": 1920, "height": 1080, "kind": "desktop"},
    {"name": "desktop-2560", "width": 2560, "height": 1440, "kind": "desktop"},
]

ROUTES = [
    "#overview",
    "#getting-started",
    "#components",
    "#component/PrimaryButton",
    "#component/AdvancedDataGrid",
    "#component/RefractiveLensContainer",
    "#suites",
    "#playground",
    "#themes",
    "#materials",
    "#effects",
    "#tokens",
    "#layout",
    "#architecture",
    "#window-management",
    "#accessibility",
    "#performance",
    "#security",
    "#cli",
    "#customization",
    "#examples",
    "#api",
    "#platforms",
    "#adrs",
    "#releases",
]


def main():
    import sys
    custom_url = None
    if "--url" in sys.argv:
        idx = sys.argv.index("--url")
        if idx + 1 < len(sys.argv):
            custom_url = sys.argv[idx + 1]

    if custom_url:
        httpd = None
        base_url = custom_url
    else:
        httpd, port = start_server()
        base_url = f"http://127.0.0.1:{port}/refractor-ui-rust/"
    results = {
        "baseUrl": base_url,
        "timestamp": datetime.now(timezone.utc).isoformat(),
        "browsersTested": [],
        "consoleErrors": [],
        "pageErrors": [],
        "routeChecks": [],
        "viewportChecks": [],
        "themeChecks": [],
        "searchCheck": None,
        "performance": {},
        "passed": True,
    }

    try:
        import os, glob
        pw_cache = pathlib.Path(os.environ.get("LOCALAPPDATA", "")) / "ms-playwright"
        chrome_bins = sorted(glob.glob(str(pw_cache / "chromium-*" / "chrome-win*" / "chrome.exe")), reverse=True)
        ff_bins = sorted(glob.glob(str(pw_cache / "firefox-*" / "firefox" / "firefox.exe")), reverse=True)

        with sync_playwright() as p:
            # Primary comprehensive audit on Chromium
            launch_kwargs = {"headless": True}
            if chrome_bins:
                launch_kwargs["executable_path"] = chrome_bins[0]
            browser = p.chromium.launch(**launch_kwargs)
            results["browsersTested"].append("chromium")
            context = browser.new_context(viewport={"width": 1440, "height": 900})
            page = context.new_page()

            page.on("console", lambda msg: results["consoleErrors"].append(msg.text) if msg.type == "error" else None)
            page.on("pageerror", lambda err: results["pageErrors"].append(str(err)))

            t0 = time.perf_counter()
            page.goto(base_url, wait_until="networkidle")
            page.wait_for_selector("h1")
            load_ms = round((time.perf_counter() - t0) * 1000, 1)

            perf = page.evaluate("""() => {
                const nav = performance.getEntriesByType('navigation')[0];
                const fcp = performance.getEntriesByName('first-contentful-paint')[0];
                return {
                    domContentLoadedMs: nav ? Math.round(nav.domContentLoadedEventEnd) : 0,
                    loadEventMs: nav ? Math.round(nav.loadEventEnd) : 0,
                    fcpMs: fcp ? Math.round(fcp.startTime) : 0,
                };
            }""")
            results["performance"] = {"wallLoadMs": load_ms, **perf}

            # 1. All 25 routes
            for h in ROUTES:
                page.evaluate("(h) => { window.location.hash = h; }", h)
                page.wait_for_timeout(120)
                metrics = page.evaluate("""async () => {
                    const imgs = Array.from(document.querySelectorAll('img'));
                    for (const img of imgs) {
                        img.loading = 'eager';
                        if (!img.complete) {
                            await new Promise((res) => {
                                img.addEventListener('load', res, { once: true });
                                img.addEventListener('error', res, { once: true });
                                setTimeout(res, 6000);
                            });
                        }
                    }
                    const overflow = document.documentElement.scrollWidth > window.innerWidth + 1;
                    const h1 = document.querySelector('h1')?.textContent?.trim() || '';
                    const brokenImgs = imgs.filter(i => !i.complete || i.naturalWidth === 0).map(i => i.src);
                    const landmarks = {
                        banner: !!document.querySelector("header[role='banner']"),
                        main: !!document.querySelector("main#main-content"),
                        nav: !!document.querySelector("nav"),
                        contentinfo: !!document.querySelector("footer[role='contentinfo']")
                    };
                    return { overflow, h1, imgCount: imgs.length, brokenImgs, landmarks };
                }""")
                ok = (not metrics["overflow"]) and bool(metrics["h1"]) and (len(metrics["brokenImgs"]) == 0)
                if not ok:
                    results["passed"] = False
                results["routeChecks"].append({"route": h, "ok": ok, **metrics})

            # 2. Global search test
            page.click("#search-open")
            page.fill("#search-input", "PrimaryButton")
            page.wait_for_timeout(80)
            first_href = page.get_attribute("#search-results a.search-hit", "href")
            page.click("#search-results a.search-hit")
            page.wait_for_timeout(80)
            search_h1 = page.text_content("h1") or ""
            search_ok = (first_href == "#component/PrimaryButton") and ("PrimaryButton" in search_h1)
            if not search_ok:
                results["passed"] = False
            results["searchCheck"] = {"ok": search_ok, "firstHref": first_href, "h1": search_h1}

            # 3. Live theme switching
            page.evaluate("() => { window.location.hash = '#overview'; }")
            page.wait_for_timeout(80)
            for theme in ["alabaster", "obsidian", "amethyst", "cyberpunk", "windows95"]:
                page.select_option("#theme-switcher", theme)
                page.wait_for_timeout(50)
                applied = page.get_attribute("html", "data-theme")
                ok = applied == theme
                if not ok:
                    results["passed"] = False
                results["themeChecks"].append({"theme": theme, "applied": applied, "ok": ok})
            page.select_option("#theme-switcher", "alabaster")

            # 4. All 13 responsive viewports (320px -> 2560px)
            for vp in VIEWPORTS:
                page.set_viewport_size({"width": vp["width"], "height": vp["height"]})
                page.evaluate("() => { window.location.hash = '#overview'; }")
                page.wait_for_timeout(90)
                vp_m = page.evaluate("""() => {
                    const overflow = document.documentElement.scrollWidth > window.innerWidth + 1;
                    const controls = Array.from(document.querySelectorAll('.topbar button, .topbar select')).filter(el => {
                        const s = window.getComputedStyle(el);
                        return s.display !== 'none' && s.visibility !== 'hidden';
                    });
                    const smallTargets = controls.map(el => ({ id: el.id, h: el.getBoundingClientRect().height })).filter(b => b.h < 43.5);
                    return {
                        scrollWidth: document.documentElement.scrollWidth,
                        innerWidth: window.innerWidth,
                        overflow,
                        smallTargets
                    };
                }""")
                ok = (not vp_m["overflow"]) and (len(vp_m["smallTargets"]) == 0)
                if not ok:
                    results["passed"] = False
                results["viewportChecks"].append({**vp, "ok": ok, **vp_m})
                if vp["name"] in ("mobile-390", "tablet-768", "desktop-1440"):
                    page.screenshot(path=str(ARTIFACTS_DIR / f"docs-overview-{vp['name']}.png"))

            browser.close()

            # Cross-browser smoke verification on Firefox
            ff_kwargs = {"headless": True}
            if ff_bins:
                ff_kwargs["executable_path"] = ff_bins[0]
            ff = p.firefox.launch(**ff_kwargs)
            results["browsersTested"].append("firefox")
            ff_page = ff.new_page(viewport={"width": 1280, "height": 800})
            ff_page.goto(base_url, wait_until="networkidle")
            ff_page.wait_for_selector("h1")
            ff_overflow = ff_page.evaluate("() => document.documentElement.scrollWidth > window.innerWidth + 1")
            if ff_overflow:
                results["passed"] = False
            results["firefoxSmokeOk"] = not ff_overflow
            ff.close()

        if results["consoleErrors"] or results["pageErrors"]:
            results["passed"] = False
    finally:
        if httpd:
            httpd.shutdown()

    out_path = REPORTS_DIR / "web-qa-results.json"
    out_path.write_text(json.dumps(results, indent=2), encoding="utf-8")
    r_ok = sum(1 for r in results["routeChecks"] if r["ok"])
    v_ok = sum(1 for v in results["viewportChecks"] if v["ok"])
    print(f"Playwright QA -> {out_path}")
    print(
        f"PASSED={results['passed']} | Browsers={results['browsersTested']} | Routes={r_ok}/{len(results['routeChecks'])} | Viewports={v_ok}/{len(results['viewportChecks'])} | Search={results['searchCheck']['ok']} | Themes={sum(1 for t in results['themeChecks'] if t['ok'])}/5 | ConsoleErrs={len(results['consoleErrors'])} | LoadMs={results['performance'].get('wallLoadMs')}"
    )
    if not results["passed"]:
        for r in results["routeChecks"]:
            if not r["ok"]:
                print("  ROUTE FAIL:", r)
        for v in results["viewportChecks"]:
            if not v["ok"]:
                print("  VP FAIL:", v)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
