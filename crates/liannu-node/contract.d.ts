// 生成物：gen_ts_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：ts_types_sync 测试会重新生成并逐字节比对。字段可缺省 = 运行时键可缺。

export interface Advisory {
  fix?: FixDetail | null;
  level: AdvisoryLevel;
  location?: Span | null;
  message: string;
  params: { [key: string]: ParamValue };
  rule: string;
  statement: number;
  suggestion?: string | null;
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
  default_schema?: string | null;
  dialect?: string | null;
  schemas: Schema[];
  search_path?: string[];
  version: number;
}

export type Code = 'PARSE_ERROR' | 'DEPTH_EXCEEDED' | 'SQL_TOO_LARGE' | 'EMPTY_STATEMENT' | 'BLOCKED_ROOT' | 'BLOCKED_INTO' | 'BLOCKED_NODE' | 'BLOCKED_LOCK' | 'FORBIDDEN_FUNC' | 'CROSS_SCHEMA' | 'RESERVED_TABLE' | 'SCOPE_NOT_APPLIED' | 'DYNAMIC_NAME' | 'COLUMN_DENIED' | 'LIMIT_NOT_ENFORCED' | 'CATALOG_REQUIRED';

export type CollectionOpKind = 'create' | 'drop' | 'load' | 'release' | 'flush' | 'compact' | 'create_index' | 'drop_index';

export interface Column {
  comment?: string | null;
  name: string;
  nullable?: boolean;
  tags?: string[];
  type?: string | null;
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

export type EsCode = 'INPUT_MALFORMED' | 'INPUT_TOO_LARGE' | 'UNKNOWN_FIELD' | 'UNKNOWN_QUERY_TYPE' | 'UNKNOWN_AGG_TYPE' | 'FULL_SCAN_SHAPE' | 'LEADING_WILDCARD' | 'SCRIPT_EXECUTION' | 'DEEP_PAGINATION_WINDOW' | 'UNBOUNDED_AGGREGATION' | 'PARTIAL_RESULTS' | 'FIELD_EXPOSURE' | 'EXPENSIVE_TERM_SHAPE' | 'ALL_FIELDS_QUERY';

export interface EsFinding {
  code: EsCode;
  message: string;
}

export interface EsInput {
  declared_version: string;
  product: string;
  request: EsRequest;
  targets: string[];
}

export type EsInvalidCode = 'Malformed' | 'TooLarge' | 'UnknownField' | 'UnknownQueryType' | 'UnknownAggType';

export interface EsPayload {
  contract_version: 'elasticsearch-analysis/1';
  findings: EsFinding[];
  targets: string[];
}

export type EsRequest = {
  Body: unknown;
} | {
  Invalid: {
  code: EsInvalidCode;
  message: string;
};
};

export type Evidence = 'A' | 'B';

export type EvidenceCategory = 'static_request' | 'plan' | 'runtime_sample' | 'aggregate';

export interface ExecutePlan {
  injected: InjectedCounts;
  max_rows?: number | null;
  params: string[];
  plan_version: string;
  policy_digest: string;
  post: string[];
  pre: string[];
  read_only_by?: string | null;
  row_limit_by?: string | null;
  sql: string;
  sql_digest: string;
  timeout_by?: string | null;
  timeout_ms?: number | null;
}

export interface Finding {
  code: Code;
  location?: Span | null;
  message: string;
  params: { [key: string]: ParamValue };
  severity: Severity;
  statement: number;
  suggestion?: string | null;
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
  ref_schema?: string | null;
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
  liannu_fingerprint?: string | null;
}

export type IndentStyle = 'space' | 'tab';

export interface IndexDefinition {
  key_parts?: IndexKeyPart[];
  method?: string | null;
  name: string;
  unique?: boolean;
}

export type IndexKeyPart = {
  kind: 'column';
  name: string;
  prefix?: number | null;
} | {
  kind: 'expression';
  text: string;
};

export interface InjectedCounts {
  masked_columns: number;
  omitted_columns: number;
  row_conditions: number;
}

export type IntegerJsonValue = null | boolean | number | string | IntegerJsonValue[] | { [key: string]: IntegerJsonValue };

export interface InterpretationReport {
  code?: Code | null;
  contract_version: string;
  findings: SlimFinding[];
  lineage_mermaid: string;
  profile_summary: ProfileSummary;
  reason?: string | null;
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
  source_column?: string | null;
  source_table?: string | null;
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

export type MemcachedCode = 'INPUT_MALFORMED' | 'INPUT_TOO_LARGE' | 'ARITY_MISMATCH' | 'UNKNOWN_COMMAND' | 'KEYSPACE_SCAN' | 'DESTRUCTIVE_COMMAND' | 'ADMIN_COMMAND';

export interface MemcachedFinding {
  code: MemcachedCode;
  message: string;
}

export interface MemcachedInput {
  declared_version: string;
  product: string;
  request: MemcachedRequest;
}

export type MemcachedInvalidCode = 'Malformed' | 'TooLarge' | 'ArityMismatch';

export interface MemcachedPayload {
  command: string;
  contract_version: 'memcached-analysis/1';
  findings: MemcachedFinding[];
  key_count?: number | null;
}

export type MemcachedRequest = {
  Command: {
  args: string[];
  name: string;
};
} | {
  Unsupported: {
  name: string;
};
} | {
  Invalid: {
  code: MemcachedInvalidCode;
  message: string;
};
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

export type MilvusCode = 'INPUT_MALFORMED' | 'INPUT_TOO_LARGE' | 'UNKNOWN_ENDPOINT' | 'UNKNOWN_FIELD' | 'NO_FILTER' | 'UNBOUNDED_LIMIT' | 'VECTOR_FIELD_EGRESS' | 'FULL_COLLECTION_SCOPE' | 'EMBEDDED_LITERAL' | 'EXTREME_ANN_PARAMS' | 'RANGE_INVERSION' | 'WIDE_DELETE' | 'INSERT_BULK_FACT' | 'COLLECTION_MANAGEMENT';

export type MilvusEndpoint = 'search' | 'query' | 'hybrid_search' | 'get' | 'insert' | 'upsert' | 'delete' | {
  collection_op: CollectionOpKind;
};

export interface MilvusFinding {
  code: MilvusCode;
  message: string;
}

export interface MilvusInput {
  declared_version: string;
  product: string;
  request: MilvusRequest;
}

export type MilvusInvalidCode = 'Malformed' | 'TooLarge' | 'UnknownEndpoint' | 'UnknownField';

export interface MilvusPayload {
  collection?: string | null;
  contract_version: 'milvus-analysis/1';
  endpoint: string;
  findings: MilvusFinding[];
  notes: string[];
  target_db: string;
}

export type MilvusRequest = {
  Body: {
  body: unknown;
  endpoint: MilvusEndpoint;
};
} | {
  Invalid: {
  code: MilvusInvalidCode;
  message: string;
};
};

export interface ModelEnvelope {
  completeness: SamplingCompleteness;
  contract_version: 'model-envelope/1';
  declared_version: string;
  evidence: EvidenceCategory;
  model: ModelKind;
  payload: IntegerJsonValue;
  product: string;
  time_window?: TimeWindow | null;
  verdict: Verdict;
}

export type ModelKind = 'mongodb' | 'elasticsearch' | 'redis' | 'milvus' | 'memcached';

export type MongoCode = 'INPUT_MALFORMED' | 'INPUT_TOO_LARGE' | 'UNKNOWN_TYPE_TAG' | 'UNSUPPORTED_COMMAND' | 'SERVER_SIDE_JS' | 'UNBOUNDED_FIND' | 'FULL_SCAN_SHAPE' | 'FIELD_EXPOSURE' | 'AGGREGATION_FAN_OUT' | 'UNBOUNDED_AGGREGATION' | 'AGGREGATION_WRITE_STAGE' | 'PRIVILEGED_META_STAGE' | 'WRITE_ALL_DOCS';

export type MongoCommand = {
  Find: {
  collection: string;
  filter?: unknown;
  limit?: unknown;
  projection?: unknown;
};
} | {
  Aggregate: {
  bypass_document_validation: boolean;
  collection?: string | null;
  pipeline: unknown[];
};
} | {
  Count: {
  collection: string;
  query?: unknown;
};
} | {
  Distinct: {
  collection: string;
  query?: unknown;
};
} | {
  Update: {
  collection: string;
  updates: unknown[];
};
} | {
  Delete: {
  collection: string;
  deletes: unknown[];
};
} | {
  MapReduce: {
  collection: string;
};
};

export interface MongoFinding {
  code: MongoCode;
  message: string;
}

export interface MongoInput {
  declared_version: string;
  product: string;
  request: MongoRequest;
}

export type MongoInvalidCode = 'Malformed' | 'TooLarge' | 'UnknownTypeTag';

export interface MongoPayload {
  collection?: string | null;
  command: string;
  contract_version: 'mongodb-analysis/1';
  findings: MongoFinding[];
}

export type MongoRequest = {
  Command: MongoCommand;
} | {
  Unsupported: {
  name: string;
};
} | {
  Invalid: {
  code: MongoInvalidCode;
  message: string;
};
};

export type Newline = 'lf' | 'crlf' | 'auto';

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
  node_id?: string | null;
  params: { [key: string]: ParamValue };
  rule: string;
}

export interface PlanInput {
  dialect: string;
  format_id: string;
  payload: string;
  plan003_ratio_min?: number | null;
  product_version?: string | null;
  source_kind?: PlanSourceKind;
  sql?: string | null;
}

export interface PlanNodeFact {
  access?: string | null;
  actual_rows?: string | null;
  actual_time_ms?: string | null;
  candidate_index_count?: number | null;
  cost?: string | null;
  estimated_rows?: string | null;
  hint_columns?: number | null;
  loops?: number | null;
  node_id: string;
  operator: string;
  partitions_assigned?: string | null;
  partitions_total?: string | null;
  selected_index?: boolean | null;
  spill_events?: string | null;
  unknown?: boolean | null;
}

export interface PlanReport {
  completeness: Completeness;
  contract_version: string;
  dialect: string;
  error?: PlanError | null;
  findings: PlanFinding[];
  format_id: string;
  nodes: PlanNodeFact[];
  product_version?: string | null;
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
  allowed_schemas?: string[] | null;
  column_rules?: ColumnRuleDoc[];
  forbidden_functions?: string[];
  function_mode?: FunctionMode;
  max_complexity?: number | null;
  max_in_values?: number | null;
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

export type RedisCode = 'INPUT_MALFORMED' | 'INPUT_TOO_LARGE' | 'ARITY_MISMATCH' | 'UNKNOWN_COMMAND' | 'KEYSPACE_SCAN' | 'UNBOUNDED_READ' | 'DESTRUCTIVE_COMMAND' | 'ADMIN_COMMAND' | 'SCRIPT_EXECUTION' | 'NO_EXPIRY_WRITE';

export interface RedisFinding {
  code: RedisCode;
  message: string;
}

export interface RedisInput {
  declared_version: string;
  product: string;
  request: RedisRequest;
}

export type RedisInvalidCode = 'Malformed' | 'TooLarge' | 'ArityMismatch';

export interface RedisPayload {
  command: string;
  complexity_band: string;
  contract_version: 'redis-analysis/1';
  findings: RedisFinding[];
  key_count?: number | null;
  since: string;
}

export type RedisRequest = {
  Command: {
  args: string[];
  name: string;
};
} | {
  Unsupported: {
  name: string;
};
} | {
  Invalid: {
  code: RedisInvalidCode;
  message: string;
};
};

export interface RelatedEvidence {
  association_kind: string;
  reference_id: string;
  reference_kind: string;
  target: SourceIdentity;
}

export interface Report {
  catalog_digest?: string | null;
  code?: Code | null;
  contract_version: string;
  dialect: Dialect;
  dialect_evidence: Evidence;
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
  column?: string | null;
  depth: number;
  index: number;
  location?: Span | null;
  qualifier?: string | null;
  scope: number;
  source?: SourceKind | null;
  status: ResolveStatus;
  table?: string | null;
  text: string;
}

export interface ResolvedSection {
  columns: ResolvedColumn[];
  scopes: ScopeSummary[];
  tables: ResolvedTable[];
}

export interface ResolvedTable {
  catalog?: string | null;
  kind: SourceKind;
  location?: Span | null;
  name: string;
  schema?: string | null;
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

export type SamplingCompleteness = 'complete' | 'sampled' | 'unknown';

export interface Schema {
  complete?: boolean;
  name: string;
  tables?: Table[];
}

export type ScopeOrigin = 'cte' | 'derived' | 'subquery';

export interface ScopeSummary {
  alias?: string | null;
  index: number;
  origin?: ScopeOrigin | null;
  parent?: number | null;
}

export interface SemanticFinding {
  location?: Span | null;
  message: string;
  params: { [key: string]: ParamValue };
  rule: string;
  severity: SemanticSeverity;
  statement: number;
  suggestion?: string | null;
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
  params: { [key: string]: ParamValue };
  severity: Severity;
}

export interface SlimSemantic {
  params: { [key: string]: ParamValue };
  rule: string;
  severity: SemanticSeverity;
}

export interface SourceIdentity {
  namespace: string;
  native_id: string;
  scope: { [key: string]: string };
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
  comment?: string | null;
  complete?: boolean;
  foreign_keys?: ForeignKey[];
  indexes?: IndexDefinition[];
  indexes_complete?: boolean;
  name: string;
  primary_key?: string[] | null;
  tags?: string[];
}

export type TableKind = 'base' | 'cte' | 'function';

export interface TableRef {
  kind: TableKind;
  name: string;
  schema?: string | null;
}

export interface TimeWindow {
  end: number;
  start: number;
  unit: TimeWindowUnit;
}

export type TimeWindowUnit = 'ms' | 's' | 'm' | 'h' | 'd';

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
  ranking?: RankedGroup[] | null;
  record_count: number;
  related_evidence: RelatedEvidence[];
  skipped: WorkloadSkip[];
  status: WorkloadStatus;
}

export interface WorkloadSkip {
  identity_namespace?: string | null;
  identity_native_id?: string | null;
  metric_id?: string | null;
  reason: string;
}

export type WorkloadStatus = 'PASS' | 'BLOCKED' | 'ERROR';

