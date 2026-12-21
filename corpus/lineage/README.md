# SQLGlot lineage comparison

Reproduce from the Liannu repository root:

```sh
/Users/solvela/workspace/longzhong/kongming/apps/api/.venv/bin/python \
  corpus/tools/lineage_sqlglot_compare.py
```

The script reads the `real-queries.jsonl` file in the `injection-scope-execution`
worktree, asserts exactly 120 records and 120 distinct SQL strings, checks
SQLGlot 30.23.0, and invokes the local `target/debug/liannu` once per record.
The input records have an `sql` field and no `gold_sql` field; that `sql` value
is treated as the gold SQL. The input file SHA-256 is recorded in the summary.
`LIANNU_BIN`, `SQLGLOT_PYTHON`, `--liannu`, `--sqlglot-python`, `--input`, and
`--output-dir` can override the defaults.

Liannu JSON contains ordered output edges with a target, relation and optional
source table/column. SQLGlot returns an ordered mapping of output names to
lineage graph nodes. The comparison pairs outputs by projection position, not
by output name: SQLGlot can synthesize names such as `_col_1` for expressions.
For SQLGlot, terminal table-column nodes are extracted from each graph;
table aliases are resolved to table names using the parsed SQL AST before
comparing source identity. This keeps aliases and generated output labels from
creating false mismatches. CTE/derived-table boundaries are preserved as an
explicit granularity classification when SQLGlot expands to base tables.

No catalog is passed to Liannu. SQLGlot requires a schema argument, so it is
called with an empty schema (`{}`). Unknowns are never counted as matches.
Each JSONL record includes both complete analyzer outputs and each difference's
category and rationale. Categories are:

- `same_resolved_source`: projection positions and normalized table-column
  identities agree.
- `unknown_no_catalog`: Liannu has no catalog-resolved source; this is not a
  match even if SQLGlot can trace a syntactic source.
- `unknown_wildcard`: a wildcard is not expanded to columns; this is not a
  match.
- `unknown_no_column_source`: neither output has a terminal column source, as
  with `COUNT(*)` or a constant; this is not a match.
- `derived_scope_vs_base_source`: Liannu reports a CTE/derived output while
  SQLGlot traces through it to base-table columns.
- `projection_count_mismatch`: one analyzer emitted no output node at the
  aligned projection position.
- `resolved_source_mismatch`: both sides have resolved sources, but the
  normalized table-column identities differ.
- `sqlglot_no_terminal_source`: SQLGlot has no terminal source while Liannu
  reports a resolved source.

## Recorded run

- Input rows and distinct SQL values: 120 / 120. Input field: `sql`.
- Liannu CLI: `liannu engine 3.0.0`, contract `2.0.0`, C ABI `2`.
- SQLGlot: `30.23.0`.
- Projection classifications: 104 same resolved source; 116 unknown without
  catalog; 48 unknown without a column source; 1 derived-scope/base-source
  granularity difference; 3 missing projection nodes.
- Wildcard unknowns: 0.
- Liannu catalog and SQLGlot schema: not provided.

The counts describe output projections, not query-level accuracy. In
particular, the 3 missing projection nodes occur in a SQLGlot-readable UNION
whose Liannu lineage output is empty. The single derived-scope difference is
the `film_count` CTE output: SQLGlot expands it to its underlying input, while
Liannu names the CTE output. This comparison does not establish database
catalog truth or runtime behavior.

Generated files:

- `sqlglot-compare.jsonl`: one full result record per input SQL.
- `sqlglot-compare-summary.json`: versions, input fingerprint and counts.
