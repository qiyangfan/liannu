// 生成物：gen_ts_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：ts_types_sync 测试会重新生成并逐字节比对。字段可缺省 = 运行时键可缺。

export interface Advisory {
  fix?: FixDetail | null;
  level: AdvisoryLevel;
  location?: Span | null;
  message: string;
  params: Record<string, unknown>;
  rule: string;
  statement: number;
  suggestion?: unknown;
}

export type AdvisoryLevel = 'error' | 'warning' | 'hint';

export interface AdvisoryReport {
  advisories: Advisory[];
  contract_version: string;
  skipped_rules: SkippedRule[];
}

export interface Analysis {
  advisory: AdvisoryReport;
  lineage: LineageOutput;
  profile: Profile;
  report: Report;
  semantic: SemanticFinding[];
}

export interface Catalog {
  case_sensitive?: boolean;
  default_schema?: unknown;
  dialect?: unknown;
  schemas: Schema[];
  search_path?: string[];
  version: number;
}

export type Code = 'PARSE_ERROR' | 'DEPTH_EXCEEDED' | 'SQL_TOO_LARGE' | 'EMPTY_STATEMENT' | 'BLOCKED_ROOT' | 'BLOCKED_INTO' | 'BLOCKED_NODE' | 'BLOCKED_LOCK' | 'FORBIDDEN_FUNC' | 'CROSS_SCHEMA' | 'RESERVED_TABLE' | 'SCOPE_NOT_APPLIED' | 'DYNAMIC_NAME' | 'COLUMN_DENIED' | 'LIMIT_NOT_ENFORCED' | 'CATALOG_REQUIRED';

export interface Column {
  comment?: unknown;
  name: string;
  nullable?: boolean;
  tags?: string[];
  type?: unknown;
}

export type ColumnActionDoc = {
  kind: 'deny';
} | {
  kind: 'mask';
  template: MaskTemplateDoc;
} | {
  kind: 'omit';
};

export interface ColumnRuleDoc {
  action: ColumnActionDoc;
  select: ColumnSelectorDoc;
}

export type ColumnSelectorDoc = {
  kind: 'tag';
  tag: string;
} | {
  kind: 'column_pattern';
  pattern: string;
} | {
  column: string;
  kind: 'table_column';
  table: string;
};

export type CommaPosition = 'trailing' | 'leading';

export type CompareOp = 'eq' | 'not_eq' | 'lt' | 'lt_eq' | 'gt' | 'gt_eq' | 'like';

export type Completeness = 'complete' | 'partial';

export type ComplexityBand = 'low' | 'medium' | 'high';

export interface Decimal {
  coefficient: number;
  scale: number;
}

export interface DefaultPolicyDoc {
  dialect: string;
  policy: PolicyDoc;
  registry_version: string;
  tier: string;
}

export type Dialect = 'postgres' | 'mysql' | 'oracle' | 'mssql' | 'sqlite' | 'clickhouse' | 'duckdb' | 'snowflake' | 'bigquery' | 'redshift' | 'hive' | 'spark' | 'databricks' | 'teradata';

export type EdgeRelation = 'direct' | 'transform' | 'aggregate' | 'constant' | 'unknown';

export type Evidence = 'A' | 'B';

export interface ExecutePlan {
  injected: InjectedCounts;
  max_rows?: unknown;
  params: string[];
  plan_version: string;
  policy_digest: string;
  post: string[];
  pre: string[];
  read_only_by?: unknown;
  row_limit_by?: unknown;
  sql: string;
  sql_digest: string;
  timeout_by?: unknown;
  timeout_ms?: unknown;
}

export interface Finding {
  code: Code;
  location?: Span | null;
  message: string;
  params: Record<string, unknown>;
  severity: Severity;
  statement: number;
  suggestion?: unknown;
}

export interface Fingerprint {
  algorithm: string;
  hash: string;
}

export type FixCategory = 'none' | 'safe' | 'unsafe';

export interface FixDetail {
  end_byte: number;
  replacement: string;
  safety: FixCategory;
  start_byte: number;
}

export interface ForeignKey {
  cardinality?: string;
  columns: string[];
  ref_columns: string[];
  ref_schema?: unknown;
  ref_table: string;
}

export interface FormatOptions {
  comma_position?: CommaPosition;
  indent?: number;
  indent_style?: IndentStyle;
  keyword_case?: KeywordCase;
  layout?: Layout;
  line_width?: number;
  lines_between_statements?: number;
  newline?: Newline;
}

export type FormatReport = {
  changed: boolean;
  status: 'formatted';
  text: string;
} | {
  detail: string;
  reason: PassthroughReason;
  status: 'passthrough';
  text: string;
};

export type FunctionMode = 'deny' | 'strict';

export type GuardResult = ExecutePlan | Report;

export interface IdentityGroup {
  identity: SourceIdentity;
  liannu_fingerprint?: unknown;
}

export type IndentStyle = 'space' | 'tab';

export interface IndexDefinition {
  key_parts?: IndexKeyPart[];
  method?: unknown;
  name: string;
  unique?: boolean;
}

export type IndexKeyPart = {
  kind: 'column';
  name: string;
  prefix?: unknown;
} | {
  kind: 'expression';
  text: string;
};

export interface InjectedCounts {
  masked_columns: number;
  omitted_columns: number;
  row_conditions: number;
}

export interface InterpretationReport {
  code?: Code | null;
  contract_version: string;
  findings: SlimFinding[];
  lineage_mermaid: string;
  profile_summary: ProfileSummary;
  reason?: unknown;
  semantic: SlimSemantic[];
  unresolved: string[];
  verdict: Verdict;
}

export interface JoinEdge {
  cartesian: boolean;
  equijoin_pairs: ([string, string])[];
  kind: string;
  left: string;
  right: string;
}

export type KeywordCase = 'upper' | 'lower' | 'preserve';

export type Layout = 'adaptive' | 'expanded';

export interface LineageEdge {
  relation: EdgeRelation;
  source_column?: unknown;
  source_table?: unknown;
  target: string;
  target_scope: number;
}

export interface LineageOutput {
  contract_version: string;
  edges: LineageEdge[];
  mermaid: string;
  openlineage?: unknown;
}

export type MaskTemplateDoc = {
  kind: 'redact_all';
} | {
  kind: 'keep_edges';
  prefix: number;
  suffix: number;
} | {
  kind: 'fixed_value';
  value: string;
} | {
  kind: 'hash';
} | {
  kind: 'email';
};

export interface Metrics {
  aggregate_functions: number;
  case_count: number;
  ctes: number;
  derived_tables: number;
  distinct_functions: number;
  function_calls: number;
  joins: number;
  literals: number;
  max_in_list_length: number;
  nesting_depth: number;
  or_count: number;
  predicates: number;
  select_items: number;
  set_operation_branches: number;
  subqueries: number;
  tables: number;
  wildcards: number;
  window_functions: number;
}

export type Newline = 'lf' | 'cr_lf';

export interface ObservedStats {
  count: Decimal;
  identity: SourceIdentity;
  max: Decimal;
  mean?: Decimal | null;
  metric_id: string;
  min: Decimal;
  sum: Decimal;
  unit: string;
}

export type ParamValue = string | number;

export type PassthroughReason = 'unsupported_construct' | 'parse_error' | 'invalid_options' | 'input_too_large' | 'depth_exceeded';

export interface PlanError {
  code: PlanErrorCode;
  message: string;
}

export type PlanErrorCode = 'PLAN_DIALECT_UNKNOWN' | 'PLAN_FORMAT_UNKNOWN' | 'PLAN_VERSION_UNSUPPORTED' | 'PLAN_PAYLOAD_MISSING' | 'PLAN_PAYLOAD_TOO_LARGE' | 'PLAN_DEPTH_EXCEEDED' | 'PLAN_NODE_LIMIT_EXCEEDED' | 'PLAN_INPUT_MALFORMED' | 'PLAN_SOURCE_UNSUPPORTED';

export interface PlanFinding {
  message: string;
  node_id?: unknown;
  params: Record<string, unknown>;
  rule: string;
}

export interface PlanInput {
  dialect: string;
  format_id: string;
  payload: string;
  product_version?: unknown;
  source_kind?: PlanSourceKind;
  sql?: unknown;
}

export interface PlanNodeFact {
  access?: unknown;
  actual_rows?: unknown;
  actual_time_ms?: unknown;
  candidate_index_count?: unknown;
  cost?: unknown;
  estimated_rows?: unknown;
  hint_columns?: unknown;
  loops?: unknown;
  node_id: string;
  operator: string;
  partitions_assigned?: unknown;
  partitions_total?: unknown;
  selected_index?: unknown;
  spill_events?: unknown;
  unknown?: unknown;
}

export interface PlanReport {
  completeness: Completeness;
  contract_version: string;
  dialect: string;
  error?: PlanError | null;
  findings: PlanFinding[];
  format_id: string;
  nodes: PlanNodeFact[];
  product_version?: unknown;
  skipped_rules: PlanSkippedRule[];
  source_kind: PlanSourceKind;
  source_verified: boolean;
  status: PlanStatus;
}

export interface PlanSkippedRule {
  reason: string;
  rule: string;
}

export type PlanSourceKind = 'actual' | 'dynamic' | 'estimated';

export type PlanStatus = 'PASS' | 'BLOCKED' | 'ERROR';

export interface PolicyDoc {
  allow_nondeterministic?: boolean;
  allowed_functions?: string[];
  allowed_schemas?: unknown;
  column_rules?: ColumnRuleDoc[];
  forbidden_functions?: string[];
  function_mode?: FunctionMode;
  max_complexity?: unknown;
  max_in_values?: unknown;
  reserved_schemas?: string[];
  reserved_table_names?: string[];
  reserved_table_prefixes?: string[];
  row_rules?: RowRuleDoc[];
  use_dialect_defaults?: boolean;
}

export interface Position {
  column: number;
  line: number;
  offset: number;
}

export type PredicateValue = {
  kind: 'integer';
  value: number;
} | {
  kind: 'decimal';
  text: string;
} | {
  kind: 'text';
  value: string;
} | {
  kind: 'boolean';
  value: boolean;
} | {
  kind: 'null';
} | {
  kind: 'subject';
  name: string;
};

export interface Profile {
  complexity_band: ComplexityBand;
  complexity_score: number;
  contract_version: string;
  fingerprint: Fingerprint;
  join_graph: JoinEdge[];
  metrics: Metrics;
  read_tables: string[];
  write_tables: string[];
}

export interface ProfileSummary {
  complexity_band: string;
  complexity_score: number;
  fingerprint: string;
  joins: number;
  max_in_list_length: number;
  tables: number;
}

export interface RankedGroup {
  identity: SourceIdentity;
  metric_id: string;
  statistic: string;
  temporality: string;
  unit: string;
  value: Decimal;
}

export interface RelatedEvidence {
  association_kind: string;
  reference_id: string;
  reference_kind: string;
  target: SourceIdentity;
}

export interface Report {
  catalog_digest?: unknown;
  code?: Code | null;
  contract_version: string;
  dialect: Dialect;
  dialect_evidence: Evidence;
  dialect_tier: Tier;
  engine_version: string;
  findings: Finding[];
  main_table?: TableRef | null;
  reason: string;
  resolved?: ResolvedSection | null;
  statement_count: number;
  statements: StatementInfo[];
  tables: TableRef[];
  verdict: Verdict;
}

export type ResolveStatus = 'resolved' | 'ambiguous' | 'not_found' | 'catalog_missing';

export interface ResolvedColumn {
  column?: unknown;
  depth: number;
  index: number;
  location?: Span | null;
  qualifier?: unknown;
  scope: number;
  source?: SourceKind | null;
  status: ResolveStatus;
  table?: unknown;
  text: string;
}

export interface ResolvedSection {
  columns: ResolvedColumn[];
  scopes: ScopeSummary[];
  tables: ResolvedTable[];
}

export interface ResolvedTable {
  catalog?: unknown;
  kind: SourceKind;
  location?: Span | null;
  name: string;
  schema?: unknown;
}

export type RowPredicate = {
  column: string;
  kind: 'compare';
  op: CompareOp;
  value: PredicateValue;
} | {
  column: string;
  kind: 'in_list';
  values: PredicateValue[];
} | {
  column: string;
  kind: 'is_null';
  negated: boolean;
} | {
  children: RowPredicate[];
  kind: 'and';
} | {
  children: RowPredicate[];
  kind: 'or';
} | {
  kind: 'not';
  predicate: RowPredicate;
};

export interface RowRuleDoc {
  predicate: RowPredicate;
  table: string;
}

export interface Schema {
  complete?: boolean;
  name: string;
  tables?: Table[];
}

export type ScopeOrigin = 'cte' | 'derived';

export interface ScopeSummary {
  alias?: unknown;
  index: number;
  origin?: ScopeOrigin | null;
  parent?: unknown;
}

export interface SemanticFinding {
  location?: Span | null;
  message: string;
  params: Record<string, unknown>;
  rule: string;
  severity: SemanticSeverity;
  statement: number;
  suggestion?: unknown;
}

export type SemanticSeverity = 'error' | 'warning' | 'info';

export type Severity = 'block' | 'error';

export interface SkippedRule {
  missing: string;
  rule: string;
}

export interface SlimFinding {
  code: Code;
  location?: Span | null;
  params: Record<string, unknown>;
  severity: Severity;
}

export interface SlimSemantic {
  params: Record<string, unknown>;
  rule: string;
  severity: SemanticSeverity;
}

export interface SourceIdentity {
  namespace: string;
  native_id: string;
  scope: Record<string, unknown>;
}

export type SourceKind = 'table' | 'cte' | 'derived' | 'function' | 'unrecognized';

export interface Span {
  end: Position;
  start: Position;
}

export interface StatementInfo {
  index: number;
  kind: string;
  readonly: boolean;
}

export interface Table {
  columns?: Column[];
  comment?: unknown;
  complete?: boolean;
  foreign_keys?: ForeignKey[];
  indexes?: IndexDefinition[];
  indexes_complete?: boolean;
  name: string;
  primary_key?: unknown;
  tags?: string[];
}

export type TableKind = 'base' | 'cte' | 'function';

export interface TableRef {
  kind: TableKind;
  name: string;
  schema?: unknown;
}

export type Tier = 'certified' | 'experimental';

export type Verdict = 'PASS' | 'BLOCKED' | 'ERROR';

export interface WorkloadFinding {
  identity: SourceIdentity;
  metric_id: string;
  observed: Decimal;
  observed_input: boolean;
  statistic: string;
  temporality: string;
  threshold_op: string;
  threshold_value: Decimal;
  unit: string;
}

export interface WorkloadReport {
  completeness: string[];
  contract_version: string;
  dialect: Dialect;
  findings: WorkloadFinding[];
  groups: IdentityGroup[];
  observed_stats: ObservedStats[];
  ranking?: unknown;
  record_count: number;
  related_evidence: RelatedEvidence[];
  skipped: WorkloadSkip[];
  status: WorkloadStatus;
}

export interface WorkloadSkip {
  identity_namespace?: unknown;
  identity_native_id?: unknown;
  metric_id?: unknown;
  reason: string;
}

export type WorkloadStatus = 'PASS' | 'BLOCKED' | 'ERROR';

