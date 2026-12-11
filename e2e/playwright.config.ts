// The e2e tests of Nova Polis (okf/architecture/testing.md). They run against
// the real server with Postgres; tests/red-list.txt names those that are
// expected to fail until their system is built (scripts/red-list.ts).
import { defineConfig, devices } from '@playwright/test';

const PORT = 8000;

export default defineConfig({
  testDir: '.',
  outputDir: '../test-results',
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: 0,
  // A red test fails at its first missing step; it must not wait long for it.
  timeout: 15_000,
  expect: { timeout: 3_000 },
  reporter: [['list'], ['json', { outputFile: '../reports/e2e.json' }]],
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    locale: 'de-DE',
    timezoneId: 'Europe/Berlin',
    trace: 'off',
  },
  projects: [{ name: 'desktop', use: { ...devices['Desktop Chrome'] } }],
  webServer: {
    command: 'cargo run -q -p polis-server -- serve',
    cwd: '../server',
    url: `http://127.0.0.1:${PORT}/up`,
    reuseExistingServer: !process.env.CI,
    timeout: 600_000,
  },
});
