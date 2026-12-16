// 浏览器回放（012 任务 1.7）：headless Chromium 里跑同一份语料，逐字节断言。
// 夹具页只伺服 wasm 胶水（同源）；语料经 page.evaluate 注入，不出网络。
// 运行：node --test packages/wasm/test/browser.test.mjs（前提 pkg 已构建、chromium 已安装）
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import http from 'node:http';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { chromium } from 'playwright';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const pkgDir = path.join(repoRoot, 'crates', 'liannu-wasm', 'pkg');

const FIXTURE_HTML = `<!doctype html><html><body><script type="module">
import init, { Engine, Policy } from '/pkg/liannu_wasm.js';
await init('/pkg/liannu_wasm_bg.wasm');
window.liannu = { Engine, Policy };
window.replayReady = true;
</script></body></html>`;

function startServer(port) {
  const server = http.createServer((req, res) => {
    if (req.url === '/') {
      res.writeHead(200, { 'content-type': 'text/html' });
      res.end(FIXTURE_HTML);
      return;
    }
    if (req.url.startsWith('/pkg/')) {
      const file = path.join(pkgDir, path.basename(req.url));
      try {
        const type = file.endsWith('.wasm') ? 'application/wasm' : 'text/javascript';
        res.writeHead(200, { 'content-type': type });
        res.end(readFileSync(file));
      } catch {
        res.writeHead(404).end();
      }
      return;
    }
    res.writeHead(404).end();
  });
  return new Promise((resolve) => server.listen(port, () => resolve(server)));
}

test('browser corpus replay: corpus byte-identical in Chromium', { timeout: 300_000 }, async () => {
  const server = await startServer(0);
  const address = server.address();
  const baseUrl = `http://127.0.0.1:${address.port}`;

  // 语料在 Node 侧装载，整包注入页面
  const expected = {};
  for (const line of readFileSync(path.join(repoRoot, 'corpus', 'expected.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) {
      const e = JSON.parse(line);
      expected[e.id] = e.expected;
    }
  }
  const cases = [];
  const { readdirSync } = await import('node:fs');
  for (const name of readdirSync(path.join(repoRoot, 'corpus', 'cases')).sort()) {
    if (!name.endsWith('.jsonl')) continue;
    for (const line of readFileSync(path.join(repoRoot, 'corpus', 'cases', name), 'utf8').split('\n')) {
      if (line.trim()) cases.push(JSON.parse(line));
    }
  }

  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(baseUrl);
    await page.waitForFunction(() => window.replayReady === true, { timeout: 30_000 });
    const result = await page.evaluate(({ cases, expected }) => {
      const { Engine, Policy } = window.liannu;
      const failures = [];
      const started = performance.now();
      for (const c of cases) {
        const limits = c.limits ?? {};
        const engine = new Engine(c.dialect, limits.max_depth ?? null, limits.max_length ?? null);
        const policy = new Policy(c.policy ?? null, c.dialect);
        const actual = engine.check_text(c.sql, policy);
        if (actual !== expected[c.id]) failures.push({ id: c.id });
      }
      return { failures, count: cases.length, ms: performance.now() - started };
    }, { cases, expected });

    if (result.failures.length > 0) {
      console.error('first 3 mismatches:', JSON.stringify(result.failures.slice(0, 3)));
    }
    assert.deepEqual(result.failures, []);
    assert.equal(result.count, cases.length, '语料数量与 corpus/cases 一致');
    console.log(`browser corpus replay: ${result.count} cases in ${result.ms.toFixed(0)} ms`);
  } finally {
    await browser.close();
    server.close();
  }
});
