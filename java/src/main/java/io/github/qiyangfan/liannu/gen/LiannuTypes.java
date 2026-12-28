// 生成物：gen_java_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：java_types_sync 测试会重新生成并逐字节比对。
// 可空性：非 required 字段反序列化时可为 null；联合形态映射为原始 JSON Map。

package io.github.qiyangfan.liannu.gen;

import com.fasterxml.jackson.annotation.JsonProperty;
import java.math.BigInteger;
import java.util.List;
import java.util.Map;

/** 连弩契约类型（自动生成；见文件头）。 */
public final class LiannuTypes {

    private LiannuTypes() {}

    public record Analysis(
        AdvisoryReport advisory,
        LineageOutput lineage,
        Profile profile,
        Report report,
        java.util.List<SemanticFinding> semantic
    ) {}

    public record Catalog(
        Boolean case_sensitive,
        String default_schema,
        String dialect,
        java.util.List<Schema> schemas,
        java.util.List<String> search_path,
        long version
    ) {}

    public record WorkspaceConfig(
        String dialect,
        java.util.Map<String, Object> dialects,
        java.util.Map<String, Object> format,
        java.util.Map<String, Object> lint,
        String policy_file
    ) {}

    public record DefaultPolicyDoc(
        String dialect,
        PolicyDoc policy,
        String registry_version,
        String tier
    ) {}

    public record EsPayload(
        String contract_version,
        java.util.List<EsFinding> findings,
        java.util.List<String> targets
    ) {}

    public record EsInput(
        String declared_version,
        String product,
        java.util.Map<String, Object> request,
        java.util.List<String> targets
    ) {}

    public record FormatOptions(
        CommaPosition comma_position,
        Long indent,
        IndentStyle indent_style,
        KeywordCase keyword_case,
        Layout layout,
        Long line_width,
        Long lines_between_statements,
        Newline newline
    ) {}

    public record FormatReport(java.util.Map<String, Object> value) {}

    public record GuardResult(java.util.Map<String, Object> value) {}

    public record InterpretationReport(
        Code code,
        String contract_version,
        java.util.List<SlimFinding> findings,
        String lineage_mermaid,
        ProfileSummary profile_summary,
        String reason,
        java.util.List<SlimSemantic> semantic,
        java.util.List<String> unresolved,
        Verdict verdict
    ) {}

    public record MemcachedPayload(
        String command,
        String contract_version,
        java.util.List<MemcachedFinding> findings,
        Long key_count
    ) {}

    public record MemcachedInput(
        String declared_version,
        String product,
        java.util.Map<String, Object> request
    ) {}

    public record MilvusPayload(
        String collection,
        String contract_version,
        String endpoint,
        java.util.List<MilvusFinding> findings,
        java.util.List<String> notes,
        String target_db
    ) {}

    public record MilvusInput(
        String declared_version,
        String product,
        java.util.Map<String, Object> request
    ) {}

    public record ModelEnvelope(
        SamplingCompleteness completeness,
        String contract_version,
        String declared_version,
        EvidenceCategory evidence,
        ModelKind model,
        Object payload,
        String product,
        TimeWindow time_window,
        Verdict verdict
    ) {}

    public record MongoPayload(
        String collection,
        String command,
        String contract_version,
        java.util.List<MongoFinding> findings
    ) {}

    public record MongoInput(
        String declared_version,
        String product,
        java.util.Map<String, Object> request
    ) {}

    public record PlanInput(
        String dialect,
        String format_id,
        String payload,
        Long plan003_ratio_min,
        String product_version,
        PlanSourceKind source_kind,
        String sql
    ) {}

    public record PlanReport(
        Completeness completeness,
        String contract_version,
        String dialect,
        PlanError error,
        java.util.List<PlanFinding> findings,
        String format_id,
        java.util.List<PlanNodeFact> nodes,
        String product_version,
        java.util.List<PlanSkippedRule> skipped_rules,
        PlanSourceKind source_kind,
        boolean source_verified,
        PlanStatus status
    ) {}

    public record RedisPayload(
        String command,
        String complexity_band,
        String contract_version,
        java.util.List<RedisFinding> findings,
        Long key_count,
        String since
    ) {}

    public record RedisInput(
        String declared_version,
        String product,
        java.util.Map<String, Object> request
    ) {}

    public record WorkloadReport(
        java.util.List<String> completeness,
        String contract_version,
        Dialect dialect,
        java.util.List<WorkloadFinding> findings,
        java.util.List<IdentityGroup> groups,
        java.util.List<ObservedStats> observed_stats,
        java.util.List<RankedGroup> ranking,
        long record_count,
        java.util.List<RelatedEvidence> related_evidence,
        java.util.List<WorkloadSkip> skipped,
        WorkloadStatus status
    ) {}

    public record Advisory(
        FixDetail fix,
        AdvisoryLevel level,
        Span location,
        String message,
        java.util.Map<String, Object> params,
        String rule,
        long statement,
        String suggestion
    ) {}

    public enum AdvisoryLevel {
        error,
        warning,
        hint,
    }

    public record AdvisoryReport(
        java.util.List<Advisory> advisories,
        String contract_version,
        java.util.List<SkippedRule> skipped_rules
    ) {}

    public enum Code {
        PARSE_ERROR,
        DEPTH_EXCEEDED,
        SQL_TOO_LARGE,
        EMPTY_STATEMENT,
        BLOCKED_ROOT,
        BLOCKED_INTO,
        BLOCKED_NODE,
        BLOCKED_LOCK,
        FORBIDDEN_FUNC,
        CROSS_SCHEMA,
        RESERVED_TABLE,
        SCOPE_NOT_APPLIED,
        DYNAMIC_NAME,
        COLUMN_DENIED,
        LIMIT_NOT_ENFORCED,
        CATALOG_REQUIRED,
    }

    public enum CollectionOpKind {
        create,
        drop,
        load,
        release,
        flush,
        compact,
        create_index,
        drop_index,
    }

    public record Column(
        String comment,
        String name,
        Boolean nullable,
        java.util.List<String> tags,
        String type
    ) {}

    public record ColumnRuleDoc(
        java.util.Map<String, Object> action,
        java.util.Map<String, Object> select
    ) {}

    public enum CommaPosition {
        trailing,
        leading,
    }

    public enum CompareOp {
        eq,
        not_eq,
        lt,
        lt_eq,
        gt,
        gt_eq,
        like,
    }

    public enum Completeness {
        complete,
        partial,
    }

    public enum ComplexityBand {
        low,
        medium,
        high,
    }

    public record Decimal(
        BigInteger coefficient,
        long scale
    ) {}

    public enum Dialect {
        postgres,
        mysql,
        oracle,
        mssql,
        sqlite,
        clickhouse,
        duckdb,
        snowflake,
        bigquery,
        redshift,
        hive,
        spark,
        databricks,
        teradata,
    }

    public enum EdgeRelation {
        direct,
        transform,
        aggregate,
        constant,
        unknown,
    }

    public enum EsCode {
        INPUT_MALFORMED,
        INPUT_TOO_LARGE,
        UNKNOWN_FIELD,
        UNKNOWN_QUERY_TYPE,
        UNKNOWN_AGG_TYPE,
        FULL_SCAN_SHAPE,
        LEADING_WILDCARD,
        SCRIPT_EXECUTION,
        DEEP_PAGINATION_WINDOW,
        UNBOUNDED_AGGREGATION,
        PARTIAL_RESULTS,
        FIELD_EXPOSURE,
        EXPENSIVE_TERM_SHAPE,
        ALL_FIELDS_QUERY,
    }

    public record EsFinding(
        EsCode code,
        String message
    ) {}

    public enum EsInvalidCode {
        Malformed,
        TooLarge,
        UnknownField,
        UnknownQueryType,
        UnknownAggType,
    }

    public enum Evidence {
        A,
        B,
    }

    public enum EvidenceCategory {
        static_request,
        plan,
        runtime_sample,
        aggregate,
    }

    public record Finding(
        Code code,
        Span location,
        String message,
        java.util.Map<String, Object> params,
        Severity severity,
        long statement,
        String suggestion
    ) {}

    public record Fingerprint(
        String algorithm,
        String hash
    ) {}

    public enum FixCategory {
        none,
        safe,
        unsafe,
    }

    public record FixDetail(
        long end_byte,
        String replacement,
        FixCategory safety,
        long start_byte
    ) {}

    public record ForeignKey(
        String cardinality,
        java.util.List<String> columns,
        java.util.List<String> ref_columns,
        String ref_schema,
        String ref_table
    ) {}

    public enum FunctionMode {
        deny,
        strict,
    }

    public record IdentityGroup(
        SourceIdentity identity,
        String liannu_fingerprint
    ) {}

    public enum IndentStyle {
        space,
        tab,
    }

    public record IndexDefinition(
        java.util.List<java.util.Map<String, Object>> key_parts,
        String method,
        String name,
        Boolean unique
    ) {}

    public record JoinEdge(
        boolean cartesian,
        java.util.List<java.util.List<Object>> equijoin_pairs,
        String kind,
        String left,
        String right
    ) {}

    public enum KeywordCase {
        upper,
        lower,
        preserve,
    }

    public enum Layout {
        adaptive,
        expanded,
    }

    public record LineageEdge(
        EdgeRelation relation,
        String source_column,
        String source_table,
        String target,
        long target_scope
    ) {}

    public record LineageOutput(
        String contract_version,
        java.util.List<LineageEdge> edges,
        String mermaid,
        Object openlineage
    ) {}

    public enum MemcachedCode {
        INPUT_MALFORMED,
        INPUT_TOO_LARGE,
        ARITY_MISMATCH,
        UNKNOWN_COMMAND,
        KEYSPACE_SCAN,
        DESTRUCTIVE_COMMAND,
        ADMIN_COMMAND,
    }

    public record MemcachedFinding(
        MemcachedCode code,
        String message
    ) {}

    public enum MemcachedInvalidCode {
        Malformed,
        TooLarge,
        ArityMismatch,
    }

    public record Metrics(
        long aggregate_functions,
        long case_count,
        long ctes,
        long derived_tables,
        long distinct_functions,
        long function_calls,
        long joins,
        long literals,
        long max_in_list_length,
        long nesting_depth,
        long or_count,
        long predicates,
        long select_items,
        long set_operation_branches,
        long subqueries,
        long tables,
        long wildcards,
        long window_functions
    ) {}

    public enum MilvusCode {
        INPUT_MALFORMED,
        INPUT_TOO_LARGE,
        UNKNOWN_ENDPOINT,
        UNKNOWN_FIELD,
        NO_FILTER,
        UNBOUNDED_LIMIT,
        VECTOR_FIELD_EGRESS,
        FULL_COLLECTION_SCOPE,
        EMBEDDED_LITERAL,
        EXTREME_ANN_PARAMS,
        RANGE_INVERSION,
        WIDE_DELETE,
        INSERT_BULK_FACT,
        COLLECTION_MANAGEMENT,
    }

    public record MilvusFinding(
        MilvusCode code,
        String message
    ) {}

    public enum MilvusInvalidCode {
        Malformed,
        TooLarge,
        UnknownEndpoint,
        UnknownField,
    }

    public enum ModelKind {
        mongodb,
        elasticsearch,
        redis,
        milvus,
        memcached,
    }

    public enum MongoCode {
        INPUT_MALFORMED,
        INPUT_TOO_LARGE,
        UNKNOWN_TYPE_TAG,
        UNSUPPORTED_COMMAND,
        SERVER_SIDE_JS,
        UNBOUNDED_FIND,
        FULL_SCAN_SHAPE,
        FIELD_EXPOSURE,
        AGGREGATION_FAN_OUT,
        UNBOUNDED_AGGREGATION,
        AGGREGATION_WRITE_STAGE,
        PRIVILEGED_META_STAGE,
        WRITE_ALL_DOCS,
    }

    public record MongoFinding(
        MongoCode code,
        String message
    ) {}

    public enum MongoInvalidCode {
        Malformed,
        TooLarge,
        UnknownTypeTag,
    }

    public enum Newline {
        lf,
        crlf,
        auto,
    }

    public record ObservedStats(
        Decimal count,
        SourceIdentity identity,
        Decimal max,
        Decimal mean,
        String metric_id,
        Decimal min,
        Decimal sum,
        String unit
    ) {}

    public enum PassthroughReason {
        unsupported_construct,
        parse_error,
        invalid_options,
        input_too_large,
        depth_exceeded,
    }

    public record PlanError(
        PlanErrorCode code,
        String message
    ) {}

    public enum PlanErrorCode {
        PLAN_DIALECT_UNKNOWN,
        PLAN_FORMAT_UNKNOWN,
        PLAN_VERSION_UNSUPPORTED,
        PLAN_PAYLOAD_MISSING,
        PLAN_PAYLOAD_TOO_LARGE,
        PLAN_DEPTH_EXCEEDED,
        PLAN_NODE_LIMIT_EXCEEDED,
        PLAN_INPUT_MALFORMED,
        PLAN_SOURCE_UNSUPPORTED,
    }

    public record PlanFinding(
        String message,
        String node_id,
        java.util.Map<String, Object> params,
        String rule
    ) {}

    public record PlanNodeFact(
        String access,
        String actual_rows,
        String actual_time_ms,
        Long candidate_index_count,
        String cost,
        String estimated_rows,
        Long hint_columns,
        Long loops,
        String node_id,
        String operator,
        String partitions_assigned,
        String partitions_total,
        Boolean selected_index,
        String spill_events,
        Boolean unknown
    ) {}

    public record PlanSkippedRule(
        String reason,
        String rule
    ) {}

    public enum PlanSourceKind {
        actual,
        dynamic,
        estimated,
    }

    public enum PlanStatus {
        PASS,
        BLOCKED,
        ERROR,
    }

    public record PolicyDoc(
        Boolean allow_nondeterministic,
        java.util.List<String> allowed_functions,
        java.util.List<String> allowed_schemas,
        java.util.List<ColumnRuleDoc> column_rules,
        java.util.List<String> forbidden_functions,
        FunctionMode function_mode,
        Long max_complexity,
        Long max_in_values,
        java.util.List<String> reserved_schemas,
        java.util.List<String> reserved_table_names,
        java.util.List<String> reserved_table_prefixes,
        java.util.List<RowRuleDoc> row_rules,
        Boolean use_dialect_defaults
    ) {}

    public record Position(
        long column,
        long line,
        long offset
    ) {}

    public record Profile(
        ComplexityBand complexity_band,
        long complexity_score,
        String contract_version,
        Fingerprint fingerprint,
        java.util.List<JoinEdge> join_graph,
        Metrics metrics,
        java.util.List<String> read_tables,
        java.util.List<String> write_tables
    ) {}

    public record ProfileSummary(
        String complexity_band,
        long complexity_score,
        String fingerprint,
        long joins,
        long max_in_list_length,
        long tables
    ) {}

    public record RankedGroup(
        SourceIdentity identity,
        String metric_id,
        String statistic,
        String temporality,
        String unit,
        Decimal value
    ) {}

    public enum RedisCode {
        INPUT_MALFORMED,
        INPUT_TOO_LARGE,
        ARITY_MISMATCH,
        UNKNOWN_COMMAND,
        KEYSPACE_SCAN,
        UNBOUNDED_READ,
        DESTRUCTIVE_COMMAND,
        ADMIN_COMMAND,
        SCRIPT_EXECUTION,
        NO_EXPIRY_WRITE,
    }

    public record RedisFinding(
        RedisCode code,
        String message
    ) {}

    public enum RedisInvalidCode {
        Malformed,
        TooLarge,
        ArityMismatch,
    }

    public record RelatedEvidence(
        String association_kind,
        String reference_id,
        String reference_kind,
        SourceIdentity target
    ) {}

    public record Report(
        String catalog_digest,
        Code code,
        String contract_version,
        Dialect dialect,
        Evidence dialect_evidence,
        String engine_version,
        java.util.List<Finding> findings,
        TableRef main_table,
        String reason,
        ResolvedSection resolved,
        long statement_count,
        java.util.List<StatementInfo> statements,
        java.util.List<TableRef> tables,
        Verdict verdict
    ) {}

    public enum ResolveStatus {
        resolved,
        ambiguous,
        not_found,
        catalog_missing,
    }

    public record ResolvedColumn(
        String column,
        long depth,
        long index,
        Span location,
        String qualifier,
        long scope,
        SourceKind source,
        ResolveStatus status,
        String table,
        String text
    ) {}

    public record ResolvedSection(
        java.util.List<ResolvedColumn> columns,
        java.util.List<ScopeSummary> scopes,
        java.util.List<ResolvedTable> tables
    ) {}

    public record ResolvedTable(
        String catalog,
        SourceKind kind,
        Span location,
        String name,
        String schema
    ) {}

    public record RowRuleDoc(
        java.util.Map<String, Object> predicate,
        String table
    ) {}

    public enum SamplingCompleteness {
        complete,
        sampled,
        unknown,
    }

    public record Schema(
        Boolean complete,
        String name,
        java.util.List<Table> tables
    ) {}

    public enum ScopeOrigin {
        cte,
        derived,
        subquery,
    }

    public record ScopeSummary(
        String alias,
        long index,
        ScopeOrigin origin,
        Long parent
    ) {}

    public record SemanticFinding(
        Span location,
        String message,
        java.util.Map<String, Object> params,
        String rule,
        SemanticSeverity severity,
        long statement,
        String suggestion
    ) {}

    public enum SemanticSeverity {
        error,
        warning,
        info,
    }

    public enum Severity {
        block,
        error,
    }

    public record SkippedRule(
        String missing,
        String rule
    ) {}

    public record SlimFinding(
        Code code,
        Span location,
        java.util.Map<String, Object> params,
        Severity severity
    ) {}

    public record SlimSemantic(
        java.util.Map<String, Object> params,
        String rule,
        SemanticSeverity severity
    ) {}

    public record SourceIdentity(
        String namespace,
        String native_id,
        java.util.Map<String, Object> scope
    ) {}

    public enum SourceKind {
        table,
        cte,
        derived,
        function,
        unrecognized,
    }

    public record Span(
        Position end,
        Position start
    ) {}

    public record StatementInfo(
        long index,
        String kind,
        boolean readonly
    ) {}

    public record Table(
        java.util.List<Column> columns,
        String comment,
        Boolean complete,
        java.util.List<ForeignKey> foreign_keys,
        java.util.List<IndexDefinition> indexes,
        Boolean indexes_complete,
        String name,
        java.util.List<String> primary_key,
        java.util.List<String> tags
    ) {}

    public enum TableKind {
        base,
        cte,
        function,
    }

    public record TableRef(
        TableKind kind,
        String name,
        String schema
    ) {}

    public record TimeWindow(
        long end,
        long start,
        TimeWindowUnit unit
    ) {}

    public enum TimeWindowUnit {
        ms,
        s,
        m,
        h,
        d,
    }

    public enum Verdict {
        PASS,
        BLOCKED,
        ERROR,
    }

    public record WorkloadFinding(
        SourceIdentity identity,
        String metric_id,
        Decimal observed,
        boolean observed_input,
        String statistic,
        String temporality,
        String threshold_op,
        Decimal threshold_value,
        String unit
    ) {}

    public record WorkloadSkip(
        String identity_namespace,
        String identity_native_id,
        String metric_id,
        String reason
    ) {}

    public enum WorkloadStatus {
        PASS,
        BLOCKED,
        ERROR,
    }

}
