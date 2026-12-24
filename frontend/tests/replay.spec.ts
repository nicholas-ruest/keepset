import { mkdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { expect, test as base, type Page } from "@playwright/test";

function observeBrowserErrors(page: Page, errors: string[]) {
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("requestfailed", request => errors.push(`${request.method()} ${request.url()} ${request.failure()?.errorText}`));
  page.on("response", response => {
    if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`);
  });
}

const test = base.extend<{ browserErrors: string[] }>({
  browserErrors: [async ({ page }, use, testInfo) => {
    const errors: string[] = [];
    observeBrowserErrors(page, errors);
    await use(errors);
    await testInfo.attach("browser-errors", { body: JSON.stringify(errors), contentType: "application/json" });
    expect(errors, "Browser should have no page, console, request or HTTP errors").toEqual([]);
  }, { auto: true }],
});

const sampleTitle = "A support handoff after restart";
const status = (page: Page) => page.locator("#status");
const identifier = (page: Page) => page.locator("#digest");
const detail = (page: Page) => page.getByRole("region", { name: "Selected event" });

async function openApplication(page: Page) {
  const wasmLoaded = page.waitForResponse(response =>
    new URL(response.url()).pathname.endsWith(".wasm") && response.ok());
  const document = await page.goto("./");
  expect(document?.ok()).toBe(true);
  await wasmLoaded;
  await expect(page.getByRole("button", { name: "Load example" })).toBeEnabled();
}

async function loadExample(page: Page) {
  await page.getByRole("button", { name: "Load example" }).click();
  await expect(status(page)).toHaveText("Example loaded.");
  await expect(page.getByRole("heading", { name: sampleTitle })).toBeVisible();
  await expect(identifier(page)).toHaveText(/^[0-9a-f]{12}$/);
}

async function expectFullFrame(page: Page) {
  expect(await page.evaluate(() =>
    document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBe(0);
}

test("loads the real engine and replays a changed retention recipe", async ({ page }, testInfo) => {
  await openApplication(page);
  await expect(page.getByRole("heading", { name: "Replay canvas" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Export replay pack" })).toBeDisabled();
  await loadExample(page);
  const original = await identifier(page).textContent();
  await expect(detail(page).getByRole("heading", { name: "Explain the rollback" })).toBeVisible();
  await expect(detail(page).getByText("All 2 required facts returned")).toBeVisible();
  await expect(detail(page).getByText("handoff / rollback-note · Outside the shortlist")).toBeVisible();

  await page.getByRole("button", { name: /^2 slots,/ }).click();
  await expect(status(page)).toHaveText("Replay accepted.");
  await expect(page.getByLabel("Memory slots")).toHaveValue("2");
  await expect(identifier(page)).not.toHaveText(original ?? "");
  await expect(detail(page).getByText(/required facts missing/)).toHaveCount(2);

  await page.getByRole("button", { name: /^5 slots,/ }).click();
  await expect(identifier(page)).toHaveText(original ?? "");
  await expect(detail(page).getByText("All 2 required facts returned")).toBeVisible();
  await expectFullFrame(page);

  const artifacts = resolve("../evidence/runtime");
  await mkdir(artifacts, { recursive: true });
  const screenshot = resolve(artifacts, `${testInfo.project.name}.png`);
  await page.getByRole("heading", { name: "What survives a restart?" }).scrollIntoViewIfNeeded();
  await page.screenshot({ path: screenshot, fullPage: true, animations: "disabled" });
  await testInfo.attach("product", { path: screenshot, contentType: "image/png" });
});

test("rejects malformed JSON, a huge recipe, and a malformed pack without replacing accepted state", async ({ page }) => {
  await openApplication(page);
  await loadExample(page);
  const original = await identifier(page).textContent();
  await page.getByText("Edit trace JSON", { exact: true }).click();
  const source = page.getByLabel("Trace JSON");
  const sourceText = await source.inputValue();
  const validate = page.getByRole("button", { name: "Validate and replay" });
  await source.fill('{"version":');
  await validate.click();
  await expect(page.getByRole("alert")).toHaveText(/Trace JSON:/);
  await expect(identifier(page)).toHaveText(original ?? "");
  await expect(detail(page).getByRole("heading", { name: "Explain the rollback" })).toBeVisible();

  await source.fill(sourceText);
  await page.getByLabel("Memory slots").fill("65541");
  await validate.click();
  await expect(page.getByRole("alert")).toContainText(/slots|recipe/i);
  await expect(identifier(page)).toHaveText(original ?? "");

  await page.locator("#file").setInputFiles({
    name: "broken.keepset", mimeType: "application/octet-stream", buffer: Buffer.from("damaged"),
  });
  await expect(page.getByRole("alert")).toHaveText(/pack|header|format|snapshot/i);
  await expect(identifier(page)).toHaveText(original ?? "");

  await page.getByLabel("Memory slots").fill("5");
  await validate.click();
  await expect(page.getByRole("alert")).toBeHidden();
  await expect(identifier(page)).toHaveText(original ?? "");

  const literalTitle = '<img src=invalid-keepset-resource onerror="window.keepsetTestExecuted=true">';
  await source.fill(sourceText.replace(JSON.stringify(sampleTitle), JSON.stringify(literalTitle)));
  await validate.click();
  const heading = page.getByRole("heading", { name: literalTitle });
  await expect(heading).toBeVisible();
  await expect(heading.locator("img")).toHaveCount(0);
  await expectFullFrame(page);
});

test("restores an exact replay after reload and from the exported pack on a fresh browser", async ({ page, browser, browserErrors }, testInfo) => {
  await openApplication(page);
  await loadExample(page);
  await page.getByRole("button", { name: /^6 slots,/ }).click();
  const original = await identifier(page).textContent();
  await page.getByRole("button", { name: /^Step \d+, Restart, tick / }).click();
  await expect(detail(page).getByRole("heading", { name: "Restart" })).toBeVisible();
  await expect(detail(page).getByText("5 cards in memory")).toHaveCount(2);
  const savedFile = testInfo.outputPath("replay.keepset");
  const downloaded = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export replay pack" }).click();
  const pack = await downloaded;
  expect(pack.suggestedFilename()).toMatch(/^keepset-[0-9a-f]{12}\.keepset$/);
  await pack.saveAs(savedFile);
  expect((await readFile(savedFile)).byteLength).toBeGreaterThan(100);

  await page.reload();
  await expect(status(page)).toHaveText("Saved replay restored.");
  await expect(identifier(page)).toHaveText(original ?? "");
  await expect(page.getByLabel("Memory slots")).toHaveValue("6");

  const clean = await browser.newPage({
    baseURL: testInfo.project.use.baseURL,
    viewport: page.viewportSize() ?? undefined,
    reducedMotion: "reduce",
  });
  observeBrowserErrors(clean, browserErrors);
  try {
    await openApplication(clean);
    await expect(clean.getByRole("heading", { name: "Replay canvas" })).toBeVisible();
    await clean.locator("#file").setInputFiles(savedFile);
    await expect(status(clean)).toHaveText("Replay pack opened.");
    await expect(identifier(clean)).toHaveText(original ?? "");
    await expect(clean.getByLabel("Memory slots")).toHaveValue("6");
    await expect(detail(clean).getByText("All 2 required facts returned")).toBeVisible();
  } finally {
    await clean.close();
  }
});

test("exports and reimports the actual Avro trace and rejects truncated bytes", async ({ page }, testInfo) => {
  await openApplication(page);
  await loadExample(page);
  const original = await identifier(page).textContent();
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export Avro trace" }).click();
  const archive = await download;
  const file = testInfo.outputPath("trace.avro");
  await archive.saveAs(file);
  const bytes = await readFile(file);
  expect(bytes.length).toBeGreaterThan(100);

  await page.locator("#file").setInputFiles(file);
  await expect(status(page)).toHaveText("Avro trace imported.");
  await expect(identifier(page)).toHaveText(original ?? "");

  await page.locator("#file").setInputFiles({
    name: "truncated.avro", mimeType: "application/octet-stream",
    buffer: bytes.subarray(0, Math.floor(bytes.length / 2)),
  });
  await expect(page.getByRole("alert")).toContainText(/Avro trace/);
  await expect(identifier(page)).toHaveText(original ?? "");
});

test("imports an aggregate RuField handoff and exports a real RuGraph receipt", async ({ page }, testInfo) => {
  await openApplication(page);
  const fieldVersion = "rufield.mfs.v0.1";
  const batch = {
    id: "field-browser",
    title: "Field handoff test",
    observations: [{
      spec_version: fieldVersion, event_id: "zone-count", timestamp_ns: 10,
      sensor: {
        modality: "wifi_csi", vendor: "synthetic", device_id: "fixture-device-id",
        placement: "lab", clock_domain: "test",
      },
      tensor: {
        spec_version: fieldVersion, timestamp_ns: 10, modality: "wifi_csi", axes: ["time"],
        shape: [1], values: [0.1234567], confidence: 0.4, noise_floor: 0.1, privacy_class: "P3",
      },
      observation: { confidence: 0.4, labels: [], privacy_class: "P3" },
      provenance: {
        raw_hash: "synthetic", firmware_hash: "synthetic", model_id: "fixture",
        calibration_id: "fixture", synthetic: true,
      },
    }],
    checks: [{ at_seconds: 1, event_ids: ["zone-count"], id: "lookup", title: "Recover aggregate" }],
  };
  const originalBytes = JSON.stringify(batch);
  const file = page.locator("#file");
  await file.setInputFiles({
    name: "aggregate.rufield", mimeType: "application/json", buffer: Buffer.from(originalBytes),
  });
  await expect(status(page)).toHaveText("RuField trace imported.");
  await expect(page.getByRole("heading", { name: batch.title })).toBeVisible();
  await expect(page.getByText("rufield / zone-count")).toHaveCount(2);
  const canonicalSource = await page.getByLabel("Trace JSON").inputValue();
  expect(canonicalSource).not.toContain("0.1234567");
  expect(canonicalSource).not.toContain("fixture-device-id");

  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export check evidence" }).click();
  const receiptPath = testInfo.outputPath("check-evidence.json");
  await (await download).saveAs(receiptPath);
  await expect(status(page)).toHaveText("Check evidence exported.");
  const evidence: unknown = JSON.parse(await readFile(receiptPath, "utf8"));
  expect(evidence).toEqual([
    expect.stringMatching(/^[0-9a-f]{64}$/),
    {
      keys: { "fact-00": { namespace: "rufield", name: "zone-count" } },
      receipt: expect.objectContaining({
        receipt_hash: expect.stringMatching(/^[0-9a-f]{64}$/),
        output: {
          kind: "decisions",
          items: [expect.objectContaining({ subject: "fact-00", status: "supported" })],
        },
      }),
    },
  ]);

  const original = await identifier(page).textContent();
  await file.setInputFiles({
    name: "non-aggregate.rufield", mimeType: "application/json",
    buffer: Buffer.from(originalBytes.replaceAll('"P3"', '"P2"')),
  });
  await expect(page.getByRole("alert")).toHaveText(/anonymous aggregate/);
  await expect(identifier(page)).toHaveText(original ?? "");
  await expect(page.getByText("rufield / zone-count")).toHaveCount(2);
});

test("supports keyboard focus, navigation and reduced motion", async ({ page }) => {
  await openApplication(page);
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Skip to workspace" })).toBeFocused();
  await page.keyboard.press("Enter");
  await loadExample(page);
  const active = page.locator("#rail [aria-pressed=true]");
  await active.focus();
  const initial = await active.getAttribute("aria-label");
  await page.keyboard.press("ArrowRight");
  await expect(active).toBeFocused();
  await expect(active).not.toHaveAttribute("aria-label", initial ?? "");

  await page.keyboard.press("Home");
  await expect(active).toHaveAttribute("aria-label", /^Step 1,/);
  await expect(active).toBeFocused();
  await expect(page.getByRole("button", { name: "Previous event" })).toBeDisabled();

  await page.keyboard.press("End");
  await expect(active).toHaveAttribute("aria-label", /Advance clock, tick 9/);
  await expect(active).toBeFocused();
  await expect(page.getByRole("button", { name: "Next event" })).toBeDisabled();
  await expect(detail(page).getByText("handoff / temporary-window · Expired")).toHaveCount(2);
  await page.keyboard.press("ArrowLeft");
  await expect(active).toHaveAttribute("aria-label", /Recall the change window/);
  await expect(active).toBeFocused();
  await expect(detail(page).getByText("All 1 required facts returned")).toHaveCount(2);
  expect(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches)).toBe(true);
  const contrast = await page.locator(".score").evaluateAll(scores => scores.map(score => {
    const luminance = (color: string) => {
      const channels = (color.match(/[0-9.]+/g) ?? []).slice(0, 3).map(value => Number(value) / 255);
      return channels.reduce((sum, value, index) => sum + (index === 0 ? .2126 : index === 1 ? .7152 : .0722) *
        (value <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4), 0);
    };
    const style = getComputedStyle(score);
    const a = luminance(style.color);
    const b = luminance(style.backgroundColor);
    return (Math.max(a, b) + .05) / (Math.min(a, b) + .05);
  }));
  expect(contrast).toHaveLength(2);
  for (const ratio of contrast) expect(ratio).toBeGreaterThanOrEqual(4.5);
  await expectFullFrame(page);
});

test("keeps the UI in an explicit error state when the WASM engine cannot initialize", async ({ page }) => {
  let responded = false;
  let releaseRequest = () => {};
  const waitForLoadingAssertion = new Promise<void>(resolve => { releaseRequest = resolve; });
  await page.route(/\.wasm(?:\?.*)?$/, async route => {
    await waitForLoadingAssertion;
    responded = true;
    await route.fulfill({ status: 200, contentType: "application/wasm", body: "deliberately invalid wasm" });
  });
  try {
    await page.goto("./", { waitUntil: "domcontentloaded" });
    await expect(status(page)).toHaveText("Loading the Rust replay engine…");
    await expect(page.getByRole("button", { name: "Load example" })).toBeDisabled();
  } finally {
    releaseRequest();
  }
  await expect(status(page)).toHaveText("The Rust replay engine could not load.");
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(page.getByRole("button", { name: "Load example" })).toBeDisabled();
  expect(responded).toBe(true);
});
