// 生成物：gen_go_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：go_types_sync 测试会重新生成并逐字节比对。可空字段为指针（omitempty）。

package liannu

import "encoding/json"

type Analysis struct {
	Advisory AdvisoryReport `json:"advisory"`
	Lineage LineageOutput `json:"lineage"`
	Profile Profile `json:"profile"`
	Report Report `json:"report"`
	Semantic []SemanticFinding `json:"semantic"`
}

type Catalog struct {
	CaseSensitive *bool `json:"case_sensitive,"`
	DefaultSchema json.RawMessage `json:"default_schema,"`
	Dialect json.RawMessage `json:"dialect,"`
	Schemas []Schema `json:"schemas"`
	SearchPath []string `json:"search_path,"`
	Version int64 `json:"version"`
}

type DefaultPolicyDoc struct {
	Dialect string `json:"dialect"`
	Policy PolicyDoc `json:"policy"`
	RegistryVersion string `json:"registry_version"`
	Tier string `json:"tier"`
}

type FormatOptions struct {
	CommaPosition *CommaPosition `json:"comma_position,"`
	Indent *int64 `json:"indent,"`
	IndentStyle *IndentStyle `json:"indent_style,"`
	KeywordCase *KeywordCase `json:"keyword_case,"`
	Layout *Layout `json:"layout,"`
	LineWidth *int64 `json:"line_width,"`
	LinesBetweenStatements *int64 `json:"lines_between_statements,"`
	Newline *Newline `json:"newline,"`
}

type FormatReport = json.RawMessage

type GuardResult = json.RawMessage

type InterpretationReport struct {
	Code json.RawMessage `json:"code,"`
	ContractVersion string `json:"contract_version"`
	Findings []SlimFinding `json:"findings"`
	LineageMermaid string `json:"lineage_mermaid"`
	ProfileSummary ProfileSummary `json:"profile_summary"`
	Reason json.RawMessage `json:"reason,"`
	Semantic []SlimSemantic `json:"semantic"`
	Unresolved []string `json:"unresolved"`
	Verdict Verdict `json:"verdict"`
}

type PlanInput struct {
	Dialect string `json:"dialect"`
	FormatId string `json:"format_id"`
	Payload string `json:"payload"`
	ProductVersion json.RawMessage `json:"product_version,"`
	SourceKind json.RawMessage `json:"source_kind,"`
	Sql json.RawMessage `json:"sql,"`
}

type PlanReport struct {
	Completeness Completeness `json:"completeness"`
	ContractVersion string `json:"contract_version"`
	Dialect string `json:"dialect"`
	Error *PlanError `json:"error,"`
	Findings []PlanFinding `json:"findings"`
	FormatId string `json:"format_id"`
	Nodes []PlanNodeFact `json:"nodes"`
	ProductVersion json.RawMessage `json:"product_version,"`
	SkippedRules []PlanSkippedRule `json:"skipped_rules"`
	SourceKind json.RawMessage `json:"source_kind"`
	SourceVerified bool `json:"source_verified"`
	Status PlanStatus `json:"status"`
}

type WorkloadReport struct {
	Completeness []string `json:"completeness"`
	ContractVersion string `json:"contract_version"`
	Dialect Dialect `json:"dialect"`
	Findings []WorkloadFinding `json:"findings"`
	Groups []IdentityGroup `json:"groups"`
	ObservedStats []ObservedStats `json:"observed_stats"`
	Ranking json.RawMessage `json:"ranking,"`
	RecordCount int64 `json:"record_count"`
	RelatedEvidence []RelatedEvidence `json:"related_evidence"`
	Skipped []WorkloadSkip `json:"skipped"`
	Status WorkloadStatus `json:"status"`
}

type Advisory struct {
	Fix *FixDetail `json:"fix,"`
	Level AdvisoryLevel `json:"level"`
	Location *Span `json:"location,"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Statement int64 `json:"statement"`
	Suggestion json.RawMessage `json:"suggestion,"`
}

type AdvisoryLevel string

const (
	AdvisoryLevelERROR AdvisoryLevel = "error"
	AdvisoryLevelWARNING AdvisoryLevel = "warning"
	AdvisoryLevelHINT AdvisoryLevel = "hint"
)

type AdvisoryReport struct {
	Advisories []Advisory `json:"advisories"`
	ContractVersion string `json:"contract_version"`
	SkippedRules []SkippedRule `json:"skipped_rules"`
}

type Column struct {
	Comment json.RawMessage `json:"comment,"`
	Name string `json:"name"`
	Nullable *bool `json:"nullable,"`
	Tags []string `json:"tags,"`
	Type_ json.RawMessage `json:"type,"`
}

type ColumnRuleDoc struct {
	Action json.RawMessage `json:"action"`
	Select_ json.RawMessage `json:"select"`
}

type CommaPosition string

const (
	CommaPositionTRAILING CommaPosition = "trailing"
	CommaPositionLEADING CommaPosition = "leading"
)

type CompareOp string

const (
	CompareOpEQ CompareOp = "eq"
	CompareOpNOT_EQ CompareOp = "not_eq"
	CompareOpLT CompareOp = "lt"
	CompareOpLT_EQ CompareOp = "lt_eq"
	CompareOpGT CompareOp = "gt"
	CompareOpGT_EQ CompareOp = "gt_eq"
	CompareOpLIKE CompareOp = "like"
)

type Completeness string

const (
	CompletenessCOMPLETE Completeness = "complete"
	CompletenessPARTIAL Completeness = "partial"
)

type ComplexityBand string

const (
	ComplexityBandLOW ComplexityBand = "low"
	ComplexityBandMEDIUM ComplexityBand = "medium"
	ComplexityBandHIGH ComplexityBand = "high"
)

type Decimal struct {
	Coefficient int64 `json:"coefficient"`
	Scale int64 `json:"scale"`
}

type Dialect string

const (
	DialectPOSTGRES Dialect = "postgres"
	DialectMYSQL Dialect = "mysql"
	DialectORACLE Dialect = "oracle"
	DialectMSSQL Dialect = "mssql"
	DialectSQLITE Dialect = "sqlite"
	DialectCLICKHOUSE Dialect = "clickhouse"
	DialectDUCKDB Dialect = "duckdb"
	DialectSNOWFLAKE Dialect = "snowflake"
	DialectBIGQUERY Dialect = "bigquery"
	DialectREDSHIFT Dialect = "redshift"
	DialectHIVE Dialect = "hive"
	DialectSPARK Dialect = "spark"
	DialectDATABRICKS Dialect = "databricks"
	DialectTERADATA Dialect = "teradata"
)

type Evidence string

const (
	EvidenceA Evidence = "A"
	EvidenceB Evidence = "B"
)

type Finding struct {
	Code json.RawMessage `json:"code"`
	Location *Span `json:"location,"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Severity json.RawMessage `json:"severity"`
	Statement int64 `json:"statement"`
	Suggestion json.RawMessage `json:"suggestion,"`
}

type Fingerprint struct {
	Algorithm string `json:"algorithm"`
	Hash string `json:"hash"`
}

type FixCategory string

const (
	FixCategoryNONE FixCategory = "none"
	FixCategorySAFE FixCategory = "safe"
	FixCategoryUNSAFE FixCategory = "unsafe"
)

type FixDetail struct {
	EndByte int64 `json:"end_byte"`
	Replacement string `json:"replacement"`
	Safety FixCategory `json:"safety"`
	StartByte int64 `json:"start_byte"`
}

type ForeignKey struct {
	Cardinality *string `json:"cardinality,"`
	Columns []string `json:"columns"`
	RefColumns []string `json:"ref_columns"`
	RefSchema json.RawMessage `json:"ref_schema,"`
	RefTable string `json:"ref_table"`
}

type IdentityGroup struct {
	Identity SourceIdentity `json:"identity"`
	LiannuFingerprint json.RawMessage `json:"liannu_fingerprint,"`
}

type IndentStyle string

const (
	IndentStyleSPACE IndentStyle = "space"
	IndentStyleTAB IndentStyle = "tab"
)

type IndexDefinition struct {
	KeyParts []json.RawMessage `json:"key_parts,"`
	Method json.RawMessage `json:"method,"`
	Name string `json:"name"`
	Unique *bool `json:"unique,"`
}

type JoinEdge struct {
	Cartesian bool `json:"cartesian"`
	EquijoinPairs [][]any `json:"equijoin_pairs"`
	Kind string `json:"kind"`
	Left string `json:"left"`
	Right string `json:"right"`
}

type KeywordCase string

const (
	KeywordCaseUPPER KeywordCase = "upper"
	KeywordCaseLOWER KeywordCase = "lower"
	KeywordCasePRESERVE KeywordCase = "preserve"
)

type Layout string

const (
	LayoutADAPTIVE Layout = "adaptive"
	LayoutEXPANDED Layout = "expanded"
)

type LineageEdge struct {
	Relation json.RawMessage `json:"relation"`
	SourceColumn json.RawMessage `json:"source_column,"`
	SourceTable json.RawMessage `json:"source_table,"`
	Target string `json:"target"`
	TargetScope int64 `json:"target_scope"`
}

type LineageOutput struct {
	ContractVersion string `json:"contract_version"`
	Edges []LineageEdge `json:"edges"`
	Mermaid string `json:"mermaid"`
	Openlineage json.RawMessage `json:"openlineage,"`
}

type Metrics struct {
	AggregateFunctions int64 `json:"aggregate_functions"`
	CaseCount int64 `json:"case_count"`
	Ctes int64 `json:"ctes"`
	DerivedTables int64 `json:"derived_tables"`
	DistinctFunctions int64 `json:"distinct_functions"`
	FunctionCalls int64 `json:"function_calls"`
	Joins int64 `json:"joins"`
	Literals int64 `json:"literals"`
	MaxInListLength int64 `json:"max_in_list_length"`
	NestingDepth int64 `json:"nesting_depth"`
	OrCount int64 `json:"or_count"`
	Predicates int64 `json:"predicates"`
	SelectItems int64 `json:"select_items"`
	SetOperationBranches int64 `json:"set_operation_branches"`
	Subqueries int64 `json:"subqueries"`
	Tables int64 `json:"tables"`
	Wildcards int64 `json:"wildcards"`
	WindowFunctions int64 `json:"window_functions"`
}

type Newline string

const (
	NewlineLF Newline = "lf"
	NewlineCR_LF Newline = "cr_lf"
)

type ObservedStats struct {
	Count Decimal `json:"count"`
	Identity SourceIdentity `json:"identity"`
	Max Decimal `json:"max"`
	Mean *Decimal `json:"mean,"`
	MetricId string `json:"metric_id"`
	Min Decimal `json:"min"`
	Sum Decimal `json:"sum"`
	Unit string `json:"unit"`
}

type PlanError struct {
	Code PlanErrorCode `json:"code"`
	Message string `json:"message"`
}

type PlanErrorCode string

const (
	PlanErrorCodePLAN_DIALECT_UNKNOWN PlanErrorCode = "PLAN_DIALECT_UNKNOWN"
	PlanErrorCodePLAN_FORMAT_UNKNOWN PlanErrorCode = "PLAN_FORMAT_UNKNOWN"
	PlanErrorCodePLAN_VERSION_UNSUPPORTED PlanErrorCode = "PLAN_VERSION_UNSUPPORTED"
	PlanErrorCodePLAN_PAYLOAD_MISSING PlanErrorCode = "PLAN_PAYLOAD_MISSING"
	PlanErrorCodePLAN_PAYLOAD_TOO_LARGE PlanErrorCode = "PLAN_PAYLOAD_TOO_LARGE"
	PlanErrorCodePLAN_DEPTH_EXCEEDED PlanErrorCode = "PLAN_DEPTH_EXCEEDED"
	PlanErrorCodePLAN_NODE_LIMIT_EXCEEDED PlanErrorCode = "PLAN_NODE_LIMIT_EXCEEDED"
	PlanErrorCodePLAN_INPUT_MALFORMED PlanErrorCode = "PLAN_INPUT_MALFORMED"
	PlanErrorCodePLAN_SOURCE_UNSUPPORTED PlanErrorCode = "PLAN_SOURCE_UNSUPPORTED"
)

type PlanFinding struct {
	Message string `json:"message"`
	NodeId json.RawMessage `json:"node_id,"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
}

type PlanNodeFact struct {
	Access json.RawMessage `json:"access,"`
	ActualRows json.RawMessage `json:"actual_rows,"`
	ActualTimeMs json.RawMessage `json:"actual_time_ms,"`
	CandidateIndexCount json.RawMessage `json:"candidate_index_count,"`
	Cost json.RawMessage `json:"cost,"`
	EstimatedRows json.RawMessage `json:"estimated_rows,"`
	HintColumns json.RawMessage `json:"hint_columns,"`
	Loops json.RawMessage `json:"loops,"`
	NodeId string `json:"node_id"`
	Operator string `json:"operator"`
	PartitionsAssigned json.RawMessage `json:"partitions_assigned,"`
	PartitionsTotal json.RawMessage `json:"partitions_total,"`
	SelectedIndex json.RawMessage `json:"selected_index,"`
	SpillEvents json.RawMessage `json:"spill_events,"`
	Unknown json.RawMessage `json:"unknown,"`
}

type PlanSkippedRule struct {
	Reason string `json:"reason"`
	Rule string `json:"rule"`
}

type PlanStatus string

const (
	PlanStatusPASS PlanStatus = "PASS"
	PlanStatusBLOCKED PlanStatus = "BLOCKED"
	PlanStatusERROR PlanStatus = "ERROR"
)

type PolicyDoc struct {
	AllowNondeterministic *bool `json:"allow_nondeterministic,"`
	AllowedFunctions []string `json:"allowed_functions,"`
	AllowedSchemas json.RawMessage `json:"allowed_schemas,"`
	ColumnRules []ColumnRuleDoc `json:"column_rules,"`
	ForbiddenFunctions []string `json:"forbidden_functions,"`
	FunctionMode json.RawMessage `json:"function_mode,"`
	MaxComplexity json.RawMessage `json:"max_complexity,"`
	MaxInValues json.RawMessage `json:"max_in_values,"`
	ReservedSchemas []string `json:"reserved_schemas,"`
	ReservedTableNames []string `json:"reserved_table_names,"`
	ReservedTablePrefixes []string `json:"reserved_table_prefixes,"`
	RowRules []RowRuleDoc `json:"row_rules,"`
	UseDialectDefaults *bool `json:"use_dialect_defaults,"`
}

type Position struct {
	Column int64 `json:"column"`
	Line int64 `json:"line"`
	Offset int64 `json:"offset"`
}

type Profile struct {
	ComplexityBand ComplexityBand `json:"complexity_band"`
	ComplexityScore int64 `json:"complexity_score"`
	ContractVersion string `json:"contract_version"`
	Fingerprint Fingerprint `json:"fingerprint"`
	JoinGraph []JoinEdge `json:"join_graph"`
	Metrics Metrics `json:"metrics"`
	ReadTables []string `json:"read_tables"`
	WriteTables []string `json:"write_tables"`
}

type ProfileSummary struct {
	ComplexityBand string `json:"complexity_band"`
	ComplexityScore int64 `json:"complexity_score"`
	Fingerprint string `json:"fingerprint"`
	Joins int64 `json:"joins"`
	MaxInListLength int64 `json:"max_in_list_length"`
	Tables int64 `json:"tables"`
}

type RankedGroup struct {
	Identity SourceIdentity `json:"identity"`
	MetricId string `json:"metric_id"`
	Statistic string `json:"statistic"`
	Temporality string `json:"temporality"`
	Unit string `json:"unit"`
	Value Decimal `json:"value"`
}

type RelatedEvidence struct {
	AssociationKind string `json:"association_kind"`
	ReferenceId string `json:"reference_id"`
	ReferenceKind string `json:"reference_kind"`
	Target SourceIdentity `json:"target"`
}

type Report struct {
	CatalogDigest json.RawMessage `json:"catalog_digest,"`
	Code json.RawMessage `json:"code,"`
	ContractVersion string `json:"contract_version"`
	Dialect Dialect `json:"dialect"`
	DialectEvidence Evidence `json:"dialect_evidence"`
	DialectTier Tier `json:"dialect_tier"`
	EngineVersion string `json:"engine_version"`
	Findings []Finding `json:"findings"`
	MainTable *TableRef `json:"main_table,"`
	Reason string `json:"reason"`
	Resolved *ResolvedSection `json:"resolved,"`
	StatementCount int64 `json:"statement_count"`
	Statements []StatementInfo `json:"statements"`
	Tables []TableRef `json:"tables"`
	Verdict Verdict `json:"verdict"`
}

type ResolvedColumn struct {
	Column json.RawMessage `json:"column,"`
	Depth int64 `json:"depth"`
	Index int64 `json:"index"`
	Location *Span `json:"location,"`
	Qualifier json.RawMessage `json:"qualifier,"`
	Scope int64 `json:"scope"`
	Source json.RawMessage `json:"source,"`
	Status json.RawMessage `json:"status"`
	Table json.RawMessage `json:"table,"`
	Text string `json:"text"`
}

type ResolvedSection struct {
	Columns []ResolvedColumn `json:"columns"`
	Scopes []ScopeSummary `json:"scopes"`
	Tables []ResolvedTable `json:"tables"`
}

type ResolvedTable struct {
	Catalog json.RawMessage `json:"catalog,"`
	Kind json.RawMessage `json:"kind"`
	Location *Span `json:"location,"`
	Name string `json:"name"`
	Schema json.RawMessage `json:"schema,"`
}

type RowRuleDoc struct {
	Predicate json.RawMessage `json:"predicate"`
	Table string `json:"table"`
}

type Schema struct {
	Complete *bool `json:"complete,"`
	Name string `json:"name"`
	Tables []Table `json:"tables,"`
}

type ScopeSummary struct {
	Alias json.RawMessage `json:"alias,"`
	Index int64 `json:"index"`
	Origin json.RawMessage `json:"origin,"`
	Parent json.RawMessage `json:"parent,"`
}

type SemanticFinding struct {
	Location *Span `json:"location,"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Severity json.RawMessage `json:"severity"`
	Statement int64 `json:"statement"`
	Suggestion json.RawMessage `json:"suggestion,"`
}

type SkippedRule struct {
	Missing string `json:"missing"`
	Rule string `json:"rule"`
}

type SlimFinding struct {
	Code json.RawMessage `json:"code"`
	Location *Span `json:"location,"`
	Params map[string]json.RawMessage `json:"params"`
	Severity json.RawMessage `json:"severity"`
}

type SlimSemantic struct {
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Severity json.RawMessage `json:"severity"`
}

type SourceIdentity struct {
	Namespace string `json:"namespace"`
	NativeId string `json:"native_id"`
	Scope map[string]json.RawMessage `json:"scope"`
}

type Span struct {
	End Position `json:"end"`
	Start Position `json:"start"`
}

type StatementInfo struct {
	Index int64 `json:"index"`
	Kind string `json:"kind"`
	Readonly bool `json:"readonly"`
}

type Table struct {
	Columns []Column `json:"columns,"`
	Comment json.RawMessage `json:"comment,"`
	Complete *bool `json:"complete,"`
	ForeignKeys []ForeignKey `json:"foreign_keys,"`
	Indexes []IndexDefinition `json:"indexes,"`
	IndexesComplete *bool `json:"indexes_complete,"`
	Name string `json:"name"`
	PrimaryKey json.RawMessage `json:"primary_key,"`
	Tags []string `json:"tags,"`
}

type TableKind string

const (
	TableKindBASE TableKind = "base"
	TableKindCTE TableKind = "cte"
	TableKindFUNCTION TableKind = "function"
)

type TableRef struct {
	Kind TableKind `json:"kind"`
	Name string `json:"name"`
	Schema json.RawMessage `json:"schema,"`
}

type Tier string

const (
	TierCERTIFIED Tier = "certified"
	TierEXPERIMENTAL Tier = "experimental"
)

type Verdict string

const (
	VerdictPASS Verdict = "PASS"
	VerdictBLOCKED Verdict = "BLOCKED"
	VerdictERROR Verdict = "ERROR"
)

type WorkloadFinding struct {
	Identity SourceIdentity `json:"identity"`
	MetricId string `json:"metric_id"`
	Observed Decimal `json:"observed"`
	ObservedInput bool `json:"observed_input"`
	Statistic string `json:"statistic"`
	Temporality string `json:"temporality"`
	ThresholdOp string `json:"threshold_op"`
	ThresholdValue Decimal `json:"threshold_value"`
	Unit string `json:"unit"`
}

type WorkloadSkip struct {
	IdentityNamespace json.RawMessage `json:"identity_namespace,"`
	IdentityNativeId json.RawMessage `json:"identity_native_id,"`
	MetricId json.RawMessage `json:"metric_id,"`
	Reason string `json:"reason"`
}

type WorkloadStatus string

const (
	WorkloadStatusPASS WorkloadStatus = "PASS"
	WorkloadStatusBLOCKED WorkloadStatus = "BLOCKED"
	WorkloadStatusERROR WorkloadStatus = "ERROR"
)

