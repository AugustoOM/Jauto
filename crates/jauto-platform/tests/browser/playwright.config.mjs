import { defineConfig } from '@playwright/test';
import { fileURLToPath } from 'node:url';
export default defineConfig({
  testDir: '.',
  testMatch: 'platform.spec.mjs',
  fullyParallel: false,
  workers: 1,
  outputDir: 'test-results',
  reporter: [
    ['list'],
    [
      'json',
      {
        outputFile: fileURLToPath(
          new URL('../../../../rust/.bridge-check/phase4-browser-results.json', import.meta.url),
        ),
      },
    ],
  ],
  use: { baseURL: 'http://127.0.0.1:4179', acceptDownloads: true },
  webServer: {
    command: 'node scripts/serve-platform-smoke.mjs',
    cwd: process.cwd(),
    url: 'http://127.0.0.1:4179',
    reuseExistingServer: false,
  },
});
