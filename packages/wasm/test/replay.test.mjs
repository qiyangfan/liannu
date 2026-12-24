// 一致性回放（012 任务 1.5）：与 python/tests/test_replay.py 同构的读法——
// corpus/cases/*.jsonl 逐条喂给 wasm 绑定，check_text 与 expected.jsonl 逐字节断言。
// 运行前提：crates/liannu-wasm/pkg 已由 wasm-pack build 产出。
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import init, {
  Engine,
  Policy,
  formatText,
  mongoText,
  esText,
  redisText,
  milvusText,
  memcachedText,
} from '../../../crates/liannu-wasm/pkg/liannu_wasm.js';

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

await init({
  module_or_path: readFileSync(new URL('../../../crates/liannu-wasm/pkg/liannu_wasm_bg.wasm', import.meta.url)),
});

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

test('formatText newline options match the core and preserve passthrough bytes', () => {
  const explicit = JSON.parse(formatText('select 1', 'postgres', { newline: 'crlf' }));
  assert.deepEqual(explicit, {
    status: 'formatted',
    text: 'SELECT 1\r\n',
    changed: true,
  });

  const sql = 'select 1;\nCREATE TABLE t (\r\n  id INT\r\n);\nselect 2';
  const auto = JSON.parse(formatText(sql, 'postgres', { newline: 'auto' }));
  assert.deepEqual(auto, {
    status: 'formatted',
    text: 'SELECT 1;\n\nCREATE TABLE t (\r\n  id INT\r\n);\n\nSELECT 2\n',
    changed: true,
  });
});

// ── 审核语料回放（017 任务 5.5）：advisory 段与 perf-expected.jsonl 逐字节一致 ──
const PERF_CASES = (() => {
  const text = readFileSync(path.join(wasmPkgRoot, 'corpus', 'advisory', 'perf-cases.jsonl'), 'utf8');
  return text.split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
})();
const PERF_EXPECTED = (() => {
  const map = {};
  const text = readFileSync(path.join(wasmPkgRoot, 'corpus', 'advisory', 'perf-expected.jsonl'), 'utf8');
  for (const line of text.split('\n').filter((l) => l.trim())) {
    const e = JSON.parse(line);
    map[e.id] = e.expected;
  }
  return map;
})();

test('perf advisory corpus replay（审核段逐字节一致）', async () => {
  assert.equal(PERF_CASES.length, Object.keys(PERF_EXPECTED).length);
  for (const c of PERF_CASES) {
    const engine = new Engine(c.dialect, null, null);
    const policy = new Policy(null, c.dialect);
    const analysis = JSON.parse(engine.analyze_text(c.sql, policy, c.catalog ?? null));
    const actual = JSON.stringify(analysis.advisory);
    assert.equal(actual, PERF_EXPECTED[c.id], `advisory mismatch for ${c.id}`);
  }
});


// ── 计划分析语料回放（018 任务 3.5）：corpus/plans/ 的样例经 wasm 绑定与
// Rust 内核输出逐字节一致（跨入口一致性契约）。带 plan003_ratio_min 的样例
// 依赖内核 PlanOptions（绑定面不暴露阈值配置），跨入口回放跳过。

const PLAN_CASES = readFileSync(path.join(wasmPkgRoot, 'corpus', 'plans', 'cases.jsonl'), 'utf8')
  .split('\n')
  .filter((l) => l.trim())
  .map((l) => JSON.parse(l));
const PLAN_EXPECTED = (() => {
  const map = {};
  for (const line of readFileSync(path.join(wasmPkgRoot, 'corpus', 'plans', 'expected.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) {
      const e = JSON.parse(line);
      map[e.id] = e.expected;
    }
  }
  return map;
})();
const PLAN_CROSS_ENTRY_CASES = PLAN_CASES.filter((c) => !c.plan003_ratio_min);

test(`plan corpus replay: ${PLAN_CROSS_ENTRY_CASES.length} cases byte-identical through wasm explain`, () => {
  const engine = new Engine('postgres', null, null); // 方言在信封里，引擎只承载构造
  const failures = [];
  for (const c of PLAN_CROSS_ENTRY_CASES) {
    const engineForCase = new Engine(c.dialect, null, null);
    const planInput = {
      dialect: c.dialect,
      format_id: c.format_id,
      source_kind: c.source_kind,
      payload: c.payload,
    };
    if (c.product_version !== undefined && c.product_version !== null) {
      planInput.product_version = c.product_version;
    }
    const actual = engineForCase.explain_text(planInput);
    if (actual !== PLAN_EXPECTED[c.id]) {
      failures.push({ id: c.id, actual: actual.slice(0, 160), expected: PLAN_EXPECTED[c.id].slice(0, 160) });
    }
  }
  if (failures.length > 0) {
    console.error('first 3 mismatches:', JSON.stringify(failures.slice(0, 3), null, 2));
  }
  assert.deepEqual(failures, []);
});

test('interpret 返回 interpretation/1 且 explain 只吃计划信封', () => {
  const engine = new Engine('postgres', null, null);
  const policy = new Policy(null, 'postgres');
  const report = JSON.parse(engine.interpret_text('SELECT pg_sleep(1)', policy, null));
  assert.equal(report.contract_version, 'interpretation/1');
  assert.ok(report.findings.some((f) => f.code === 'FORBIDDEN_FUNC'));
  assert.throws(() => engine.explain_text('SELECT pg_sleep(1)'), /plan input/, 'SQL 文本不是计划输入信封');
});

// ── 工作负载语料回放（019：workload-analysis/1 的 WASM 侧）──
const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const WL_DIR = path.join(repoRoot, 'corpus', 'workload');
const wlCases = [];
for (const line of readFileSync(path.join(WL_DIR, 'cases.jsonl'), 'utf8').split('\n')) {
  if (line.trim()) wlCases.push(JSON.parse(line));
}
const wlExpected = {};
for (const line of readFileSync(path.join(WL_DIR, 'expected.jsonl'), 'utf8').split('\n')) {
  if (line.trim()) {
    const row = JSON.parse(line);
    wlExpected[row.id] = row.expected;
  }
}
for (const c of wlCases) {
  test(`workload corpus replay: ${c.id}`, () => {
    const engine = new Engine(c.dialect, null, null);
    const actual = engine.workload_text(c.input);
    assert.equal(actual, wlExpected[c.id], `workload case ${c.id} 与冻结期望不一致`);
  });
}

// ── 标识符匹配对抗语料回放（023：统一分析十入口的 WASM 侧）──
const IDN_DIR = path.join(repoRoot, 'corpus', 'identifiers');
const idnCases = [];
for (const line of readFileSync(path.join(IDN_DIR, 'cases.jsonl'), 'utf8').split('\n')) {
  if (line.trim()) idnCases.push(JSON.parse(line));
}
const idnExpected = {};
for (const line of readFileSync(path.join(IDN_DIR, 'expected.jsonl'), 'utf8').split('\n')) {
  if (line.trim()) {
    const row = JSON.parse(line);
    idnExpected[row.id] = row.expected;
  }
}
assert.ok(idnCases.length >= 28, '每方言至少 2 案的矩阵下限');
assert.equal(Object.keys(idnExpected).length, idnCases.length);
for (const c of idnCases) {
  test(`identifiers corpus replay: ${c.id}`, () => {
    const engine = new Engine(c.dialect, null, null);
    const policy = new Policy(null, c.dialect);
    const actual = engine.analyze_text(c.sql, policy, JSON.stringify(c.catalog));
    assert.equal(actual, idnExpected[c.id], `identifiers case ${c.id} 与冻结期望不一致`);
  });
}

// 045：五模型向量回放（wasm 绑定）——与各模型冻结语料逐字节一致。
function loadModelCases(kind) {
  const dir = path.join(repoRoot, 'corpus', kind);
  const cases = [];
  for (const line of readFileSync(path.join(dir, 'cases.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) cases.push(JSON.parse(line));
  }
  const expected = {};
  for (const line of readFileSync(path.join(dir, 'expected.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) {
      const e = JSON.parse(line);
      expected[e.id] = e.expected;
    }
  }
  return { cases, expected };
}

test('mongo corpus replays byte identical over wasm binding', () => {
  const { cases, expected } = loadModelCases('mongo');
  for (const c of cases) {
    assert.equal(mongoText(c.raw, c.product, c.declared_version), expected[c.id], `${c.id} mongo 不一致`);
  }
});

test('es corpus replays byte identical over wasm binding', () => {
  const { cases, expected } = loadModelCases('es');
  for (const c of cases) {
    assert.equal(
      esText(c.raw, c.product, c.declared_version, c.targets ?? null),
      expected[c.id],
      `${c.id} es 不一致`,
    );
  }
});

test('redis corpus replays byte identical over wasm binding', () => {
  const { cases, expected } = loadModelCases('redis');
  for (const c of cases) {
    const actual = redisText(c.raw, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} redis 不一致`);
  }
});

test('milvus corpus replays byte identical over wasm binding', () => {
  const { cases, expected } = loadModelCases('milvus');
  for (const c of cases) {
    assert.equal(milvusText(c.raw, c.endpoint, c.product, c.declared_version), expected[c.id], `${c.id} milvus 不一致`);
  }
});

test('memcached corpus replays byte identical over wasm binding', () => {
  const { cases, expected } = loadModelCases('memcached');
  for (const c of cases) {
    const actual = memcachedText(c.raw, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} memcached 不一致`);
  }
});
