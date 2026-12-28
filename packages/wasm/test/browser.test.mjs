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
import init, { Engine, Policy, mongoText, esText, redisText, milvusText } from '/pkg/liannu_wasm.js';
await init({ module_or_path: '/pkg/liannu_wasm_bg.wasm' });
window.liannu = { Engine, Policy, mongoText, esText, redisText, milvusText };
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

  const server = await startServer(0);
  const address = server.address();
  const baseUrl = `http://127.0.0.1:${address.port}`;
  let browser;
  try {
    browser = await chromium.launch();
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
      const coefficient = '9007199254740993';
      const input = `{"dialect":"postgres","observations":[{"kind":"execution_sample","identity":{"namespace":"x","scope":{"db":"x"},"native_id":"x"},"sql":"SELECT 1","metrics":[{"metric_id":"duration.execution","value":{"coefficient":${coefficient},"scale":0},"unit":"ms","statistic":"sample","temporality":"single","source_field":"elapsed"}]}]}`;
      const workload = new Engine('postgres', null, null);
      const preciseText = workload.workload_text(input);
      let precisionError;
      try {
        workload.workload(input);
      } catch (error) {
        precisionError = { code: error.code, message: error.message };
      }
      return {
        failures,
        count: cases.length,
        ms: performance.now() - started,
        preciseText,
        precisionError,
      };
    }, { cases, expected });

    if (result.failures.length > 0) {
      console.error('first 3 mismatches:', JSON.stringify(result.failures.slice(0, 3)));
    }
    assert.deepEqual(result.failures, []);
    assert.match(result.preciseText, /"coefficient":9007199254740993/);
    assert.equal(result.precisionError?.code, 'input');
    assert.match(result.precisionError?.message ?? '', /JavaScript safe integer range/);
    assert.match(result.precisionError?.message ?? '', /workload_text/);
    assert.equal(result.count, cases.length, '语料数量与 corpus/cases 一致');
    console.log(`browser corpus replay: ${result.count} cases in ${result.ms.toFixed(0)} ms`);
  } finally {
    try {
      await browser?.close();
    } finally {
      await new Promise((resolve, reject) => {
        server.close((error) => error ? reject(error) : resolve());
      });
    }
  }
});

// 四模型语料的浏览器回放（037 任务 3.3）：同源 corpus/{mongo,es,redis,milvus}/
// 经 wasm 绑定文本函数逐字节断言，与 Node/Deno/Bun 三运行时同口径。
test('browser model corpus replay: mongo/es/redis/milvus byte-identical in Chromium', { timeout: 300_000 }, async () => {
  const expected = {};
  const calls = [];
  for (const kind of ['mongo', 'es', 'redis', 'milvus']) {
    for (const line of readFileSync(path.join(repoRoot, 'corpus', kind, 'expected.jsonl'), 'utf8').split('\n')) {
      if (line.trim()) {
        const e = JSON.parse(line);
        expected[`${kind}:${e.id}`] = e.expected;
      }
    }
    for (const line of readFileSync(path.join(repoRoot, 'corpus', kind, 'cases.jsonl'), 'utf8').split('\n')) {
      if (line.trim()) calls.push({ kind, ...JSON.parse(line) });
    }
  }

  const server = await startServer(0);
  const address = server.address();
  const baseUrl = `http://127.0.0.1:${address.port}`;
  let browser;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage();
    await page.goto(baseUrl);
    await page.waitForFunction(() => window.replayReady === true, { timeout: 30_000 });
    const result = await page.evaluate(({ calls, expected }) => {
      const failures = [];
      const started = performance.now();
      for (const c of calls) {
        let actual;
        if (c.kind === 'mongo') actual = window.liannu.mongoText(c.raw, c.product, c.declared_version);
        else if (c.kind === 'es') actual = window.liannu.esText(c.raw, c.product, c.declared_version, c.targets ?? null);
        else if (c.kind === 'redis') actual = window.liannu.redisText(c.raw, c.product, c.declared_version);
        else actual = window.liannu.milvusText(c.raw, c.endpoint, c.product, c.declared_version);
        const key = `${c.kind}:${c.id}`;
        if (actual !== expected[key]) failures.push({ id: key });
      }
      return { failures, count: calls.length, ms: performance.now() - started };
    }, { calls, expected });

    if (result.failures.length > 0) {
      console.error('first 3 mismatches:', JSON.stringify(result.failures.slice(0, 3)));
    }
    assert.deepEqual(result.failures, []);
    assert.equal(result.count, calls.length, '语料数量与四模型 cases 一致');
    console.log(`browser model corpus replay: ${result.count} cases in ${result.ms.toFixed(0)} ms`);
  } finally {
    try {
      await browser?.close();
    } finally {
      await new Promise((resolve, reject) => {
        server.close((error) => error ? reject(error) : resolve());
      });
    }
  }
});
