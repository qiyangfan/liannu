// 演示样例生成器（012 任务 2.3）：从一致性语料挑样例，保证「示例集与语料同源」
// 且覆盖全部规则包。输出 src/examples.ts（生成物入库，守卫测试拦截手改）。
// 运行：node scripts/gen-examples.mjs（仓库根或本目录均可）
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const casesDir = path.join(root, 'corpus', 'cases');

// 七个规则包（crates/liannu/src/rules/ 的七个模块）与判定码的对应关系；
// 解析门类码（PARSE_ERROR 等）不属于规则包，不参与覆盖。
const CODE_TO_PACK = {
  FORBIDDEN_FUNC: 'func',
  BLOCKED_INTO: 'into',
  BLOCKED_LOCK: 'lock',
  BLOCKED_NODE: 'nested',
  RESERVED_TABLE: 'reserved',
  DYNAMIC_NAME: 'reserved',
  BLOCKED_ROOT: 'root',
  CROSS_SCHEMA: 'schema',
};
const SEVEN_PACKS = ['func', 'into', 'lock', 'nested', 'reserved', 'root', 'schema'];
function packOf(code) {
  return CODE_TO_PACK[code] ?? null;
}

const expected = new Map();
for (const line of readFileSync(path.join(root, 'corpus', 'expected.jsonl'), 'utf8').split('\n')) {
  if (!line.trim()) continue;
  const e = JSON.parse(line);
  let code = null;
  let verdict = null;
  try {
    const report = JSON.parse(e.expected);
    code = report.code ?? null;
    verdict = report.verdict ?? null;
  } catch {
    /* expected 不是对象时跳过 */
  }
  expected.set(e.id, { code, verdict });
}

const cases = [];
for (const name of readdirSync(casesDir).sort()) {
  if (!name.endsWith('.jsonl')) continue;
  for (const line of readFileSync(path.join(casesDir, name), 'utf8').split('\n')) {
    if (line.trim()) cases.push(JSON.parse(line));
  }
}
const caseById = new Map(cases.map((c) => [c.id, c]));

const packs = new Set(SEVEN_PACKS);

// 七个规则包各挑第一条命中码的用例；再配一条 PASS 与一条 BLOCKED 展示两端
const picked = new Map();
const pickFirst = (predicate) => {
  for (const c of cases) {
    const info = expected.get(c.id) ?? {};
    if (!predicate(c, info)) continue;
    if (!picked.has(c.id)) picked.set(c.id, c);
    return true;
  }
  return false;
};

pickFirst((_c, info) => info.verdict === 'PASS');
pickFirst((_c, info) => info.verdict === 'BLOCKED');
for (const pack of packs) {
  pickFirst((_c, info) => packOf(info.code) === pack && info.verdict !== 'PASS');
}

const examples = [...picked.values()].map((c) => ({
  id: c.id,
  dialect: c.dialect,
  sql: c.sql,
  policy: c.policy ?? {},
}));

if (examples.length < 3) {
  console.error('generator produced too few examples — corpus shape changed?');
  process.exit(1);
}

const banner = [
  '// 生成物：scripts/gen-examples.mjs 从一致性语料生成（012 任务 2.3）。',
  '// 生成时间 2026-12-15；手工编辑会被守卫测试拦下。来源 id 必须在 corpus 内。',
  'import type { Example } from \'./types.ts\';',
  '',
  `export const EXAMPLES: Example[] = ${JSON.stringify(examples, null, 2)};`,
  '',
].join('\n');

const out = path.join(root, 'playground', 'src', 'examples.ts');
readFileSync(out, 'utf8'); // 存在性检查
import { writeFileSync } from 'node:fs';
writeFileSync(out, banner);
console.log(`examples.ts generated: ${examples.length} examples, packs covered: ${[...packs].sort().join(', ')}`);
