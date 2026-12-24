import { defineConfig, devices } from "@playwright/test";

const previewURL = "http://127.0.0.1:4175/";
const liveURL = process.env.KEEPSET_TEST_URL;

export default defineConfig({
  testDir: "./tests",
  testMatch: "**/*.spec.ts",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  workers: 2,
  reporter: [["list"], ["json", { outputFile: "../evidence/runtime/playwright.json" }]],
  use: {
    baseURL: liveURL ?? previewURL,
    contextOptions: { reducedMotion: "reduce" },
    screenshot: "only-on-failure",
    trace: "retain-on-failure",
  },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"], viewport: { width: 1440, height: 1000 } } },
    { name: "mobile", use: { ...devices["Pixel 7"], defaultBrowserType: "chromium" } },
  ],
  webServer: liveURL ? undefined : {
    command: "npm exec -- vite preview --host 127.0.0.1 --port 4175 --strictPort",
    url: previewURL,
    reuseExistingServer: false,
  },
});
