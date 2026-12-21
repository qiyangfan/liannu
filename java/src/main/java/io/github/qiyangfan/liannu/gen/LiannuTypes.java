// 生成物：gen_java_types 由 contracts/*.schema.json 派生（Rust 类型即契约，ADR-0044）。
// 手改无效：java_types_sync 测试会重新生成并逐字节比对。
// 可空性：非 required 字段反序列化时可为 null；联合形态映射为原始 JSON Map。

package io.github.qiyangfan.liannu.gen;

import com.fasterxml.jackson.annotation.JsonProperty;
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
        java.util.Map<String, Object> default_schema,
        java.util.Map<String, Object> dialect,
        java.util.List<Schema> schemas,
        java.util.List<String> search_path,
        long version
    ) {}

    public record DefaultPolicyDoc(
        String dialect,
        PolicyDoc policy,
        String registry_version,
        String tier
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
        java.util.Map<String, Object> code,
        String contract_version,
        java.util.List<SlimFinding> findings,
        String lineage_mermaid,
        ProfileSummary profile_summary,
        java.util.Map<String, Object> reason,
        java.util.List<SlimSemantic> semantic,
        java.util.List<String> unresolved,
        Verdict verdict
    ) {}

    public record PlanInput(
        String dialect,
        String format_id,
        String payload,
        java.util.Map<String, Object> product_version,
        java.util.Map<String, Object> source_kind,
        java.util.Map<String, Object> sql
    ) {}

    public record PlanReport(
        Completeness completeness,
        String contract_version,
        String dialect,
        PlanError error,
        java.util.List<PlanFinding> findings,
        String format_id,
        java.util.List<PlanNodeFact> nodes,
        java.util.Map<String, Object> product_version,
        java.util.List<PlanSkippedRule> skipped_rules,
        java.util.Map<String, Object> source_kind,
        boolean source_verified,
        PlanStatus status
    ) {}

    public record WorkloadReport(
        java.util.List<String> completeness,
        String contract_version,
        Dialect dialect,
        java.util.List<WorkloadFinding> findings,
        java.util.List<IdentityGroup> groups,
        java.util.List<ObservedStats> observed_stats,
        java.util.Map<String, Object> ranking,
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
        java.util.Map<String, Object> suggestion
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

    public record Column(
        java.util.Map<String, Object> comment,
        String name,
        Boolean nullable,
        java.util.List<String> tags,
        java.util.Map<String, Object> type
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
        long coefficient,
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

    public enum Evidence {
        A,
        B,
    }

    public record Finding(
        java.util.Map<String, Object> code,
        Span location,
        String message,
        java.util.Map<String, Object> params,
        java.util.Map<String, Object> severity,
        long statement,
        java.util.Map<String, Object> suggestion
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
        java.util.Map<String, Object> ref_schema,
        String ref_table
    ) {}

    public record IdentityGroup(
        SourceIdentity identity,
        java.util.Map<String, Object> liannu_fingerprint
    ) {}

    public enum IndentStyle {
        space,
        tab,
    }

    public record IndexDefinition(
        java.util.List<java.util.Map<String, Object>> key_parts,
        java.util.Map<String, Object> method,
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
        java.util.Map<String, Object> relation,
        java.util.Map<String, Object> source_column,
        java.util.Map<String, Object> source_table,
        String target,
        long target_scope
    ) {}

    public record LineageOutput(
        String contract_version,
        java.util.List<LineageEdge> edges,
        String mermaid,
        Object openlineage
    ) {}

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

    public enum Newline {
        lf,
        cr_lf,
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
        java.util.Map<String, Object> node_id,
        java.util.Map<String, Object> params,
        String rule
    ) {}

    public record PlanNodeFact(
        java.util.Map<String, Object> access,
        java.util.Map<String, Object> actual_rows,
        java.util.Map<String, Object> actual_time_ms,
        java.util.Map<String, Object> candidate_index_count,
        java.util.Map<String, Object> cost,
        java.util.Map<String, Object> estimated_rows,
        java.util.Map<String, Object> hint_columns,
        java.util.Map<String, Object> loops,
        String node_id,
        String operator,
        java.util.Map<String, Object> partitions_assigned,
        java.util.Map<String, Object> partitions_total,
        java.util.Map<String, Object> selected_index,
        java.util.Map<String, Object> spill_events,
        java.util.Map<String, Object> unknown
    ) {}

    public record PlanSkippedRule(
        String reason,
        String rule
    ) {}

    public enum PlanStatus {
        PASS,
        BLOCKED,
        ERROR,
    }

    public record PolicyDoc(
        Boolean allow_nondeterministic,
        java.util.List<String> allowed_functions,
        java.util.Map<String, Object> allowed_schemas,
        java.util.List<ColumnRuleDoc> column_rules,
        java.util.List<String> forbidden_functions,
        java.util.Map<String, Object> function_mode,
        java.util.Map<String, Object> max_complexity,
        java.util.Map<String, Object> max_in_values,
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

    public record RelatedEvidence(
        String association_kind,
        String reference_id,
        String reference_kind,
        SourceIdentity target
    ) {}

    public record Report(
        java.util.Map<String, Object> catalog_digest,
        java.util.Map<String, Object> code,
        String contract_version,
        Dialect dialect,
        Evidence dialect_evidence,
        Tier dialect_tier,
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

    public record ResolvedColumn(
        java.util.Map<String, Object> column,
        long depth,
        long index,
        Span location,
        java.util.Map<String, Object> qualifier,
        long scope,
        java.util.Map<String, Object> source,
        java.util.Map<String, Object> status,
        java.util.Map<String, Object> table,
        String text
    ) {}

    public record ResolvedSection(
        java.util.List<ResolvedColumn> columns,
        java.util.List<ScopeSummary> scopes,
        java.util.List<ResolvedTable> tables
    ) {}

    public record ResolvedTable(
        java.util.Map<String, Object> catalog,
        java.util.Map<String, Object> kind,
        Span location,
        String name,
        java.util.Map<String, Object> schema
    ) {}

    public record RowRuleDoc(
        java.util.Map<String, Object> predicate,
        String table
    ) {}

    public record Schema(
        Boolean complete,
        String name,
        java.util.List<Table> tables
    ) {}

    public record ScopeSummary(
        java.util.Map<String, Object> alias,
        long index,
        java.util.Map<String, Object> origin,
        java.util.Map<String, Object> parent
    ) {}

    public record SemanticFinding(
        Span location,
        String message,
        java.util.Map<String, Object> params,
        String rule,
        java.util.Map<String, Object> severity,
        long statement,
        java.util.Map<String, Object> suggestion
    ) {}

    public record SkippedRule(
        String missing,
        String rule
    ) {}

    public record SlimFinding(
        java.util.Map<String, Object> code,
        Span location,
        java.util.Map<String, Object> params,
        java.util.Map<String, Object> severity
    ) {}

    public record SlimSemantic(
        java.util.Map<String, Object> params,
        String rule,
        java.util.Map<String, Object> severity
    ) {}

    public record SourceIdentity(
        String namespace,
        String native_id,
        java.util.Map<String, Object> scope
    ) {}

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
        java.util.Map<String, Object> comment,
        Boolean complete,
        java.util.List<ForeignKey> foreign_keys,
        java.util.List<IndexDefinition> indexes,
        Boolean indexes_complete,
        String name,
        java.util.Map<String, Object> primary_key,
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
        java.util.Map<String, Object> schema
    ) {}

    public enum Tier {
        certified,
        experimental,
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
        java.util.Map<String, Object> identity_namespace,
        java.util.Map<String, Object> identity_native_id,
        java.util.Map<String, Object> metric_id,
        String reason
    ) {}

    public enum WorkloadStatus {
        PASS,
        BLOCKED,
        ERROR,
    }

}
