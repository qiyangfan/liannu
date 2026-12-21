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
// ExecutePlan 带产物 `sql`，Report 按规格不含任何 SQL 文本——用 `'sql' in result`
// 收窄（契约判别；旧写法 `'status' in result` 是手写 .d.ts 时代的臆断字段，
// 生成形态的联合两支都没有 status，TS7 时代 tsc 报 TS2339）。
function executeSql(result: GuardResult): string | null {
  if ('sql' in result) return result.sql;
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
