// 契约类型的使用示例（012 任务 3.4 的 tsc 严格门禁对象）：
// 这些声明全部来自 gen_ts_types 生成的 index.d.ts，示例证明类型可消费且完整。
import type {
  Analysis,
  Catalog,
  FormatReport,
  GuardResult,
  LineageOutput,
  Report,
} from '../crates/liannu-node/contract.js';

// 判定报告：字段与 CLI --json 输出一一对应
function verdictOf(report: Report): 'PASS' | 'BLOCKED' | 'ERROR' {
  return report.verdict;
}

// guard 的运行时联合：放行拿产物 SQL，拒绝拿报告（类型系统上不存在第三种形态）。
// Blocked 分支没有 status 判别字段（canonical 文本就是报告本体），收窄用 `in`。
function executeSql(result: GuardResult): string | null {
  if ('status' in result && result.status === 'execute') return result.sql;
  return null;
}

// 统一分析：五段输出齐备
function sections(analysis: Analysis): readonly [Report, typeof analysis.lineage, typeof analysis.profile] {
  return [analysis.report, analysis.lineage, analysis.profile] as const;
}

// 格式化结果：判别联合收窄
function formattedText(outcome: FormatReport): string {
  return outcome.status === 'formatted' ? outcome.text : outcome.text; // passthrough 时 text=原文
}

// 目录与血缘的最小消费
function tableCount(catalog: Catalog): number {
  return catalog.schemas.length;
}
function edgeCount(lineage: LineageOutput): number {
  return lineage.edges.length;
}

const _usage = [verdictOf, executeSql, sections, formattedText, tableCount, edgeCount];
export { _usage };
