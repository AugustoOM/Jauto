import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
const root = new URL('../crates/jauto-platform/tests/browser/', import.meta.url);
const allowed = new Set([
  '/',
  '/index.html',
  '/pixel.png',
  '/pkg/web_smoke.js',
  '/pkg/web_smoke_bg.wasm',
]);
createServer(async (req, res) => {
  const path = new URL(req.url, 'http://localhost').pathname;
  if (!allowed.has(path)) {
    res.writeHead(404).end();
    return;
  }
  try {
    const data = await readFile(new URL(path === '/' ? 'index.html' : path.slice(1), root));
    res
      .writeHead(200, {
        'Content-Type': path.endsWith('.wasm')
          ? 'application/wasm'
          : path.endsWith('.js')
            ? 'text/javascript'
            : path.endsWith('.png')
              ? 'image/png'
              : 'text/html; charset=utf-8',
        'Cache-Control': 'no-store',
      })
      .end(data);
  } catch {
    res.writeHead(500).end('Build the WASM example before running browser tests');
  }
}).listen(4179, '127.0.0.1');
