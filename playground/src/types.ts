// 演练场视图类型：只声明 UI 用到的字段。
// 任务 3.3 落地契约生成的 .d.ts 后，这里的接口由生成声明替代（登记在 tasks.md 3.3）。

export interface ReportFinding {
  severity: string;
  message: string;
  statement: number;
  code?: string;
  reason?: string;
  location?: { start: { line: number; column: number; offset: number } };
}

export interface Report {
  verdict: string;
  code?: string;
  reason?: string;
  statement_count: number;
  findings: ReportFinding[];
}

export interface LineageEdge {
  target: string;
  target_scope: number;
  source_table?: string;
  source_column?: string;
  relation: string; // direct | transform | unknown
}

export interface Lineage {
  contract_version: string;
  edges: LineageEdge[];
  mermaid: string;
}

export interface ExplainReport {
  verdict: string;
  [key: string]: unknown;
}

export interface FormatReport {
  status: 'formatted' | 'passthrough';
  text?: string;
  changed?: boolean;
  reason?: string;
  detail?: string;
}

export interface DialectRow {
  dialect: string;
  tier: string;
  evidence: string;
  default_enabled: boolean;
  registry_version: string;
}

export interface Example {
  id: string;
  dialect: string;
  sql: string;
  policy: unknown;
}
