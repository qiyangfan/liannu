// 演练场守卫与往返测试（012 任务 2.3 / 2.4）。node --test 直接跑 .ts（类型剥离）。
import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { EXAMPLES } from '../src/examples.ts';
import { buildHash, decodeState, encodeState } from '../src/share.ts';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const corpusIds = new Set<string>();
for (const name of readdirSync(path.join(repoRoot, 'corpus', 'cases')).sort()) {
  if (!name.endsWith('.jsonl')) continue;
  for (const line of readFileSync(path.join(repoRoot, 'corpus', 'cases', name), 'utf8').split('\n')) {
    if (line.trim()) corpusIds.add((JSON.parse(line) as { id: string }).id);
  }
}

test('示例集与一致性语料同源：每个示例 id 都在 corpus 内', () => {
  assert.ok(EXAMPLES.length >= 3, '示例不能为空');
  const foreign = EXAMPLES.filter((e) => !corpusIds.has(e.id));
  assert.deepEqual(foreign, [], `语料外的示例 id：${foreign.map((f) => f.id).join(', ')}`);
});

test('examples.ts 是生成物：带生成标记，手改会被识破', () => {
  const text = readFileSync(path.join(repoRoot, 'playground', 'src', 'examples.ts'), 'utf8');
  assert.ok(text.includes('生成物：scripts/gen-examples.mjs'), '必须带生成器标记');
});

test('规则包覆盖：七个规则包各有至少一个示例', () => {
  // 与生成器同一份码→包映射（两处并存：测试校验生成器，漂移即测试红）
  const CODE_TO_PACK: Record<string, string> = {
    FORBIDDEN_FUNC: 'func',
    BLOCKED_INTO: 'into',
    BLOCKED_LOCK: 'lock',
    BLOCKED_NODE: 'nested',
    RESERVED_TABLE: 'reserved',
    DYNAMIC_NAME: 'reserved',
    BLOCKED_ROOT: 'root',
    CROSS_SCHEMA: 'schema',
  };
  const codeById = new Map<string, string | null>();
  for (const line of readFileSync(path.join(repoRoot, 'corpus', 'expected.jsonl'), 'utf8').split('\n')) {
    if (!line.trim()) continue;
    const rec = JSON.parse(line) as { id: string; expected: string };
    const report = JSON.parse(rec.expected) as { code?: string };
    codeById.set(rec.id, report.code ?? null);
  }
  const exampleIds = new Set(EXAMPLES.map((e) => e.id));
  const corpusPacks = new Set<string>();
  for (const code of codeById.values()) {
    const p = code ? CODE_TO_PACK[code] : null;
    if (p) corpusPacks.add(p);
  }
  const examplePacks = new Set<string>();
  for (const id of exampleIds) {
    const p = codeById.has(id) ? CODE_TO_PACK[codeById.get(id) as string] : null;
    if (p) examplePacks.add(p);
  }
  const missing = [...corpusPacks].filter((p) => !examplePacks.has(p));
  assert.deepEqual(missing, [], `规则包缺示例：${missing.join(', ')}`);
  assert.equal(corpusPacks.size, 7, `七个规则包应全部在语料出现，实际 ${corpusPacks.size}`);
});

test('分享链接编码→还原往返一致', async () => {
  const state = { sql: 'SELECT * FROM t; -- 注释 🎉', dialect: 'postgres', policy: '{"reserved_tables":["t"]}' };
  const hash = await buildHash(state);
  assert.ok(hash.startsWith('#s='));
  const restored = await decodeState(hash.slice(3));
  assert.deepEqual(restored, state);
});

test('篡改的 fragment 还原为 null（不崩溃）', async () => {
  assert.equal(await decodeState('not-valid-base64!!'), null);
  const bad = await encodeState({ sql: 'x', dialect: 'postgres', policy: '' });
  assert.equal(await decodeState(bad.slice(0, 8) + 'zz' + bad.slice(8)), null);
});

test('超大分享内容在编码和解压时都会被拒绝', async () => {
  const oversized = 'x'.repeat(2 * 1024 * 1024 + 1);
  await assert.rejects(
    encodeState({ sql: oversized, dialect: 'postgres', policy: '' }),
    /share state exceeds size limit/,
  );

  const state = JSON.stringify({ sql: oversized, dialect: 'postgres', policy: '' });
  const compressed = new Uint8Array(await new Response(
    new Blob([new TextEncoder().encode(state)]).stream().pipeThrough(new CompressionStream('deflate-raw')),
  ).arrayBuffer());
  let binary = '';
  for (const byte of compressed) binary += String.fromCharCode(byte);
  const fragment = btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  assert.equal(await decodeState(fragment), null);
  assert.equal(await decodeState('x'.repeat(3 * 1024 * 1024)), null);
});

// 018（web-playground 规格）：计划载荷不自动写入分享链接——ShareState 只含
// SQL/方言/策略；多出的键（比如计划数据）在解码时被丢弃，计划面板初始为空。
test('分享链接不包含计划载荷（多出的键被丢弃）', async () => {
  const leaked = { sql: 'SELECT 1', dialect: 'postgres', policy: '', plan: '{"payload":"x"}' } as never as ShareState;
  const hash = await buildHash(leaked);
  assert.ok(!hash.includes('payload'), `计划数据不得进入 fragment: ${hash}`);
  const state = await decodeState(hash.slice(3));
  assert.deepEqual(state, { sql: 'SELECT 1', dialect: 'postgres', policy: '' });
});
