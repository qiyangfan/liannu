// 生成物：gen_go_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：go_types_sync 测试会重新生成并逐字节比对。可空字段为指针（omitempty）。

package liannu

import (
	"encoding/json"
	"math/big"
)

type Analysis struct {
	Advisory AdvisoryReport `json:"advisory"`
	Lineage LineageOutput `json:"lineage"`
	Profile Profile `json:"profile"`
	Report Report `json:"report"`
	Semantic []SemanticFinding `json:"semantic"`
}

type Catalog struct {
	CaseSensitive *bool `json:"case_sensitive,omitempty"`
	DefaultSchema *string `json:"default_schema,omitempty"`
	Dialect *string `json:"dialect,omitempty"`
	Schemas []Schema `json:"schemas"`
	SearchPath []string `json:"search_path,omitempty"`
	Version int64 `json:"version"`
}

type WorkspaceConfig struct {
	Dialect *string `json:"dialect,omitempty"`
	Dialects map[string]json.RawMessage `json:"dialects,omitempty"`
	Format map[string]json.RawMessage `json:"format,omitempty"`
	Lint map[string]json.RawMessage `json:"lint,omitempty"`
	PolicyFile *string `json:"policy_file,omitempty"`
}

type DefaultPolicyDoc struct {
	Dialect string `json:"dialect"`
	Policy PolicyDoc `json:"policy"`
	RegistryVersion string `json:"registry_version"`
	Tier string `json:"tier"`
}

type EsPayload struct {
	ContractVersion string `json:"contract_version"`
	Findings []EsFinding `json:"findings"`
	Targets []string `json:"targets"`
}

type EsInput struct {
	DeclaredVersion string `json:"declared_version"`
	Product string `json:"product"`
	Request json.RawMessage `json:"request"`
	Targets []string `json:"targets"`
}

type FormatOptions struct {
	CommaPosition *CommaPosition `json:"comma_position,omitempty"`
	Indent *int64 `json:"indent,omitempty"`
	IndentStyle *IndentStyle `json:"indent_style,omitempty"`
	KeywordCase *KeywordCase `json:"keyword_case,omitempty"`
	Layout *Layout `json:"layout,omitempty"`
	LineWidth *int64 `json:"line_width,omitempty"`
	LinesBetweenStatements *int64 `json:"lines_between_statements,omitempty"`
	Newline *Newline `json:"newline,omitempty"`
}

type FormatReport = json.RawMessage

type GuardResult = json.RawMessage

type InterpretationReport struct {
	Code *Code `json:"code,omitempty"`
	ContractVersion string `json:"contract_version"`
	Findings []SlimFinding `json:"findings"`
	LineageMermaid string `json:"lineage_mermaid"`
	ProfileSummary ProfileSummary `json:"profile_summary"`
	Reason *string `json:"reason,omitempty"`
	Semantic []SlimSemantic `json:"semantic"`
	Unresolved []string `json:"unresolved"`
	Verdict Verdict `json:"verdict"`
}

type MemcachedPayload struct {
	Command string `json:"command"`
	ContractVersion string `json:"contract_version"`
	Findings []MemcachedFinding `json:"findings"`
	KeyCount *int64 `json:"key_count,omitempty"`
}

type MemcachedInput struct {
	DeclaredVersion string `json:"declared_version"`
	Product string `json:"product"`
	Request json.RawMessage `json:"request"`
}

type MilvusPayload struct {
	Collection *string `json:"collection,omitempty"`
	ContractVersion string `json:"contract_version"`
	Endpoint string `json:"endpoint"`
	Findings []MilvusFinding `json:"findings"`
	Notes []string `json:"notes"`
	TargetDb string `json:"target_db"`
}

type MilvusInput struct {
	DeclaredVersion string `json:"declared_version"`
	Product string `json:"product"`
	Request json.RawMessage `json:"request"`
}

type ModelEnvelope struct {
	Completeness SamplingCompleteness `json:"completeness"`
	ContractVersion string `json:"contract_version"`
	DeclaredVersion string `json:"declared_version"`
	Evidence EvidenceCategory `json:"evidence"`
	Model ModelKind `json:"model"`
	Payload json.RawMessage `json:"payload"`
	Product string `json:"product"`
	TimeWindow *TimeWindow `json:"time_window,omitempty"`
	Verdict Verdict `json:"verdict"`
}

type MongoPayload struct {
	Collection *string `json:"collection,omitempty"`
	Command string `json:"command"`
	ContractVersion string `json:"contract_version"`
	Findings []MongoFinding `json:"findings"`
}

type MongoInput struct {
	DeclaredVersion string `json:"declared_version"`
	Product string `json:"product"`
	Request json.RawMessage `json:"request"`
}

type PlanInput struct {
	Dialect string `json:"dialect"`
	FormatId string `json:"format_id"`
	Payload string `json:"payload"`
	Plan003RatioMin *int64 `json:"plan003_ratio_min,omitempty"`
	ProductVersion *string `json:"product_version,omitempty"`
	SourceKind *PlanSourceKind `json:"source_kind,omitempty"`
	Sql *string `json:"sql,omitempty"`
}

type PlanReport struct {
	Completeness Completeness `json:"completeness"`
	ContractVersion string `json:"contract_version"`
	Dialect string `json:"dialect"`
	Error *PlanError `json:"error,omitempty"`
	Findings []PlanFinding `json:"findings"`
	FormatId string `json:"format_id"`
	Nodes []PlanNodeFact `json:"nodes"`
	ProductVersion *string `json:"product_version,omitempty"`
	SkippedRules []PlanSkippedRule `json:"skipped_rules"`
	SourceKind PlanSourceKind `json:"source_kind"`
	SourceVerified bool `json:"source_verified"`
	Status PlanStatus `json:"status"`
}

type RedisPayload struct {
	Command string `json:"command"`
	ComplexityBand string `json:"complexity_band"`
	ContractVersion string `json:"contract_version"`
	Findings []RedisFinding `json:"findings"`
	KeyCount *int64 `json:"key_count,omitempty"`
	Since string `json:"since"`
}

type RedisInput struct {
	DeclaredVersion string `json:"declared_version"`
	Product string `json:"product"`
	Request json.RawMessage `json:"request"`
}

type WorkloadReport struct {
	Completeness []string `json:"completeness"`
	ContractVersion string `json:"contract_version"`
	Dialect Dialect `json:"dialect"`
	Findings []WorkloadFinding `json:"findings"`
	Groups []IdentityGroup `json:"groups"`
	ObservedStats []ObservedStats `json:"observed_stats"`
	Ranking []RankedGroup `json:"ranking,omitempty"`
	RecordCount int64 `json:"record_count"`
	RelatedEvidence []RelatedEvidence `json:"related_evidence"`
	Skipped []WorkloadSkip `json:"skipped"`
	Status WorkloadStatus `json:"status"`
}

type Advisory struct {
	Fix *FixDetail `json:"fix,omitempty"`
	Level AdvisoryLevel `json:"level"`
	Location *Span `json:"location,omitempty"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Statement int64 `json:"statement"`
	Suggestion *string `json:"suggestion,omitempty"`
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

type Code string

const (
	CodePARSE_ERROR Code = "PARSE_ERROR"
	CodeDEPTH_EXCEEDED Code = "DEPTH_EXCEEDED"
	CodeSQL_TOO_LARGE Code = "SQL_TOO_LARGE"
	CodeEMPTY_STATEMENT Code = "EMPTY_STATEMENT"
	CodeBLOCKED_ROOT Code = "BLOCKED_ROOT"
	CodeBLOCKED_INTO Code = "BLOCKED_INTO"
	CodeBLOCKED_NODE Code = "BLOCKED_NODE"
	CodeBLOCKED_LOCK Code = "BLOCKED_LOCK"
	CodeFORBIDDEN_FUNC Code = "FORBIDDEN_FUNC"
	CodeCROSS_SCHEMA Code = "CROSS_SCHEMA"
	CodeRESERVED_TABLE Code = "RESERVED_TABLE"
	CodeSCOPE_NOT_APPLIED Code = "SCOPE_NOT_APPLIED"
	CodeDYNAMIC_NAME Code = "DYNAMIC_NAME"
	CodeCOLUMN_DENIED Code = "COLUMN_DENIED"
	CodeLIMIT_NOT_ENFORCED Code = "LIMIT_NOT_ENFORCED"
	CodeCATALOG_REQUIRED Code = "CATALOG_REQUIRED"
)

type CollectionOpKind string

const (
	CollectionOpKindCREATE CollectionOpKind = "create"
	CollectionOpKindDROP CollectionOpKind = "drop"
	CollectionOpKindLOAD CollectionOpKind = "load"
	CollectionOpKindRELEASE CollectionOpKind = "release"
	CollectionOpKindFLUSH CollectionOpKind = "flush"
	CollectionOpKindCOMPACT CollectionOpKind = "compact"
	CollectionOpKindCREATE_INDEX CollectionOpKind = "create_index"
	CollectionOpKindDROP_INDEX CollectionOpKind = "drop_index"
)

type Column struct {
	Comment *string `json:"comment,omitempty"`
	Name string `json:"name"`
	Nullable *bool `json:"nullable,omitempty"`
	Tags []string `json:"tags,omitempty"`
	Type_ *string `json:"type,omitempty"`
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
	Coefficient *big.Int `json:"coefficient"`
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

type EdgeRelation string

const (
	EdgeRelationDIRECT EdgeRelation = "direct"
	EdgeRelationTRANSFORM EdgeRelation = "transform"
	EdgeRelationAGGREGATE EdgeRelation = "aggregate"
	EdgeRelationCONSTANT EdgeRelation = "constant"
	EdgeRelationUNKNOWN EdgeRelation = "unknown"
)

type EsCode string

const (
	EsCodeINPUT_MALFORMED EsCode = "INPUT_MALFORMED"
	EsCodeINPUT_TOO_LARGE EsCode = "INPUT_TOO_LARGE"
	EsCodeUNKNOWN_FIELD EsCode = "UNKNOWN_FIELD"
	EsCodeUNKNOWN_QUERY_TYPE EsCode = "UNKNOWN_QUERY_TYPE"
	EsCodeUNKNOWN_AGG_TYPE EsCode = "UNKNOWN_AGG_TYPE"
	EsCodeFULL_SCAN_SHAPE EsCode = "FULL_SCAN_SHAPE"
	EsCodeLEADING_WILDCARD EsCode = "LEADING_WILDCARD"
	EsCodeSCRIPT_EXECUTION EsCode = "SCRIPT_EXECUTION"
	EsCodeDEEP_PAGINATION_WINDOW EsCode = "DEEP_PAGINATION_WINDOW"
	EsCodeUNBOUNDED_AGGREGATION EsCode = "UNBOUNDED_AGGREGATION"
	EsCodePARTIAL_RESULTS EsCode = "PARTIAL_RESULTS"
	EsCodeFIELD_EXPOSURE EsCode = "FIELD_EXPOSURE"
	EsCodeEXPENSIVE_TERM_SHAPE EsCode = "EXPENSIVE_TERM_SHAPE"
	EsCodeALL_FIELDS_QUERY EsCode = "ALL_FIELDS_QUERY"
)

type EsFinding struct {
	Code EsCode `json:"code"`
	Message string `json:"message"`
}

type EsInvalidCode string

const (
	EsInvalidCodeMALFORMED EsInvalidCode = "Malformed"
	EsInvalidCodeTOOLARGE EsInvalidCode = "TooLarge"
	EsInvalidCodeUNKNOWNFIELD EsInvalidCode = "UnknownField"
	EsInvalidCodeUNKNOWNQUERYTYPE EsInvalidCode = "UnknownQueryType"
	EsInvalidCodeUNKNOWNAGGTYPE EsInvalidCode = "UnknownAggType"
)

type Evidence string

const (
	EvidenceA Evidence = "A"
	EvidenceB Evidence = "B"
)

type EvidenceCategory string

const (
	EvidenceCategorySTATIC_REQUEST EvidenceCategory = "static_request"
	EvidenceCategoryPLAN EvidenceCategory = "plan"
	EvidenceCategoryRUNTIME_SAMPLE EvidenceCategory = "runtime_sample"
	EvidenceCategoryAGGREGATE EvidenceCategory = "aggregate"
)

type Finding struct {
	Code Code `json:"code"`
	Location *Span `json:"location,omitempty"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Severity Severity `json:"severity"`
	Statement int64 `json:"statement"`
	Suggestion *string `json:"suggestion,omitempty"`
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
	Cardinality *string `json:"cardinality,omitempty"`
	Columns []string `json:"columns"`
	RefColumns []string `json:"ref_columns"`
	RefSchema *string `json:"ref_schema,omitempty"`
	RefTable string `json:"ref_table"`
}

type FunctionMode string

const (
	FunctionModeDENY FunctionMode = "deny"
	FunctionModeSTRICT FunctionMode = "strict"
)

type IdentityGroup struct {
	Identity SourceIdentity `json:"identity"`
	LiannuFingerprint *string `json:"liannu_fingerprint,omitempty"`
}

type IndentStyle string

const (
	IndentStyleSPACE IndentStyle = "space"
	IndentStyleTAB IndentStyle = "tab"
)

type IndexDefinition struct {
	KeyParts []json.RawMessage `json:"key_parts,omitempty"`
	Method *string `json:"method,omitempty"`
	Name string `json:"name"`
	Unique *bool `json:"unique,omitempty"`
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
	Relation EdgeRelation `json:"relation"`
	SourceColumn *string `json:"source_column,omitempty"`
	SourceTable *string `json:"source_table,omitempty"`
	Target string `json:"target"`
	TargetScope int64 `json:"target_scope"`
}

type LineageOutput struct {
	ContractVersion string `json:"contract_version"`
	Edges []LineageEdge `json:"edges"`
	Mermaid string `json:"mermaid"`
	Openlineage json.RawMessage `json:"openlineage,omitempty"`
}

type MemcachedCode string

const (
	MemcachedCodeINPUT_MALFORMED MemcachedCode = "INPUT_MALFORMED"
	MemcachedCodeINPUT_TOO_LARGE MemcachedCode = "INPUT_TOO_LARGE"
	MemcachedCodeARITY_MISMATCH MemcachedCode = "ARITY_MISMATCH"
	MemcachedCodeUNKNOWN_COMMAND MemcachedCode = "UNKNOWN_COMMAND"
	MemcachedCodeKEYSPACE_SCAN MemcachedCode = "KEYSPACE_SCAN"
	MemcachedCodeDESTRUCTIVE_COMMAND MemcachedCode = "DESTRUCTIVE_COMMAND"
	MemcachedCodeADMIN_COMMAND MemcachedCode = "ADMIN_COMMAND"
)

type MemcachedFinding struct {
	Code MemcachedCode `json:"code"`
	Message string `json:"message"`
}

type MemcachedInvalidCode string

const (
	MemcachedInvalidCodeMALFORMED MemcachedInvalidCode = "Malformed"
	MemcachedInvalidCodeTOOLARGE MemcachedInvalidCode = "TooLarge"
	MemcachedInvalidCodeARITYMISMATCH MemcachedInvalidCode = "ArityMismatch"
)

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

type MilvusCode string

const (
	MilvusCodeINPUT_MALFORMED MilvusCode = "INPUT_MALFORMED"
	MilvusCodeINPUT_TOO_LARGE MilvusCode = "INPUT_TOO_LARGE"
	MilvusCodeUNKNOWN_ENDPOINT MilvusCode = "UNKNOWN_ENDPOINT"
	MilvusCodeUNKNOWN_FIELD MilvusCode = "UNKNOWN_FIELD"
	MilvusCodeNO_FILTER MilvusCode = "NO_FILTER"
	MilvusCodeUNBOUNDED_LIMIT MilvusCode = "UNBOUNDED_LIMIT"
	MilvusCodeVECTOR_FIELD_EGRESS MilvusCode = "VECTOR_FIELD_EGRESS"
	MilvusCodeFULL_COLLECTION_SCOPE MilvusCode = "FULL_COLLECTION_SCOPE"
	MilvusCodeEMBEDDED_LITERAL MilvusCode = "EMBEDDED_LITERAL"
	MilvusCodeEXTREME_ANN_PARAMS MilvusCode = "EXTREME_ANN_PARAMS"
	MilvusCodeRANGE_INVERSION MilvusCode = "RANGE_INVERSION"
	MilvusCodeWIDE_DELETE MilvusCode = "WIDE_DELETE"
	MilvusCodeINSERT_BULK_FACT MilvusCode = "INSERT_BULK_FACT"
	MilvusCodeCOLLECTION_MANAGEMENT MilvusCode = "COLLECTION_MANAGEMENT"
)

type MilvusFinding struct {
	Code MilvusCode `json:"code"`
	Message string `json:"message"`
}

type MilvusInvalidCode string

const (
	MilvusInvalidCodeMALFORMED MilvusInvalidCode = "Malformed"
	MilvusInvalidCodeTOOLARGE MilvusInvalidCode = "TooLarge"
	MilvusInvalidCodeUNKNOWNENDPOINT MilvusInvalidCode = "UnknownEndpoint"
	MilvusInvalidCodeUNKNOWNFIELD MilvusInvalidCode = "UnknownField"
)

type ModelKind string

const (
	ModelKindMONGODB ModelKind = "mongodb"
	ModelKindELASTICSEARCH ModelKind = "elasticsearch"
	ModelKindREDIS ModelKind = "redis"
	ModelKindMILVUS ModelKind = "milvus"
	ModelKindMEMCACHED ModelKind = "memcached"
)

type MongoCode string

const (
	MongoCodeINPUT_MALFORMED MongoCode = "INPUT_MALFORMED"
	MongoCodeINPUT_TOO_LARGE MongoCode = "INPUT_TOO_LARGE"
	MongoCodeUNKNOWN_TYPE_TAG MongoCode = "UNKNOWN_TYPE_TAG"
	MongoCodeUNSUPPORTED_COMMAND MongoCode = "UNSUPPORTED_COMMAND"
	MongoCodeSERVER_SIDE_JS MongoCode = "SERVER_SIDE_JS"
	MongoCodeUNBOUNDED_FIND MongoCode = "UNBOUNDED_FIND"
	MongoCodeFULL_SCAN_SHAPE MongoCode = "FULL_SCAN_SHAPE"
	MongoCodeFIELD_EXPOSURE MongoCode = "FIELD_EXPOSURE"
	MongoCodeAGGREGATION_FAN_OUT MongoCode = "AGGREGATION_FAN_OUT"
	MongoCodeUNBOUNDED_AGGREGATION MongoCode = "UNBOUNDED_AGGREGATION"
	MongoCodeAGGREGATION_WRITE_STAGE MongoCode = "AGGREGATION_WRITE_STAGE"
	MongoCodePRIVILEGED_META_STAGE MongoCode = "PRIVILEGED_META_STAGE"
	MongoCodeWRITE_ALL_DOCS MongoCode = "WRITE_ALL_DOCS"
)

type MongoFinding struct {
	Code MongoCode `json:"code"`
	Message string `json:"message"`
}

type MongoInvalidCode string

const (
	MongoInvalidCodeMALFORMED MongoInvalidCode = "Malformed"
	MongoInvalidCodeTOOLARGE MongoInvalidCode = "TooLarge"
	MongoInvalidCodeUNKNOWNTYPETAG MongoInvalidCode = "UnknownTypeTag"
)

type Newline string

const (
	NewlineLF Newline = "lf"
	NewlineCRLF Newline = "crlf"
	NewlineAUTO Newline = "auto"
)

type ObservedStats struct {
	Count Decimal `json:"count"`
	Identity SourceIdentity `json:"identity"`
	Max Decimal `json:"max"`
	Mean *Decimal `json:"mean,omitempty"`
	MetricId string `json:"metric_id"`
	Min Decimal `json:"min"`
	Sum Decimal `json:"sum"`
	Unit string `json:"unit"`
}

type PassthroughReason string

const (
	PassthroughReasonUNSUPPORTED_CONSTRUCT PassthroughReason = "unsupported_construct"
	PassthroughReasonPARSE_ERROR PassthroughReason = "parse_error"
	PassthroughReasonINVALID_OPTIONS PassthroughReason = "invalid_options"
	PassthroughReasonINPUT_TOO_LARGE PassthroughReason = "input_too_large"
	PassthroughReasonDEPTH_EXCEEDED PassthroughReason = "depth_exceeded"
)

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
	NodeId *string `json:"node_id,omitempty"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
}

type PlanNodeFact struct {
	Access *string `json:"access,omitempty"`
	ActualRows *string `json:"actual_rows,omitempty"`
	ActualTimeMs *string `json:"actual_time_ms,omitempty"`
	CandidateIndexCount *int64 `json:"candidate_index_count,omitempty"`
	Cost *string `json:"cost,omitempty"`
	EstimatedRows *string `json:"estimated_rows,omitempty"`
	HintColumns *int64 `json:"hint_columns,omitempty"`
	Loops *int64 `json:"loops,omitempty"`
	NodeId string `json:"node_id"`
	Operator string `json:"operator"`
	PartitionsAssigned *string `json:"partitions_assigned,omitempty"`
	PartitionsTotal *string `json:"partitions_total,omitempty"`
	SelectedIndex *bool `json:"selected_index,omitempty"`
	SpillEvents *string `json:"spill_events,omitempty"`
	Unknown *bool `json:"unknown,omitempty"`
}

type PlanSkippedRule struct {
	Reason string `json:"reason"`
	Rule string `json:"rule"`
}

type PlanSourceKind string

const (
	PlanSourceKindACTUAL PlanSourceKind = "actual"
	PlanSourceKindDYNAMIC PlanSourceKind = "dynamic"
	PlanSourceKindESTIMATED PlanSourceKind = "estimated"
)

type PlanStatus string

const (
	PlanStatusPASS PlanStatus = "PASS"
	PlanStatusBLOCKED PlanStatus = "BLOCKED"
	PlanStatusERROR PlanStatus = "ERROR"
)

type PolicyDoc struct {
	AllowNondeterministic *bool `json:"allow_nondeterministic,omitempty"`
	AllowedFunctions []string `json:"allowed_functions,omitempty"`
	AllowedSchemas []string `json:"allowed_schemas,omitempty"`
	ColumnRules []ColumnRuleDoc `json:"column_rules,omitempty"`
	ForbiddenFunctions []string `json:"forbidden_functions,omitempty"`
	FunctionMode *FunctionMode `json:"function_mode,omitempty"`
	MaxComplexity *int64 `json:"max_complexity,omitempty"`
	MaxInValues *int64 `json:"max_in_values,omitempty"`
	ReservedSchemas []string `json:"reserved_schemas,omitempty"`
	ReservedTableNames []string `json:"reserved_table_names,omitempty"`
	ReservedTablePrefixes []string `json:"reserved_table_prefixes,omitempty"`
	RowRules []RowRuleDoc `json:"row_rules,omitempty"`
	UseDialectDefaults *bool `json:"use_dialect_defaults,omitempty"`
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

type RedisCode string

const (
	RedisCodeINPUT_MALFORMED RedisCode = "INPUT_MALFORMED"
	RedisCodeINPUT_TOO_LARGE RedisCode = "INPUT_TOO_LARGE"
	RedisCodeARITY_MISMATCH RedisCode = "ARITY_MISMATCH"
	RedisCodeUNKNOWN_COMMAND RedisCode = "UNKNOWN_COMMAND"
	RedisCodeKEYSPACE_SCAN RedisCode = "KEYSPACE_SCAN"
	RedisCodeUNBOUNDED_READ RedisCode = "UNBOUNDED_READ"
	RedisCodeDESTRUCTIVE_COMMAND RedisCode = "DESTRUCTIVE_COMMAND"
	RedisCodeADMIN_COMMAND RedisCode = "ADMIN_COMMAND"
	RedisCodeSCRIPT_EXECUTION RedisCode = "SCRIPT_EXECUTION"
	RedisCodeNO_EXPIRY_WRITE RedisCode = "NO_EXPIRY_WRITE"
)

type RedisFinding struct {
	Code RedisCode `json:"code"`
	Message string `json:"message"`
}

type RedisInvalidCode string

const (
	RedisInvalidCodeMALFORMED RedisInvalidCode = "Malformed"
	RedisInvalidCodeTOOLARGE RedisInvalidCode = "TooLarge"
	RedisInvalidCodeARITYMISMATCH RedisInvalidCode = "ArityMismatch"
)

type RelatedEvidence struct {
	AssociationKind string `json:"association_kind"`
	ReferenceId string `json:"reference_id"`
	ReferenceKind string `json:"reference_kind"`
	Target SourceIdentity `json:"target"`
}

type Report struct {
	CatalogDigest *string `json:"catalog_digest,omitempty"`
	Code *Code `json:"code,omitempty"`
	ContractVersion string `json:"contract_version"`
	Dialect Dialect `json:"dialect"`
	DialectEvidence Evidence `json:"dialect_evidence"`
	EngineVersion string `json:"engine_version"`
	Findings []Finding `json:"findings"`
	MainTable *TableRef `json:"main_table,omitempty"`
	Reason string `json:"reason"`
	Resolved *ResolvedSection `json:"resolved,omitempty"`
	StatementCount int64 `json:"statement_count"`
	Statements []StatementInfo `json:"statements"`
	Tables []TableRef `json:"tables"`
	Verdict Verdict `json:"verdict"`
}

type ResolveStatus string

const (
	ResolveStatusRESOLVED ResolveStatus = "resolved"
	ResolveStatusAMBIGUOUS ResolveStatus = "ambiguous"
	ResolveStatusNOT_FOUND ResolveStatus = "not_found"
	ResolveStatusCATALOG_MISSING ResolveStatus = "catalog_missing"
)

type ResolvedColumn struct {
	Column *string `json:"column,omitempty"`
	Depth int64 `json:"depth"`
	Index int64 `json:"index"`
	Location *Span `json:"location,omitempty"`
	Qualifier *string `json:"qualifier,omitempty"`
	Scope int64 `json:"scope"`
	Source *SourceKind `json:"source,omitempty"`
	Status ResolveStatus `json:"status"`
	Table *string `json:"table,omitempty"`
	Text string `json:"text"`
}

type ResolvedSection struct {
	Columns []ResolvedColumn `json:"columns"`
	Scopes []ScopeSummary `json:"scopes"`
	Tables []ResolvedTable `json:"tables"`
}

type ResolvedTable struct {
	Catalog *string `json:"catalog,omitempty"`
	Kind SourceKind `json:"kind"`
	Location *Span `json:"location,omitempty"`
	Name string `json:"name"`
	Schema *string `json:"schema,omitempty"`
}

type RowRuleDoc struct {
	Predicate json.RawMessage `json:"predicate"`
	Table string `json:"table"`
}

type SamplingCompleteness string

const (
	SamplingCompletenessCOMPLETE SamplingCompleteness = "complete"
	SamplingCompletenessSAMPLED SamplingCompleteness = "sampled"
	SamplingCompletenessUNKNOWN SamplingCompleteness = "unknown"
)

type Schema struct {
	Complete *bool `json:"complete,omitempty"`
	Name string `json:"name"`
	Tables []Table `json:"tables,omitempty"`
}

type ScopeOrigin string

const (
	ScopeOriginCTE ScopeOrigin = "cte"
	ScopeOriginDERIVED ScopeOrigin = "derived"
	ScopeOriginSUBQUERY ScopeOrigin = "subquery"
)

type ScopeSummary struct {
	Alias *string `json:"alias,omitempty"`
	Index int64 `json:"index"`
	Origin *ScopeOrigin `json:"origin,omitempty"`
	Parent *int64 `json:"parent,omitempty"`
}

type SemanticFinding struct {
	Location *Span `json:"location,omitempty"`
	Message string `json:"message"`
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Severity SemanticSeverity `json:"severity"`
	Statement int64 `json:"statement"`
	Suggestion *string `json:"suggestion,omitempty"`
}

type SemanticSeverity string

const (
	SemanticSeverityERROR SemanticSeverity = "error"
	SemanticSeverityWARNING SemanticSeverity = "warning"
	SemanticSeverityINFO SemanticSeverity = "info"
)

type Severity string

const (
	SeverityBLOCK Severity = "block"
	SeverityERROR Severity = "error"
)

type SkippedRule struct {
	Missing string `json:"missing"`
	Rule string `json:"rule"`
}

type SlimFinding struct {
	Code Code `json:"code"`
	Location *Span `json:"location,omitempty"`
	Params map[string]json.RawMessage `json:"params"`
	Severity Severity `json:"severity"`
}

type SlimSemantic struct {
	Params map[string]json.RawMessage `json:"params"`
	Rule string `json:"rule"`
	Severity SemanticSeverity `json:"severity"`
}

type SourceIdentity struct {
	Namespace string `json:"namespace"`
	NativeId string `json:"native_id"`
	Scope map[string]json.RawMessage `json:"scope"`
}

type SourceKind string

const (
	SourceKindTABLE SourceKind = "table"
	SourceKindCTE SourceKind = "cte"
	SourceKindDERIVED SourceKind = "derived"
	SourceKindFUNCTION SourceKind = "function"
	SourceKindUNRECOGNIZED SourceKind = "unrecognized"
)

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
	Columns []Column `json:"columns,omitempty"`
	Comment *string `json:"comment,omitempty"`
	Complete *bool `json:"complete,omitempty"`
	ForeignKeys []ForeignKey `json:"foreign_keys,omitempty"`
	Indexes []IndexDefinition `json:"indexes,omitempty"`
	IndexesComplete *bool `json:"indexes_complete,omitempty"`
	Name string `json:"name"`
	PrimaryKey []string `json:"primary_key,omitempty"`
	Tags []string `json:"tags,omitempty"`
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
	Schema *string `json:"schema,omitempty"`
}

type TimeWindow struct {
	End int64 `json:"end"`
	Start int64 `json:"start"`
	Unit TimeWindowUnit `json:"unit"`
}

type TimeWindowUnit string

const (
	TimeWindowUnitMS TimeWindowUnit = "ms"
	TimeWindowUnitS TimeWindowUnit = "s"
	TimeWindowUnitM TimeWindowUnit = "m"
	TimeWindowUnitH TimeWindowUnit = "h"
	TimeWindowUnitD TimeWindowUnit = "d"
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
	IdentityNamespace *string `json:"identity_namespace,omitempty"`
	IdentityNativeId *string `json:"identity_native_id,omitempty"`
	MetricId *string `json:"metric_id,omitempty"`
	Reason string `json:"reason"`
}

type WorkloadStatus string

const (
	WorkloadStatusPASS WorkloadStatus = "PASS"
	WorkloadStatusBLOCKED WorkloadStatus = "BLOCKED"
	WorkloadStatusERROR WorkloadStatus = "ERROR"
)

