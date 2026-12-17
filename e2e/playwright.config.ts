// The e2e tests of Nova Polis (okf/architecture/testing.md). They run against
// the real server with Postgres; tests/red-list.txt names those that are
// expected to fail until their system is built (scripts/red-list.ts).
import { defineConfig, devices } from '@playwright/test';

const PORT = 8000;
// `polis:serve` beside it (e2e/oberflaechen.spec.ts): the players' port and
// the administration's port of one process (okf/architecture/surfaces.md).
export const SPLIT_PORTS = { game: 8100, admin: 8101 };

// The websocket server: `sockudo` (production, okf/architecture/realtime.md)
// runs beside the tests, in the CI as a service container; without it the
// tests start the development server of the framework (`reverb:start`).
const SOCKET = process.env.POLIS_SOCKET === 'sockudo' ? 'sockudo' : 'reverb';
const SOCKET_PORT = SOCKET === 'sockudo' ? 6001 : 8080;

// A test instance: fast-forward and the seed endpoint on, broadcasts to the
// websocket server. The credentials only pair the local processes; the
// Sockudo service of the CI uses the same three.
const ENV = {
  POLIS_INSTANCE: 'test',
  POLIS_TEST_SEED: 'true',
  BROADCAST_CONNECTION: 'reverb',
  REVERB_APP_ID: 'polis-e2e',
  REVERB_APP_KEY: 'polis-e2e-key',
  REVERB_APP_SECRET: 'polis-e2e-pairing',
  REVERB_HOST: '127.0.0.1',
  REVERB_PORT: String(SOCKET_PORT),
  REVERB_SCHEME: 'http',
};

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
  webServer: [
    ...(SOCKET === 'sockudo'
      ? []
      : [
          {
            command: `cargo run -q -p polis-server -- reverb:start --host=127.0.0.1 --port=${SOCKET_PORT}`,
            cwd: '../server',
            port: SOCKET_PORT,
            env: ENV,
            reuseExistingServer: !process.env.CI,
            timeout: 600_000,
          },
        ]),
    {
      command: 'cargo run -q -p polis-server -- polis:serve',
      cwd: '../server',
      url: `http://127.0.0.1:${SPLIT_PORTS.game}/up`,
      env: {
        ...ENV,
        SERVER_PORT: String(SPLIT_PORTS.game),
        POLIS_ADMIN_PORT: String(SPLIT_PORTS.admin),
        POLIS_ADMIN_URL: `http://127.0.0.1:${SPLIT_PORTS.admin}`,
      },
      reuseExistingServer: !process.env.CI,
      timeout: 600_000,
    },
    {
      command: 'cargo run -q -p polis-server -- serve',
      cwd: '../server',
      url: `http://127.0.0.1:${PORT}/up`,
      env: ENV,
      reuseExistingServer: !process.env.CI,
      timeout: 600_000,
    },
  ],
});
