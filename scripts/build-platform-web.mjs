import { spawnSync } from 'node:child_process';
for (const [command, args] of [
  [
    'cargo',
    [
      'build',
      '-p',
      'jauto-platform',
      '--example',
      'web_smoke',
      '--target',
      'wasm32-unknown-unknown',
      '--release',
    ],
  ],
  [
    'wasm-bindgen',
    [
      'target/wasm32-unknown-unknown/release/examples/web_smoke.wasm',
      '--target',
      'web',
      '--out-dir',
      'crates/jauto-platform/tests/browser/pkg',
    ],
  ],
]) {
  const result = spawnSync(command, args, { stdio: 'inherit' });
  if (result.error) console.error(result.error.message);
  if (result.status !== 0) process.exit(result.status ?? 1);
}
