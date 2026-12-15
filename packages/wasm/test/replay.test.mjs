// 一致性回放（012 任务 1.5）：与 python/tests/test_replay.py 同构的读法——
// corpus/cases/*.jsonl 逐条喂给 wasm 绑定，check_text 与 expected.jsonl 逐字节断言。
// 运行前提：crates/liannu-wasm/pkg 已由 wasm-pack build 产出。
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import init, { Engine, Policy } from '../../../crates/liannu-wasm/pkg/liannu_wasm.js';

const wasmPkgRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const casesDir = path.join(wasmPkgRoot, 'corpus', 'cases');

function loadExpected() {
  const map = {};
  for (const line of readFileSync(path.join(wasmPkgRoot, 'corpus', 'expected.jsonl'), 'utf8').split('\n')) {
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

await init(readFileSync(new URL('../../../crates/liannu-wasm/pkg/liannu_wasm_bg.wasm', import.meta.url)));

const EXPECTED = loadExpected();
const CASES = loadCases();

test(`corpus replay: ${CASES.length} cases byte-identical through wasm`, () => {
  const failures = [];
  const started = process.hrtime.bigint();
  for (const c of CASES) {
    const limits = c.limits ?? {};
    const engine = new Engine(c.dialect, limits.max_depth ?? null, limits.max_length ?? null);
    const policy = new Policy(c.policy ?? null, c.dialect);
    const actual = engine.check_text(c.sql, policy);
    if (actual !== EXPECTED[c.id]) failures.push({ id: c.id, actual, expected: EXPECTED[c.id] });
  }
  const elapsedMs = Number(process.hrtime.bigint() - started) / 1e6;
  if (failures.length > 0) {
    console.error('first 3 mismatches:', JSON.stringify(failures.slice(0, 3), null, 2));
  }
  assert.deepEqual(failures, []);
  assert.equal(Object.keys(EXPECTED).length, CASES.length, 'expected 与 cases 一一对应');
  console.log(`wasm corpus replay: ${CASES.length} cases in ${elapsedMs.toFixed(0)} ms`);
});
