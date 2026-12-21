#!/usr/bin/env python3
"""Compare Liannu CLI lineage with Kongming's pinned SQLGlot lineage."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import subprocess
from collections import Counter
from pathlib import Path
from typing import Any

DEFAULT_INPUT = Path(
    "/Users/solvela/workspace/longzhong/liannu-wt/injection-scope-execution/"
    "corpus/cases/real-queries.jsonl"
)
DEFAULT_CLI = Path(__file__).resolve().parents[2] / "target/debug/liannu"
DEFAULT_SQLGLOT_PYTHON = Path(
    "/Users/solvela/workspace/longzhong/kongming/apps/api/.venv/bin/python"
)
DEFAULT_OUTPUT = Path(__file__).resolve().parents[1] / "lineage"
EXPECTED_CASES = 120
EXPECTED_SQLGLOT_VERSION = "30.23.0"


def read_cases(path: Path) -> list[dict[str, Any]]:
    cases = [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    if len(cases) != EXPECTED_CASES:
        raise ValueError(f"expected exactly {EXPECTED_CASES} input rows, got {len(cases)}")
    if any("gold_sql" not in case and "sql" not in case for case in cases):
        raise ValueError("every case must contain gold_sql or sql")
    sqls = [case.get("gold_sql", case.get("sql")) for case in cases]
    if any(not isinstance(sql, str) or not sql.strip() for sql in sqls):
        raise ValueError("every gold SQL value must be a non-empty string")
    if len(set(sqls)) != EXPECTED_CASES:
        raise ValueError(f"expected exactly {EXPECTED_CASES} unique gold SQL values")
    return cases


def cli_lineage(cli: Path, dialect: str, sql: str) -> dict[str, Any]:
    result = subprocess.run(
        [str(cli), "lineage", "--dialect", dialect, "--format", "json", sql],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"liannu exited {result.returncode}: {result.stderr.strip()}"
        )
    return json.loads(result.stdout)


def sqlglot_lineages(sql: str, dialect: str) -> list[dict[str, Any]]:
    from sqlglot import exp
    from sqlglot.lineage import lineage

    roots = lineage(None, sql, {}, dialect=dialect)
    if not isinstance(roots, dict):
        roots = {roots.name: roots}

    def leaf_sources(node: Any, seen: set[int]) -> list[dict[str, str]]:
        if id(node) in seen:
            return []
        seen.add(id(node))
        if not node.downstream:
            expression = node.expression
            if isinstance(expression, exp.Table):
                name = expression.name
                parts = node.name.rsplit(".", 1)
                return [
                    {
                        "table": name,
                        "column": parts[-1] if len(parts) > 1 else "*",
                    }
                ]
            if isinstance(expression, exp.Star) or node.name == "*":
                return [{"table": "", "column": "*"}]
            return []
        return [
            source
            for downstream in node.downstream
            for source in leaf_sources(downstream, seen)
        ]

    return [
        {"target": str(name), "sources": leaf_sources(node, set())}
        for name, node in roots.items()
    ]


def classify(
    cli_edges: list[dict[str, Any]],
    sqlglot_edges: list[dict[str, Any]],
    sql: str,
    dialect: str,
) -> tuple[list[dict[str, Any]], list[str]]:
    from sqlglot import exp, parse_one

    parsed = parse_one(sql, read=dialect)
    aliases: dict[str, str] = {}
    for table in parsed.find_all(exp.Table):
        physical_name = table.name.casefold()
        aliases[table.alias_or_name.casefold()] = physical_name

    differences: list[dict[str, Any]] = []
    all_classes: list[str] = []
    width = max(len(cli_edges), len(sqlglot_edges))
    for index in range(width):
        cli = cli_edges[index] if index < len(cli_edges) else None
        sqlglot = sqlglot_edges[index] if index < len(sqlglot_edges) else None
        edge_wildcard = bool(
            (cli and (cli.get("target") == "*" or cli.get("source_column") == "*"))
            or (
                sqlglot
                and (
                    sqlglot.get("target") == "*"
                    or any(source["column"] == "*" for source in sqlglot["sources"])
                )
            )
        )
        if cli is None or sqlglot is None:
            category = "projection_count_mismatch"
            rationale = "one analyzer emitted no output node at this projection position"
        elif cli.get("relation") == "unknown" and not cli.get("source_column"):
            if edge_wildcard:
                category = "unknown_wildcard"
                rationale = (
                    "a wildcard source was not expanded to columns; unknown is not a match"
                )
            elif sqlglot and not sqlglot.get("sources"):
                category = "unknown_no_column_source"
                rationale = (
                    "neither output has a terminal column source (for example COUNT(*) "
                    "or a constant); unknown is not a match"
                )
            else:
                category = "unknown_no_catalog"
                rationale = (
                    "Liannu emitted no catalog-resolved source while SQLGlot could trace "
                    "one syntactically; unknown is not a match"
                )
        elif not sqlglot.get("sources"):
            category = "sqlglot_no_terminal_source"
            rationale = (
                "SQLGlot produced no terminal table-column node (for example COUNT(*) "
                "or a constant); this is not treated as a match"
            )
        else:
            liannu_source = (
                aliases.get(
                    str(cli.get("source_table") or "").casefold(),
                    str(cli.get("source_table") or "").casefold(),
                ),
                str(cli.get("source_column") or "").casefold(),
            )
            reference_sources = {
                (source["table"].casefold(), source["column"].casefold())
                for source in sqlglot["sources"]
                if source["table"] and source["column"] != "*"
            }
            if liannu_source in reference_sources:
                category = "same_resolved_source"
                rationale = (
                    "projection positions align and normalized table plus column "
                    "source identities agree"
                )
            elif any(source["column"] == "*" for source in sqlglot["sources"]):
                category = "unknown_wildcard"
                rationale = (
                    "SQLGlot represents wildcard lineage without expanded columns; "
                    "unknown is not a match"
                )
            elif liannu_source[0] in aliases.values():
                category = "derived_scope_vs_base_source"
                rationale = (
                    "Liannu points to a CTE or derived-table output while SQLGlot expands "
                    "that output to its underlying base-table columns"
                )
            else:
                category = "resolved_source_mismatch"
                rationale = (
                    "projection positions align but normalized table-column sources differ"
                )
        all_classes.append(category)
        if category != "same_resolved_source":
            differences.append(
                {
                    "projection_index": index,
                    "category": category,
                    "rationale": rationale,
                    "liannu": cli,
                    "sqlglot": sqlglot,
                }
            )
    return differences, all_classes


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, default=DEFAULT_INPUT)
    parser.add_argument("--liannu", type=Path, default=Path(os.getenv("LIANNU_BIN", DEFAULT_CLI)))
    parser.add_argument(
        "--sqlglot-python",
        type=Path,
        default=Path(os.getenv("SQLGLOT_PYTHON", DEFAULT_SQLGLOT_PYTHON)),
    )
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT)
    args = parser.parse_args()
    if not args.liannu.is_file():
        parser.error(f"Liannu CLI not found: {args.liannu}")
    if not args.sqlglot_python.is_file():
        parser.error(f"Kongming Python not found: {args.sqlglot_python}")

    cases = read_cases(args.input)
    import sqlglot

    running_sqlglot_version = sqlglot.__version__
    version_result = subprocess.run(
        [
            str(args.sqlglot_python),
            "-c",
            "import sqlglot; print(sqlglot.__version__)",
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    sqlglot_version = version_result.stdout.strip()
    if (
        sqlglot_version != EXPECTED_SQLGLOT_VERSION
        or running_sqlglot_version != sqlglot_version
    ):
        raise RuntimeError(
            "the running interpreter and configured Kongming Python must both use "
            f"SQLGlot {EXPECTED_SQLGLOT_VERSION}; got {running_sqlglot_version} "
            f"and {sqlglot_version}"
        )
    cli_version = subprocess.run(
        [str(args.liannu), "--version"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()

    args.output_dir.mkdir(parents=True, exist_ok=True)
    result_path = args.output_dir / "sqlglot-compare.jsonl"
    summary_path = args.output_dir / "sqlglot-compare-summary.json"
    totals: Counter[str] = Counter()
    with result_path.open("w") as output:
        for case in cases:
            sql = case.get("gold_sql", case.get("sql"))
            dialect = str(case.get("dialect", "postgres"))
            liannu = cli_lineage(args.liannu, dialect, sql)
            sqlglot = sqlglot_lineages(sql, dialect)
            differences, categories = classify(liannu["edges"], sqlglot, sql, dialect)
            totals.update(categories)
            output.write(
                json.dumps(
                    {
                        "id": case.get("id"),
                        "dialect": dialect,
                        "gold_sql_sha256": hashlib.sha256(sql.encode()).hexdigest(),
                        "liannu": liannu,
                        "sqlglot": sqlglot,
                        "differences": differences,
                    },
                    ensure_ascii=False,
                    sort_keys=True,
                    separators=(",", ":"),
                )
                + "\n"
            )

    summary = {
        "input": str(args.input),
        "input_rows": len(cases),
        "unique_gold_sql": len({case.get("gold_sql", case.get("sql")) for case in cases}),
        "input_sql_field": "gold_sql" if all("gold_sql" in case for case in cases) else "sql",
        "input_sha256": hashlib.sha256(args.input.read_bytes()).hexdigest(),
        "liannu_cli_version": cli_version,
        "liannu_cli_path": str(args.liannu),
        "sqlglot_version": sqlglot_version,
        "sqlglot_python": str(args.sqlglot_python),
        "catalog_provided": False,
        "sqlglot_schema_provided": False,
        "projection_classifications": dict(sorted(totals.items())),
        "result_rows": len(cases),
        "result_file": result_path.name,
    }
    summary_path.write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
