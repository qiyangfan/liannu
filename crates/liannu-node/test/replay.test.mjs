// 一致性回放（012 任务 4.6）：与 python/tests/test_replay.py 同构的读法——
// corpus/cases/*.jsonl 逐条喂给 napi 绑定，check_text 与 expected.jsonl 逐字节断言。
// 运行：node --test test/replay.test.mjs（crates/liannu-node/，前提 index.js 已由 napi build 产出；
// node 24 的 --test 不收裸目录，一律显式文件路径）
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { Engine, Policy, formatAsync } from '../index.js';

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

// 评审回归（2026-12-15）：与 wasm 绑定的契约对齐——JSON 文本入参、未知方言
// 不静默回落、非正整数 max_length 显式拒绝。
test('Policy 接受 JSON 文本形态（与 wasm 绑定同构）', () => {
  const p = new Policy('{"forbidden_functions":["pg_sleep"]}', 'postgres');
  const blocked = JSON.parse(new Engine('postgres', null, null).check_text('SELECT pg_sleep(1)', p));
  assert.equal(blocked.verdict, 'BLOCKED');
  assert.throws(() => new Policy('{"not json', 'postgres'), /not valid JSON/);
  assert.doesNotThrow(() => new Policy(null, 'postgres'));
});

test('目录参数接受 JSON 文本形态', () => {
  const engine = new Engine('postgres', null, null);
  const policy = new Policy(null, 'postgres');
  const catalog = {
    version: 1,
    dialect: 'postgres',
    case_sensitive: false,
    default_schema: 'public',
    search_path: ['public'],
    schemas: [],
  };
  // JSON 文本与 JS 对象两种形态产出逐字节一致。
  const asText = engine.analyze_text('SELECT 1', policy, JSON.stringify(catalog));
  const asObject = engine.analyze_text('SELECT 1', policy, catalog);
  assert.equal(asText, asObject);
  assert.throws(
    () => engine.analyze_text('SELECT 1', policy, '{oops'),
    /not valid JSON/,
  );
});

test('format_async 对未知方言在入队即拒绝（不静默回落）', () => {
  // napi 的 Result 返回在 JS 侧是同步 throw。
  assert.throws(() => formatAsync('SELECT 1', 'db2', null), /unknown dialect/);
  assert.doesNotThrow(() => formatAsync('SELECT 1', 'postgres', null));
});

test('max_length 非正整数显式拒绝（不静默截断）', () => {
  assert.throws(() => new Engine('postgres', null, 3.7), /positive integer/);
  assert.throws(() => new Engine('postgres', null, 0), /positive integer/);
  assert.throws(() => new Engine('postgres', null, -5), /positive integer/);
});
