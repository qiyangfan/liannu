// 一致性回放（012 任务 4.6）：与 python/tests/test_replay.py 同构的读法——
// corpus/cases/*.jsonl 逐条喂给 napi 绑定，check_text 与 expected.jsonl 逐字节断言。
// 运行：node --test test/replay.test.mjs（crates/liannu-node/，前提 index.js 已由 napi build 产出；
// node 24 的 --test 不收裸目录，一律显式文件路径）
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  Engine,
  Policy,
  formatAsync,
  esAsync,
  esText,
  memcached,
  memcachedAsync,
  memcachedText,
  milvusAsync,
  milvusText,
  mongoAsync,
  mongoText,
  redisAsync,
  redisText,
} from '../index.js';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const casesDir = path.join(repoRoot, 'corpus', 'cases');
const nodePackageDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

test('published type entry matches the generated NAPI declaration', () => {
  const manifest = JSON.parse(readFileSync(path.join(nodePackageDir, 'package.json'), 'utf8'));
  assert.equal(manifest.types, 'binding.d.ts');
  assert.ok(manifest.files.includes(manifest.types));
  assert.ok(manifest.scripts.build.includes(`--dts ${manifest.types}`));
});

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

test('format_async newline options match the core and preserve passthrough bytes', async () => {
  const explicit = await formatAsync('select 1', 'postgres', { newline: 'crlf' });
  assert.equal(
    explicit,
    JSON.stringify({ status: 'formatted', text: 'SELECT 1\r\n', changed: true }),
  );

  const sql = 'select 1;\nCREATE TABLE t (\r\n  id INT\r\n);\nselect 2';
  const auto = await formatAsync(sql, 'postgres', { newline: 'auto' });
  assert.equal(
    auto,
    JSON.stringify({
      status: 'formatted',
      text: 'SELECT 1;\n\nCREATE TABLE t (\r\n  id INT\r\n);\n\nSELECT 2\n',
      changed: true,
    }),
  );
});

test('max_length 非正整数显式拒绝（不静默截断）', () => {
  assert.throws(() => new Engine('postgres', null, 3.7), /positive integer/);
  assert.throws(() => new Engine('postgres', null, 0), /positive integer/);
  assert.throws(() => new Engine('postgres', null, -5), /positive integer/);
});

// ── 审核语料回放（017 任务 5.5）：advisory 段与 perf-expected.jsonl 逐字节一致 ──
const PERF_CASES = (() => {
  const text = readFileSync(path.join(repoRoot, 'corpus', 'advisory', 'perf-cases.jsonl'), 'utf8');
  return text.split('\n').filter((l) => l.trim()).map((l) => JSON.parse(l));
})();
const PERF_EXPECTED = (() => {
  const map = {};
  const text = readFileSync(path.join(repoRoot, 'corpus', 'advisory', 'perf-expected.jsonl'), 'utf8');
  for (const line of text.split('\n').filter((l) => l.trim())) {
    const e = JSON.parse(line);
    map[e.id] = e.expected;
  }
  return map;
})();

test('perf advisory corpus replay（审核段逐字节一致）', () => {
  assert.equal(PERF_CASES.length, Object.keys(PERF_EXPECTED).length);
  for (const c of PERF_CASES) {
    const engine = new Engine(c.dialect, null, null);
    const policy = new Policy(null, c.dialect);
    const analysis = JSON.parse(engine.analyze_text(c.sql, policy, c.catalog ?? null));
    const actual = JSON.stringify(analysis.advisory);
    assert.equal(actual, PERF_EXPECTED[c.id], `advisory mismatch for ${c.id}`);
  }
});


// ── 计划分析语料回放（018 任务 3.5）：corpus/plans/ 的样例经 napi 绑定与
// Rust 内核输出逐字节一致（阈值随 PlanInput 信封传入）。

const PLAN_CASES = readFileSync(path.join(repoRoot, 'corpus', 'plans', 'cases.jsonl'), 'utf8')
  .split('\n')
  .filter((l) => l.trim())
  .map((l) => JSON.parse(l));
const PLAN_EXPECTED = (() => {
  const map = {};
  for (const line of readFileSync(path.join(repoRoot, 'corpus', 'plans', 'expected.jsonl'), 'utf8').split('\n')) {
    if (line.trim()) {
      const e = JSON.parse(line);
      map[e.id] = e.expected;
    }
  }
  return map;
})();

test(`plan corpus replay: ${PLAN_CASES.length} cases byte-identical through napi explain`, () => {
  const failures = [];
  for (const c of PLAN_CASES) {
    const engine = new Engine(c.dialect, null, null);
    const planInput = {
      dialect: c.dialect,
      format_id: c.format_id,
      source_kind: c.source_kind,
      payload: c.payload,
    };
    if (c.product_version !== undefined && c.product_version !== null) {
      planInput.product_version = c.product_version;
    }
    if (c.plan003_ratio_min !== undefined) {
      planInput.plan003_ratio_min = c.plan003_ratio_min;
    }
    const actual = engine.explain_text(planInput);
    const want = PLAN_EXPECTED[c.id];
    if (actual !== want) {
      failures.push({ id: c.id, actual: actual.slice(0, 160), expected: want ? want.slice(0, 160) : '<missing>' });
    }
  }
  if (failures.length > 0) {
    console.error('first 3 mismatches:', JSON.stringify(failures.slice(0, 3), null, 2));
  }
  assert.deepEqual(failures, []);
});

test('interpret 返回 interpretation/1 且旧语义 explain 方法不复存在（SQL 形态）', () => {
  const engine = new Engine('postgres', null, null);
  const policy = new Policy(null, 'postgres');
  const report = engine.interpret_text('SELECT pg_sleep(1)', policy, null);
  const parsed = JSON.parse(report);
  assert.equal(parsed.contract_version, 'interpretation/1');
  assert.ok(parsed.findings.some((f) => f.code === 'FORBIDDEN_FUNC'));
  assert.throws(() => engine.explain_text('SELECT pg_sleep(1)'), /plan input/, 'SQL 文本不是计划输入信封');
});

// ── 工作负载语料回放（019：workload-analysis/1 的 Node 侧）──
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
    const engine = new Engine(c.dialect);
    const actual = engine.workload_text(c.input);
    assert.equal(actual, wlExpected[c.id], `workload case ${c.id} 与冻结期望不一致`);
  });
}

test('workload object rejects decimal coefficients outside the JavaScript safe integer range', () => {
  const coefficient = '9007199254740993';
  const input = `{"dialect":"postgres","observations":[{"kind":"execution_sample","identity":{"namespace":"x","scope":{"db":"x"},"native_id":"x"},"sql":"SELECT 1","metrics":[{"metric_id":"duration.execution","value":{"coefficient":${coefficient},"scale":0},"unit":"ms","statistic":"sample","temporality":"single","source_field":"elapsed"}]}]}`;
  const engine = new Engine('postgres');

  assert.match(engine.workload_text(input), new RegExp(`"coefficient":${coefficient}`));
  assert.throws(
    () => engine.workload(input),
    (error) => {
      assert.equal(error.code, 'input');
      assert.match(error.message, /JavaScript safe integer range/);
      assert.match(error.message, /workload_text/);
      return true;
    },
  );
});

// ── 标识符匹配对抗语料回放（023：统一分析十入口的 Node 侧）──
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

// 037：四模型向量回放——绑定输出与各模型冻结语料逐字节一致。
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

test('mongo corpus replays byte identical over node binding', () => {
  const { cases, expected } = loadModelCases('mongo');
  for (const c of cases) {
    const actual = mongoText(c.raw, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} mongo 不一致`);
  }
});

test('es corpus replays byte identical over node binding', () => {
  const { cases, expected } = loadModelCases('es');
  for (const c of cases) {
    const actual = esText(c.raw, c.product, c.declared_version, c.targets ?? null);
    assert.equal(actual, expected[c.id], `${c.id} es 不一致`);
  }
});

test('redis corpus replays byte identical over node binding', () => {
  const { cases, expected } = loadModelCases('redis');
  for (const c of cases) {
    const actual = redisText(c.raw, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} redis 不一致`);
  }
});

test('milvus corpus replays byte identical over node binding', () => {
  const { cases, expected } = loadModelCases('milvus');
  for (const c of cases) {
    const actual = milvusText(c.raw, c.endpoint, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} milvus 不一致`);
  }
});

test('memcached corpus replays byte identical over node binding', () => {
  const { cases, expected } = loadModelCases('memcached');
  for (const c of cases) {
    const actual = memcachedText(c.raw, c.product, c.declared_version);
    assert.equal(actual, expected[c.id], `${c.id} memcached 不一致`);
    assert.deepEqual(
      memcached(c.raw, c.product, c.declared_version),
      JSON.parse(expected[c.id]),
      `${c.id} memcached object differs`,
    );
  }
});

test('non-SQL model async methods match synchronous canonical output', async () => {
  const mongo = loadModelCases('mongo').cases[0];
  assert.equal(
    await mongoAsync(mongo.raw, mongo.product, mongo.declared_version),
    mongoText(mongo.raw, mongo.product, mongo.declared_version),
  );

  const es = loadModelCases('es').cases[0];
  assert.equal(
    await esAsync(es.raw, es.product, es.declared_version, es.targets ?? null),
    esText(es.raw, es.product, es.declared_version, es.targets ?? null),
  );

  const redis = loadModelCases('redis').cases[0];
  assert.equal(
    await redisAsync(redis.raw, redis.product, redis.declared_version),
    redisText(redis.raw, redis.product, redis.declared_version),
  );

  const milvus = loadModelCases('milvus').cases[0];
  assert.equal(
    await milvusAsync(milvus.raw, milvus.endpoint, milvus.product, milvus.declared_version),
    milvusText(milvus.raw, milvus.endpoint, milvus.product, milvus.declared_version),
  );

  const memcached = loadModelCases('memcached').cases[0];
  assert.equal(
    await memcachedAsync(memcached.raw, memcached.product, memcached.declared_version),
    memcachedText(memcached.raw, memcached.product, memcached.declared_version),
  );
});
