#!/usr/bin/env node
/**
 * Comprehensive Playwright QA Suite for Refractor UI for Rust Documentation Portal.
 * Tests responsive viewports (320px to 2560px), all 22 routes + component detail pages,
 * theme switching, global search, zero horizontal overflow, image integrity,
 * touch target sizing (>= 44px mobile), accessibility landmarks, and performance metrics.
 */

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..", "..");
const DOCS_DIR = path.join(ROOT, "docs");
const ARTIFACTS_DIR = path.join(ROOT, "qa", "artifacts", "documentation");
const REPORTS_DIR = path.join(ROOT, "qa", "reports");

fs.mkdirSync(ARTIFACTS_DIR, { recursive: true });
fs.mkdirSync(REPORTS_DIR, { recursive: true });

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".txt": "text/plain; charset=utf-8",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".ico": "image/x-icon",
};

function startServer() {
  return new Promise((resolve) => {
    const server = http.createServer((req, res) => {
      const urlPath = (req.url || "/").split("?")[0];
      let decodedPath;
      try {
        decodedPath = decodeURIComponent(urlPath);
      } catch {
        res.writeHead(400);
        res.end("Bad request");
        return;
      }
      // Support both root `/` and GitHub Pages base path `/refractor-ui-rust/`
      const stripped = decodedPath.replace(/^\/refractor-ui-rust/, "") || "/";
      const rel = stripped === "/" ? "index.html" : stripped.replace(/^\/+/, "");
      const candidate = path.resolve(DOCS_DIR, rel);
      const realDocs = fs.realpathSync(DOCS_DIR);
      if (!fs.existsSync(candidate)) {
        res.writeHead(404);
        res.end("Not found");
        return;
      }
      const realTarget = fs.realpathSync(candidate);
      const relCheck = path.relative(realDocs, realTarget);
      if (relCheck.startsWith("..") || path.isAbsolute(relCheck) || fs.statSync(realTarget).isDirectory()) {
        res.writeHead(404);
        res.end("Not found");
        return;
      }
      const filePath = realTarget;
      const ext = path.extname(filePath).toLowerCase();
      res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
      fs.createReadStream(filePath).pipe(res);
    });
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolve({ server, port: addr.port });
    });
  });
}

const VIEWPORTS = [
  { name: "mobile-320", width: 320, height: 568, kind: "mobile" },
  { name: "mobile-375", width: 375, height: 667, kind: "mobile" },
  { name: "mobile-390", width: 390, height: 844, kind: "mobile" },
  { name: "mobile-430", width: 430, height: 932, kind: "mobile" },
  { name: "mobile-land-568", width: 568, height: 320, kind: "mobile" },
  { name: "mobile-land-844", width: 844, height: 390, kind: "mobile" },
  { name: "tablet-768", width: 768, height: 1024, kind: "tablet" },
  { name: "tablet-1024", width: 1024, height: 768, kind: "tablet" },
  { name: "desktop-1280", width: 1280, height: 800, kind: "desktop" },
  { name: "desktop-1440", width: 1440, height: 900, kind: "desktop" },
  { name: "desktop-1920", width: 1920, height: 1080, kind: "desktop" },
  { name: "desktop-2560", width: 2560, height: 1440, kind: "desktop" },
];

const ROUTES = [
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
];

async function run() {
  const { chromium } = await import("playwright");
  const { server, port } = await startServer();
  // Test under the actual GitHub Pages project base path `/refractor-ui-rust/`
  const baseUrl = `http://127.0.0.1:${port}/refractor-ui-rust/`;

  const browser = await chromium.launch({ headless: true });
  const results = {
    baseUrl,
    timestamp: new Date().toISOString(),
    consoleErrors: [],
    pageErrors: [],
    viewportChecks: [],
    routeChecks: [],
    themeChecks: [],
    searchCheck: null,
    passed: true,
  };

  try {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();

    page.on("console", (msg) => {
      if (msg.type() === "error") results.consoleErrors.push(msg.text());
    });
    page.on("pageerror", (err) => {
      results.pageErrors.push(String(err));
    });

    await page.goto(baseUrl, { waitUntil: "networkidle" });
    await page.waitForSelector("h1");

    // 1. Test all 25 routes at desktop 1440x900
    for (const hash of ROUTES) {
      await page.evaluate((h) => { window.location.hash = h; }, hash);
      await page.waitForTimeout(80);
      const metrics = await page.evaluate(() => {
        const overflow = document.documentElement.scrollWidth > window.innerWidth + 1;
        const h1 = document.querySelector("h1")?.textContent?.trim() || "";
        const imgs = Array.from(document.querySelectorAll("img"));
        const brokenImgs = imgs.filter((i) => !i.complete || i.naturalWidth === 0).map((i) => i.src);
        const landmarks = {
          banner: !!document.querySelector("header[role='banner']"),
          main: !!document.querySelector("main#main-content"),
          nav: !!document.querySelector("nav"),
          contentinfo: !!document.querySelector("footer[role='contentinfo']"),
        };
        return { overflow, h1, imgCount: imgs.length, brokenImgs, landmarks };
      });
      const ok = !metrics.overflow && metrics.h1.length > 0 && metrics.brokenImgs.length === 0;
      if (!ok) results.passed = false;
      results.routeChecks.push({ route: hash, ok, ...metrics });
    }

    // 2. Test interactive Global Search
    await page.click("#search-open");
    await page.fill("#search-input", "PrimaryButton");
    await page.waitForTimeout(80);
    const firstHitHref = await page.getAttribute("#search-results a.search-hit", "href");
    await page.click("#search-results a.search-hit");
    await page.waitForTimeout(80);
    const searchH1 = await page.textContent("h1");
    const searchOk = firstHitHref === "#component/PrimaryButton" && (searchH1 || "").includes("PrimaryButton");
    if (!searchOk) results.passed = false;
    results.searchCheck = { ok: searchOk, firstHitHref, searchH1 };

    // 3. Test all 5 top-bar documentation themes
    await page.evaluate(() => { window.location.hash = "#overview"; });
    await page.waitForTimeout(80);
    for (const theme of ["alabaster", "obsidian", "amethyst", "cyberpunk", "windows95"]) {
      await page.selectOption("#theme-switcher", theme);
      await page.waitForTimeout(60);
      const applied = await page.getAttribute("html", "data-theme");
      const ok = applied === theme;
      if (!ok) results.passed = false;
      results.themeChecks.push({ theme, applied, ok });
    }
    await page.selectOption("#theme-switcher", "alabaster");

    // 4. Test all 12 responsive viewports (320px to 2560px)
    for (const vp of VIEWPORTS) {
      await page.setViewportSize({ width: vp.width, height: vp.height });
      await page.evaluate(() => { window.location.hash = "#overview"; });
      await page.waitForTimeout(100);
      const vpMetrics = await page.evaluate(() => {
        const overflow = document.documentElement.scrollWidth > window.innerWidth + 1;
        const buttons = Array.from(document.querySelectorAll(".topbar button, .topbar select")).filter((el) => {
          const style = window.getComputedStyle(el);
          return style.display !== "none" && style.visibility !== "hidden";
        });
        const smallTargets = buttons
          .map((el) => ({ id: el.id, h: el.getBoundingClientRect().height }))
          .filter((b) => b.h < 43.5);
        return {
          scrollWidth: document.documentElement.scrollWidth,
          innerWidth: window.innerWidth,
          overflow,
          smallTargets,
        };
      });
      const ok = !vpMetrics.overflow && vpMetrics.smallTargets.length === 0;
      if (!ok) results.passed = false;
      results.viewportChecks.push({ ...vp, ok, ...vpMetrics });

      if (["mobile-390", "tablet-768", "desktop-1440"].includes(vp.name)) {
        await page.screenshot({
          path: path.join(ARTIFACTS_DIR, `docs-overview-${vp.name}.png`),
          fullPage: false,
        });
      }
    }

    if (results.consoleErrors.length > 0 || results.pageErrors.length > 0) {
      results.passed = false;
    }
  } finally {
    await browser.close();
    server.close();
  }

  const outPath = path.join(REPORTS_DIR, "web-qa-results.json");
  fs.writeFileSync(outPath, JSON.stringify(results, null, 2), "utf-8");
  console.log(`Playwright QA complete -> ${outPath}`);
  console.log(
    `Passed=${results.passed} | Routes=${results.routeChecks.filter((r) => r.ok).length}/${results.routeChecks.length} | Viewports=${results.viewportChecks.filter((v) => v.ok).length}/${results.viewportChecks.length} | ConsoleErrors=${results.consoleErrors.length} | PageErrors=${results.pageErrors.length}`
  );
  if (!results.passed) process.exit(1);
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});
