// 一致性回放（012 任务 4.6）：与 python/tests/test_replay.py 同构的读法——
// corpus/cases/*.jsonl 逐条喂给 napi 绑定，check_text 与 expected.jsonl 逐字节断言。
// 运行：node --test test/（crates/liannu-node/，前提 index.js 已由 napi build 产出）
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { Engine, Policy } from '../index.js';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const casesDir = path.join(repoRoot, 'corpus', 'cases');

function loadExpected() {
  const map = {};
  for (const line of readFileSync(path.join(repoRoot, 'corpus', 'expected.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) {
      const e = JSON.parse(line);
      map[e.id] = e.expected;
    }
  }
  return map;
}

function loadCases() {
  const cases = [];
  for (const name of readdirSync(casesDir).sort()) {
    if (!name.endsWith('.jsonl')) continue;
    for (const line of readFileSync(path.join(casesDir, name), 'utf8').split('\n')) {
      if (line.trim()) cases.push(JSON.parse(line));
    }
  }
  return cases;
}

const EXPECTED = loadExpected();
const CASES = loadCases();

test(`corpus replay: ${CASES.length} cases byte-identical through napi`, () => {
  const failures = [];
  const started = process.hrtime.bigint();
  for (const c of CASES) {
    const limits = c.limits ?? {};
    const engine = new Engine(c.dialect, limits.max_depth ?? null, limits.max_length ?? null);
    const policy = new Policy(c.policy ?? null, c.dialect);
    const actual = engine.check_text(c.sql, policy);
    if (actual !== EXPECTED[c.id]) failures.push({ id: c.id, actual: actual.slice(0, 120), expected: EXPECTED[c.id].slice(0, 120) });
  }
  const elapsedMs = Number(process.hrtime.bigint() - started) / 1e6;
  if (failures.length > 0) {
    console.error('first 3 mismatches:', JSON.stringify(failures.slice(0, 3), null, 2));
  }
  assert.deepEqual(failures, []);
  assert.equal(Object.keys(EXPECTED).length, CASES.length, 'expected 与 cases 一一对应');
  console.log(`napi corpus replay: ${CASES.length} cases in ${elapsedMs.toFixed(0)} ms`);
});

test('异步方法与同步方法结果逐字节一致（抽样 64 条）', async () => {
  const sample = CASES.filter((c) => c.dialect === 'postgres' || c.dialect === 'mysql').slice(0, 64);
  for (const c of sample) {
    const engine = new Engine(c.dialect, c.limits?.max_depth ?? null, c.limits?.max_length ?? null);
    const policy = new Policy(c.policy ?? null, c.dialect);
    const syncText = engine.check_text(c.sql, policy);
    const asyncText = await engine.check_async(c.sql, policy);
    assert.equal(asyncText, syncText, `async !== sync @ ${c.id}`);
  }
});
