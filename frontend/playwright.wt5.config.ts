import { defineConfig } from "@playwright/test";

// WT5 (round 2): mobile 360px + keyboard and permission checks against a
// locally seeded hub. Separate from playwright.dashboard.config.ts so the
// owner's `test:dashboard` suite (testMatch "*.spec.ts") is untouched: this
// config matches only the "*.e2e.ts" files.
export const port = Number(process.env.PAYMUX_E2E_PORT ?? 8094);

export default defineConfig({
  testDir: "./dashboard/e2e",
  testMatch: "*.e2e.ts",
  fullyParallel: false,
  workers: 1,
  timeout: 60_000,
  use: {
    baseURL: `http://127.0.0.1:${port}`,
    trace: "retain-on-failure",
    launchOptions: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE
      ? { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE }
      : {},
  },
  globalSetup: "./dashboard/e2e/global-setup.ts",
});
