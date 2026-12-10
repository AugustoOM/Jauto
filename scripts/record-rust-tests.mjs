// rust-anything 5.2.0 can record a failing suite and still exit successfully.
// Preserve the actual test exit status separately for verify-rust-boundaries.ps1.
import { spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';

const [packageName, statusPath] = process.argv.slice(2);
if (!['@jauto/core', '@jauto/simulator', '@jauto/jff'].includes(packageName) || !statusPath) {
  throw new Error('Expected a migration package and a test status path');
}
const args = ['--filter', packageName, 'test'];
const result =
  process.platform === 'win32'
    ? spawnSync('cmd.exe', ['/d', '/c', 'pnpm', ...args], { stdio: 'inherit' })
    : spawnSync('pnpm', args, { stdio: 'inherit' });
const status = result.status ?? 1;
writeFileSync(statusPath, String(status));
if (result.error) console.error(result.error.message);
process.exitCode = status;
