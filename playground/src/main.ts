// 演练场主程序：全部计算在浏览器内（wasm），无任何外联请求（ADR-0048）。
import { basicSetup } from 'codemirror';
import { EditorView } from '@codemirror/view';
import { sql } from '@codemirror/lang-sql';

import { Engine, Policy, contractVersion, dialects, engineVersion, formatText, initWasm, wasmBytes } from './liannu';
import { EXAMPLES } from './examples';
import { lineageSvg } from './lineage';
import { buildHash, decodeState } from './share';
import type { DialectRow, ExplainReport, FormatReport, Lineage, Report } from './types';

const $ = (id: string): HTMLElement => {
  const el = document.getElementById(id);
  if (!el) throw new Error(`missing element #${id}`);
  return el;
};

const engineCache = new Map<string, Engine>();
function engineFor(dialect: string): Engine {
  let engine = engineCache.get(dialect);
  if (!engine) {
    engine = new Engine(dialect, null, null);
    engineCache.set(dialect, engine);
  }
  return engine;
}

function policyFor(dialect: string, policyText: string): Policy {
  // 空策略 = 方言默认清单（与 CLI 的缺省同口径）；JSON 文本直接交给绑定，
  // 非法 JSON 由绑定报 input 错，不在 UI 层另设规则
  if (policyText.trim() === '') return new Policy(null, dialect);
  return new Policy(policyText, dialect);
}

let editor: EditorView;
let dialectSelect: HTMLSelectElement;
let policyArea: HTMLTextAreaElement;

const esc = (text: string): string =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

function renderVerdict(report: Report): string {
  const badge = `<span class="verdict-badge verdict-${esc(report.verdict)}">${esc(report.verdict)}</span>`;
  const head =
    `${badge} <span>语句数 ${report.statement_count}</span>` +
    (report.code ? ` <span>code=${esc(report.code)}</span>` : '') +
    (report.reason ? ` <span>${esc(report.reason)}</span>` : '');
  const findings = report.findings
    .map((f) => {
      const loc = f.location ? ` @ L${f.location.start.line}:C${f.location.start.column}` : '';
      return `<div class="finding ${esc(f.severity)}">[${esc(f.severity)}] ${esc(f.message)}（语句 ${f.statement}${loc}）</div>`;
    })
    .join('');
  return head + (findings || '<div class="passthrough-note">无问题项</div>');
}

function renderFormat(r: FormatReport, original: string): string {
  if (r.status === 'passthrough') {
    return (
      `<div class="passthrough-note">原样返回：${esc(r.reason ?? '')}（${esc(r.detail ?? '')}）</div>` +
      `<div class="format-original">${esc(r.text ?? original)}</div>`
    );
  }
  const cls = r.changed ? 'format-changed-yes' : 'format-changed-no';
  return (
    `<div class="${cls}">${r.changed ? '已排版（有改动）' : '无需排版'}</div>` +
    `<div class="format-text">${esc(r.text ?? '')}</div>`
  );
}

function renderExplain(e: ExplainReport): string {
  return `<div class="out">${esc(JSON.stringify(e, null, 2))}</div>`;
}

function renderLineage(l: Lineage): string {
  return `<div class="out">${lineageSvg(l.edges)}</div>`;
}

function showError(out: HTMLElement, e: unknown): void {
  const err = e as { code?: string; message?: string };
  out.innerHTML =
    `<span class="verdict-badge verdict-ERROR">LiannuError</span> ` +
    `<span>code=${esc(err.code ?? '?')}</span><div class="finding error">${esc(err.message ?? String(e))}</div>`;
}

let runTimer: ReturnType<typeof setTimeout> | undefined;
function scheduleRun(): void {
  clearTimeout(runTimer);
  runTimer = setTimeout(run, 200);
}

function run(): void {
  const text = editor.state.doc.toString();
  const dialect = dialectSelect.value;
  const policyText = policyArea.value;
  const verdictOut = $('verdict-out');
  const formatOut = $('format-out');
  const explainOut = $('explain-out');
  const lineageOut = $('lineage-out');
  try {
    const engine = engineFor(dialect);
    const policy = policyFor(dialect, policyText);
    verdictOut.innerHTML = renderVerdict(JSON.parse(engine.check_text(text, policy)) as Report);
    formatOut.innerHTML = renderFormat(JSON.parse(formatText(text, dialect, null)) as FormatReport, text);
    explainOut.innerHTML = renderExplain(JSON.parse(engine.explain_text(text, policy, null)) as ExplainReport);
    lineageOut.innerHTML = renderLineage(JSON.parse(engine.lineage_text(text, policy, null)) as Lineage);
  } catch (e) {
    showError(verdictOut, e);
    formatOut.innerHTML = '';
    explainOut.innerHTML = '';
    lineageOut.innerHTML = '';
  }
}

async function applyShare(): Promise<boolean> {
  const hash = location.hash;
  if (!hash.startsWith('#s=')) return false;
  const state = await decodeState(hash.slice(3));
  if (!state) return false;
  dialectSelect.value = [...dialectSelect.options].some((o) => o.value === state.dialect)
    ? state.dialect
    : 'postgres';
  policyArea.value = state.policy;
  editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: state.sql } });
  return true;
}

async function main(): Promise<void> {
  await initWasm(wasmBytes());

  const rows = JSON.parse(dialects()) as DialectRow[];
  dialectSelect = $('dialect') as HTMLSelectElement;
  for (const row of rows) {
    const opt = document.createElement('option');
    opt.value = row.dialect;
    opt.textContent = `${row.dialect}（${row.tier}/${row.evidence} 级）`;
    dialectSelect.appendChild(opt);
  }
  // 初始状态取第一个示例的完整三元组（示例与语料同源，方言跟着示例走）
  dialectSelect.value = [...dialectSelect.options].some((o) => o.value === EXAMPLES[0]?.dialect)
    ? (EXAMPLES[0]?.dialect as string)
    : 'postgres';

  policyArea = $('policy') as HTMLTextAreaElement;
  editor = new EditorView({
    doc: EXAMPLES[0]?.sql ?? 'SELECT 1',
    extensions: [
      basicSetup,
      sql(),
      // 自定义 dispatch 会整体替换默认事务应用（编辑器状态永不更新）——
      // 监听 update 事件做防抖运行才是正确挂法。
      EditorView.updateListener.of((u) => {
        if (u.docChanged) scheduleRun();
      }),
    ],
    parent: $('editor'),
  });

  $('engine-info').textContent = `engine ${engineVersion()} · contract ${contractVersion()} · 样例来自一致性语料`;

  $('share').addEventListener('click', async () => {
    const hash = await buildHash({ sql: editor.state.doc.toString(), dialect: dialectSelect.value, policy: policyArea.value });
    const url = `${location.origin}${location.pathname}${hash}`;
    await navigator.clipboard.writeText(url).catch(() => {});
    history.replaceState(null, '', url);
    $('share-note').textContent = '链接已复制到剪贴板并写入地址栏（只读分享）';
  });

  dialectSelect.addEventListener('change', scheduleRun);
  policyArea.addEventListener('input', scheduleRun);

  if (!(await applyShare())) scheduleRun();
}

main().catch((e: unknown) => {
  document.body.innerHTML = `<pre style="color:#f87171;padding:24px">wasm 初始化失败：${esc(String(e))}</pre>`;
});
