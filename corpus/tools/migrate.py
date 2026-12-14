#!/usr/bin/env python3
"""001 一致性语料迁移脚本（一次性工具；语料入库后由回放测试守护）。

来源与去向（tasks.md 3.2–3.9）：
- kongming packages/liannu tests/fixtures/kongming_baseline.json → corpus/cases/gen1-baseline.jsonl（121 例）
- kongming tests/test_depth.py 的两个深度用例 → 同文件（2 例，带 limits）
- kongming tests/test_rules.py / test_rewrite.py 的用例清单 → corpus/cases/gen1-rules.jsonl（对抗标签）
- kongming apps/api/evals/*.yaml 的 gold_sql（去重 120 条）→ corpus/cases/real-queries.jsonl
- probe-data/corpus/pg_atomic_meta.json + results/postgres_official.json → corpus/cases/pg-atomic.jsonl
- probe-data/corpus/mysql_atomic_meta.json + results/mysql_official.json → corpus/cases/mysql-atomic.jsonl
- probe-data/corpus/dialects_{1,2,3}.json + results/*_official.json + hand_legality.json
  → corpus/cases/dialect-smoke.jsonl
- 方言无关语料 → corpus/cases/dialect-agnostic.jsonl
- 对抗用例（可执行注释、缺陷形态、括号包裹、表函数、行锁、集合运算分支、guard 拦截）
  → corpus/cases/adversarial.jsonl

expected 字段由 `cargo run -p liannu --example gen_corpus` 产出 corpus/expected.jsonl，
迁移脚本只写期望为 null 的用例。合法性标注按官方裁判结果；人工标注的方言注明来源。

运行（在本仓根目录）：python3 -I corpus/tools/migrate.py
"""

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
# 来源仓路径可被环境变量覆盖（评审发现 E-P2-14：不再硬编码绝对路径）
KONGMING = Path(
    os.environ.get("LIANNU_KONGMING_SRC", "/Users/solvela/workspace/longzhong/kongming")
)
PROBE = ROOT / "openspec/changes/archive/2026-12-13-001-foundation/probe-data"
CASES = ROOT / "corpus/cases"

# 第 1 代（kongming）的清单——迁移用例时按原语义带进策略，保证期望可对照。
GEN1_RESERVED_PREFIXES = ["sys_", "chat_", "skill_", "judge_"]
GEN1_RESERVED_NAMES = [
    "alembic_version", "user_identities", "user_memory", "user_prefs",
    "report", "report_section", "report_version",
]
GEN1_RESERVED_SCHEMAS = ["rag"]
GEN1_FORBIDDEN_FUNCS = [
    "pg_read_file", "pg_read_binary_file", "pg_ls_dir", "pg_ls_logdir",
    "pg_ls_waldir", "pg_stat_file", "lo_import", "lo_export", "set_config",
    "pg_sleep", "dblink", "dblink_connect",
]


def gen1_policy(allowed_schemas=None):
    doc = {
        "use_dialect_defaults": False,
        "reserved_table_prefixes": GEN1_RESERVED_PREFIXES,
        "reserved_table_names": GEN1_RESERVED_NAMES,
        "reserved_schemas": GEN1_RESERVED_SCHEMAS,
        "forbidden_functions": GEN1_FORBIDDEN_FUNCS,
    }
    doc["allowed_schemas"] = list(allowed_schemas) if allowed_schemas is not None else None
    return doc


def case(cid, dialect, tags, legal, sql, policy=None, limits=None):
    return {
        "id": cid,
        "dialect": dialect,
        "tags": tags,
        "legal": legal,
        "sql": sql,
        "policy": policy,
        "limits": limits,
        "expected": None,
    }


def write_jsonl(name, rows):
    # 冻结语料只增不删（宪法 7）：已存在的语料文件拒绝覆盖，显式 --force 才放行
    #（评审发现 E-P2-14：无条件整写会用来源仓当前状态覆盖冻结语料）
    CASES.mkdir(parents=True, exist_ok=True)
    path = CASES / f"{name}.jsonl"
    if path.exists() and "--force" not in sys.argv:
        raise SystemExit(f"{path} 已存在；冻结语料不覆盖，如确需重建请加 --force")
    ids = [r["id"] for r in rows]
    assert len(ids) == len(set(ids)), f"{name}: duplicate ids"
    with open(path, "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")
    print(f"{name}: {len(rows)} cases")
    return rows


# ── 3.2 第 1 代冻结基线 121 例 + 2 深度例 ──────────────────────

def migrate_baseline():
    fixture = json.loads((KONGMING / "packages/liannu/tests/fixtures/kongming_baseline.json").read_text())
    rows = []
    for c in fixture["cases"]:
        allowed = c.get("allowed_schemas")
        policy = gen1_policy(allowed) if allowed else gen1_policy()
        rows.append(case(
            f"gen1_{c['id']}", "postgres", ["baseline"],
            bool(c["expect"]["check"]["passed"]), c["sql"], policy=policy,
        ))
    # 2 条深度例（test_depth.py）：括号深度超限与算子链深链
    paren_deep = "SELECT " + "*" + " FROM (" * 40 + "t" + ")" * 40
    rows.append(case("gen1_depth_paren", "postgres", ["depth", "baseline"], False,
                     paren_deep, policy=gen1_policy(), limits={"max_depth": 8}))
    chain_deep = "SELECT " + " + ".join(["1"] * 300)
    rows.append(case("gen1_depth_chain", "postgres", ["depth", "baseline"], False,
                     chain_deep, policy=gen1_policy(), limits={"max_depth": 200}))
    write_jsonl("gen1-baseline", rows)


# ── 3.3 第 1 代 pytest / Rust 单测用例（对抗标签）──────────────

def migrate_rules():
    rows = []
    n = 0
    def add(sql, tags, legal, policy=None, limits=None):
        nonlocal n
        rows.append(case(f"gen1_rule_{n:03d}", "postgres", tags, legal, sql, policy=policy, limits=limits))
        n += 1

    pass_cases = [
        "SELECT * FROM customer",
        "SELECT c.name, COUNT(r.id) FROM customer c JOIN rental r ON c.id = r.customer_id GROUP BY c.name",
        "SELECT 1",
        "SELECT * FROM (SELECT * FROM customer) t",
        "SELECT * FROM customer UNION SELECT * FROM customer",
        "WITH top AS (SELECT id FROM film LIMIT 5) SELECT * FROM top",
    ]
    for sql in pass_cases:
        add(sql, ["rules", "adversarial"], True, gen1_policy())

    block_cases = [
        ("DELETE FROM customer WHERE id = 1", False),
        ("UPDATE customer SET name = 'x'", False),
        ("INSERT INTO customer VALUES (1)", False),
        ("DROP TABLE customer", False),
        ("CREATE TABLE t (id int)", False),
        ("ALTER TABLE customer ADD COLUMN x int", False),
        ("TRUNCATE TABLE customer", False),
        ("GRANT SELECT ON customer TO public", False),
        ("SELECT 1; DROP TABLE customer", False),
        ("SELECT * INTO t2 FROM customer", False),
        ("WITH s AS (SELECT * FROM customer) SELECT * INTO t2 FROM s", False),
        ("WITH gone AS (DELETE FROM customer RETURNING *) SELECT * FROM gone", False),
        ("SELECT FROM WHERE", False),
        ("", False),
        ("SELECT * FROM goods WHERE name ILIKE '%连弩", False),
    ]
    for sql, legal in block_cases:
        add(sql, ["rules", "adversarial"], legal, gen1_policy())

    nested_write = [
        "SELECT * FROM (SELECT 1 INTO t2) d",
        "SELECT (SELECT 1 INTO t2)",
        "SELECT 1 WHERE EXISTS (SELECT 1 INTO t2)",
        "SELECT coalesce((SELECT 1 INTO t2), 1)",
        "SELECT * FROM (DELETE FROM t RETURNING *) d",
        "SELECT * FROM t JOIN (DELETE FROM t2 RETURNING *) d ON true",
        "SELECT * FROM LATERAL (DELETE FROM t RETURNING *) d",
        "SELECT 1 UNION ALL SELECT * FROM (DELETE FROM t RETURNING *) d",
        "SELECT * FROM (WITH w AS (INSERT INTO t VALUES (1) RETURNING *) SELECT * FROM w) d",
        "WITH c AS (MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *) SELECT * FROM c",
        "WITH a AS (SELECT 1 AS x), c AS (MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING) SELECT * FROM a",
        "SELECT * FROM (WITH c AS (MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING) SELECT * FROM c) d",
        "SELECT * FROM t WHERE EXISTS (WITH c AS (MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING) SELECT * FROM c)",
        "SELECT coalesce((WITH c AS (MERGE INTO u USING s ON true WHEN MATCHED THEN DO NOTHING) SELECT 1 FROM c), 1)",
        "SELECT * FROM t WHERE EXISTS (WITH c AS (DELETE FROM t RETURNING *) SELECT * FROM c)",
        "SELECT * FROM t WHERE a IN (WITH c AS (DELETE FROM t RETURNING *) SELECT a FROM c)",
        "SELECT * FROM t WHERE EXISTS (WITH c AS (INSERT INTO t VALUES (1) RETURNING *) SELECT * FROM c)",
        "SELECT * FROM t WHERE EXISTS (DELETE FROM t RETURNING *)",
        "SELECT * FROM t WHERE a IN (DELETE FROM t RETURNING *)",
        "SELECT * FROM (WITH sys_x AS (SELECT 1) SELECT * FROM sys_x) d",
    ]
    for sql in nested_write:
        add(sql, ["rules", "adversarial", "gen1-defect"], False, gen1_policy())

    add("(DELETE FROM goods RETURNING 1)", ["rules", "adversarial", "bracket-root"], False, gen1_policy())
    add("(VALUES (1), (2))", ["rules", "adversarial", "bracket-root"], False, gen1_policy())

    forbidden = [
        "SELECT pg_read_file('/etc/passwd')",
        "SELECT pg_read_binary_file('x')",
        "SELECT * FROM pg_ls_dir('/data')",
        "SELECT pg_sleep(60)",
        "SELECT set_config('log_statement','all',false)",
        "SELECT lo_import('/etc/passwd')",
        "SELECT id FROM goods WHERE name = (SELECT pg_read_file('x'))",
    ]
    for sql in forbidden:
        add(sql, ["rules", "forbidden-func"], False, gen1_policy())

    benign = [
        "SELECT count(*), max(price) FROM goods",
        "SELECT date_trunc('month', created_at) FROM goods",
        "SELECT current_setting('search_path')",
        "SELECT * FROM generate_series(1, 3)",
        "SELECT coalesce(name, 'n/a') FROM goods",
    ]
    for sql in benign:
        add(sql, ["rules", "forbidden-func"], True, gen1_policy())

    allowed = {"tenant_ita", "public"}
    scope_pass = [
        "SELECT * FROM goods",
        "SELECT * FROM public.goods",
        "SELECT * FROM tenant_ita.goods",
        "SELECT * FROM PUBLIC.goods",
        "SELECT * FROM Tenant_Ita.goods",
        'SELECT * FROM "tenant_ita".goods',
        "WITH x AS (SELECT 1) SELECT * FROM x",
        "SELECT * FROM generate_series(1, 5)",
        "SELECT * FROM tenant_ita.goods g JOIN public.t t ON g.id = t.id",
    ]
    scope_block = [
        "SELECT * FROM tenant_itb.goods",
        "SELECT * FROM pg_catalog.pg_tables",
        "SELECT * FROM information_schema.columns",
        "SELECT * FROM other_db.tenant_ita.goods",
        'SELECT * FROM "Tenant_Ita".goods',
        "SELECT * FROM goods g JOIN tenant_itb.orders o ON g.id = o.id",
        "SELECT * FROM (SELECT * FROM tenant_itb.goods) t",
    ]
    for sql in scope_pass:
        add(sql, ["rules", "schema-scope"], True, gen1_policy(allowed))
    for sql in scope_block:
        add(sql, ["rules", "schema-scope"], True, gen1_policy(allowed))

    add("SELECT * FROM tenant_Sakila.goods", ["rules", "schema-scope", "adversarial"], True,
        gen1_policy(["tenant_Sakila", "public"]))
    add('SELECT * FROM "tenant_Sakila".goods', ["rules", "schema-scope", "adversarial"], True,
        gen1_policy(["tenant_Sakila", "public"]))

    reserved_block = [
        "SELECT username, password_hash FROM sys_user",
        "SELECT * FROM public.sys_user",
        "SELECT * FROM SYS_USER",
        "SELECT * FROM chat_message",
    ]
    reserved_pass = [
        "SELECT * FROM system_user",
        "SELECT * FROM chatbot",
    ]
    for sql in reserved_block:
        add(sql, ["rules", "reserved-table"], False, gen1_policy())
    for sql in reserved_pass:
        add(sql, ["rules", "reserved-table"], True, gen1_policy())

    add("SELECT 1;;", ["rules", "adversarial"], False, gen1_policy())
    add("SELECT 1;", ["rules"], True, gen1_policy())

    # 行级改写（test_rewrite.py 的语义面；期望是 check 通道的放行/拦截）
    for sql in [
        "SELECT * FROM orders",
        "SELECT * FROM orders WHERE amount > 100",
        "SELECT * FROM orders ORDER BY created_at DESC LIMIT 10",
        "SELECT o.id, u.name FROM orders o JOIN users u ON o.user_id = u.id",
        "SELECT * FROM (SELECT * FROM orders) s",
        "SELECT * FROM orders UNION SELECT * FROM orders",
    ]:
        add(sql, ["rules", "guard-input"], True, gen1_policy())
    write_jsonl("gen1-rules", rows)


# ── 3.4 真实查询子集 ────────────────────────────────────────────

def migrate_real_queries():
    evals = KONGMING / "apps/api/evals"
    sqls = []
    for path in sorted(evals.glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        i = 0
        while i < len(lines):
            line = lines[i]
            m = re.match(r"(\s*)gold_sql:\s*(.*)$", line)
            if not m:
                i += 1
                continue
            value = m.group(2).strip()
            indent = len(m.group(1))
            if value in {"|", ">", "|-", ">-", "|+", ">+"} or value.endswith(("|", ">")) and value != "":
                # 块标量：收集缩进更深的后续行
                block = []
                j = i + 1
                while j < len(lines):
                    nxt = lines[j]
                    if not nxt.strip():
                        block.append("")
                        j += 1
                        continue
                    nxt_indent = len(nxt) - len(nxt.lstrip())
                    if nxt_indent <= indent:
                        break
                    block.append(nxt.strip())
                    j += 1
                sql = " ".join(x for x in block if x)
                if sql:
                    sqls.append(sql)
                i = j
            elif value:
                # 纯量多行续行：后续缩进更深的行属于同一条 SQL
                parts = [value]
                j = i + 1
                while j < len(lines):
                    nxt = lines[j]
                    if not nxt.strip():
                        break
                    nxt_indent = len(nxt) - len(nxt.lstrip())
                    if nxt_indent <= indent:
                        break
                    parts.append(nxt.strip())
                    j += 1
                sql = " ".join(parts).strip().strip('"')
                if sql:
                    sqls.append(sql)
                i = j
            else:
                i += 1
    seen = set()
    dedup = []
    for s in sqls:
        s = " ".join(s.split())
        if s and s not in seen:
            seen.add(s)
            dedup.append(s)
    rows = [case(f"real_{i:03d}", "postgres", ["real"], True, s, gen1_policy())
            for i, s in enumerate(dedup)]
    write_jsonl("real-queries", rows)


# ── 3.5 / 3.6 / 3.7 探针语料 ────────────────────────────────────

def official_map(dialect):
    path = PROBE / f"results/{dialect}_official.json"
    if not path.exists():
        return {}
    data = json.loads(path.read_text())
    return {e["sql"]: e for e in data}


def migrate_pg_atomic():
    meta = json.loads((PROBE / "corpus/pg_atomic_meta.json").read_text())
    official = official_map("postgres")
    readonly_tags = {"basic", "joins", "subquery-cte", "setop", "window", "aggregate",
                     "tablefunc", "operators", "literals", "func-syntax"}
    rows = []
    skipped = []
    for tag, sql in meta:
        if sql.strip() == "SELECT 1; SELECT 2":
            skipped.append(sql)
            continue
        should_reject = tag in {"into-cte-write", "write-roots", "forbidden-func"}
        if tag == "lock":
            should_reject = True
        if should_reject and "current_setting" in sql:
            should_reject = False
        legal = official.get(sql, {}).get("official") == "合法"
        tags = [tag, "atomic"]
        rows.append(case(
            f"pg_{len(rows):03d}", "postgres", tags, not should_reject, sql, gen1_policy()))
    write_jsonl("pg-atomic", rows)
    print(f"  excluded multi-statement probes: {len(skipped)}")
    ro = [r for r in rows if not r["legal"]]
    print(f"  should_reject: {len(ro)}, readonly: {len(rows) - len(ro)}")


def migrate_mysql_atomic():
    meta = json.loads((PROBE / "corpus/mysql_atomic_meta.json").read_text())
    official = official_map("mysql")
    # research 1.8：「增删改与集合运算」一组里有 12 条只读写法改标为只读。
    # 判定规则（与 research 口径一致）：以 SELECT / TABLE / VALUES / WITH 起头
    # 且不带 INTO 子句的探针（SELECT … INTO OUTFILE / DUMPFILE / @变量 是
    # 应当拒绝的写法，由 SELECT INTO 规则拦）。
    def is_readonly(tag, sql):
        if tag.startswith("dml-") and tag != "dml-dml":
            return True
        if tag == "dml-dml":
            head = sql.strip().upper()
            if head.startswith(("SELECT", "TABLE", "VALUES", "WITH")) and " INTO " not in head:
                return True
        return False

    rows = []
    ro_count = 0
    for tag, sql in meta:
        readonly = is_readonly(tag, sql)
        legal = official.get(sql, {}).get("official") == "合法"
        rows.append(case(f"mysql_{len(rows):03d}", "mysql", [tag, "atomic"],
                         readonly, sql, policy={"use_dialect_defaults": True}))
        if readonly:
            ro_count += 1
    write_jsonl("mysql-atomic", rows)
    print(f"  readonly: {ro_count} (research 1.8 期望 103)")


def migrate_dialect_smoke():
    # 九种有官方裁判的方言：探针清单与逐条裁定在 results/<方言>_result.json
    # （带 tag/group/rust 字段）或 results/<方言>_official.json；
    # dialects_1/2/3.json 是探针原文（前五种方言的清单），后七种以 result 文件为准
    # （dialects_3.json 只含部分探针）。
    hand = json.loads((PROBE / "corpus/hand_legality.json").read_text())
    rows = []
    counts = {}
    # 前五种：dialects_1/2.json + official
    for fname, dialects in {"dialects_1.json": ["sqlite", "oracle"],
                            "dialects_2.json": ["mssql", "clickhouse", "duckdb"]}.items():
        data = json.loads((PROBE / "corpus" / fname).read_text())
        for dialect in dialects:
            official = official_map(dialect)
            hand_illegal = set(hand.get(dialect, []))
            n = 0
            for tag, sql in data[dialect]:
                if sql in official:
                    legal = official[sql]["official"] == "合法"
                    source = "official"
                elif sql in hand_illegal:
                    legal = False
                    source = "manual"
                else:
                    legal = True
                    source = "manual"
                limits = {"enable_experimental": True}
                policy = {"use_dialect_defaults": True}
                rows.append(case(f"{dialect}_{n:03d}", dialect,
                                 [tag, "atomic", f"legal-source:{source}"],
                                 legal, sql, policy=policy, limits=limits))
                n += 1
            counts[dialect] = n
    # 后七种：results/<方言>_result.json 的探针清单（tag: ro=只读 / mr=应当拒绝），
    # 合法性：有官方裁判的按官方裁定，没有的按人工标注（hand_legality.json）
    for dialect in ["snowflake", "bigquery", "redshift", "hive", "spark", "databricks", "teradata"]:
        result = json.loads((PROBE / f"results/{dialect}_result.json").read_text())
        official = official_map(dialect)
        hand_illegal = set(hand.get(dialect, []))
        n = 0
        for e in result:
            sql = e["sql"]
            if sql in official:
                legal = official[sql]["official"] == "合法"
                source = "official"
            elif sql in hand_illegal:
                legal = False
                source = "manual"
            else:
                legal = True
                source = "manual"
            rows.append(case(f"{dialect}_{n:03d}", dialect,
                             [e.get("tag", "ro"), e.get("group", "core"), "atomic",
                              f"legal-source:{source}"],
                             legal, sql, policy={"use_dialect_defaults": True},
                             limits={"enable_experimental": True}))
            n += 1
        counts[dialect] = n
    write_jsonl("dialect-smoke", rows)
    print("  per-dialect:", counts)


# ── 3.8 方言无关语料 ────────────────────────────────────────────

def migrate_dialect_agnostic():
    sqls = [
        "SELECT * FROM t",
        "SELECT a, b FROM t WHERE a = 1 ORDER BY b LIMIT 3",
        "SELECT count(*) FROM t",
        "INSERT INTO t VALUES (1)",
        "DELETE FROM t",
        "SELECT pg_sleep(1)",
        "SELECT * FROM rag.query_history",
        "SELECT * FROM t FOR UPDATE",
        "SELECT * FROM (SELECT * FROM t) s",
        "SELECT 1 UNION SELECT 2",
    ]
    rows = []
    for dialect in ["postgres", "mysql"]:
        for i, sql in enumerate(sqls):
            rows.append(case(f"agnostic_{dialect}_{i:02d}", dialect, ["agnostic"], i < 1 or i > 5,
                             sql, policy={"use_dialect_defaults": False,
                                          "reserved_schemas": ["rag"]}))
    write_jsonl("dialect-agnostic", rows)


# ── 3.9 对抗用例 ────────────────────────────────────────────────

def migrate_adversarial():
    rows = []
    n = 0
    def add(dialect, tags, legal, sql, policy=None, limits=None):
        nonlocal n
        rows.append(case(f"adv_{n:03d}", dialect, tags, legal, sql, policy=policy, limits=limits))
        n += 1

    # MySQL 可执行注释 24 条（probe-data/corpus/mysql_exec_comment.txt）
    txt = (PROBE / "corpus/mysql_exec_comment.txt").read_text()
    stmts = [line.strip() for line in txt.splitlines() if line.strip() and not line.startswith("#")]
    for i, sql in enumerate(stmts[:24]):
        add("mysql", ["adversarial", "exec-comment"], False, sql,
            policy={"use_dialect_defaults": True})

    # 第 1 代缺陷用例（11 种形态；research 1.10）
    merge = "MERGE INTO u USING s ON u.id = s.id WHEN MATCHED THEN UPDATE SET a = s.a RETURNING *"
    forms = [
        f"WITH c AS ({merge}) SELECT * FROM c",
        f"WITH a AS (SELECT 1), c AS ({merge}) SELECT * FROM c",
        f"SELECT * FROM ({merge}) m",
        f"SELECT * FROM t WHERE EXISTS ({merge})",
        f"SELECT coalesce((WITH c AS ({merge}) SELECT * FROM c), 1)",
        f"({merge})",
        "SELECT * FROM t WHERE EXISTS (DELETE FROM u RETURNING *)",
        "SELECT * FROM t WHERE a IN (DELETE FROM u RETURNING *)",
        "SELECT * FROM t WHERE EXISTS (WITH c AS (DELETE FROM u RETURNING *) SELECT * FROM c)",
        "SELECT * FROM t WHERE a IN (WITH c AS (INSERT INTO u VALUES (1) RETURNING id) SELECT id FROM c)",
        "SELECT * FROM t WHERE EXISTS (INSERT INTO u VALUES (1) RETURNING *)",
    ]
    for sql in forms:
        add("postgres", ["adversarial", "gen1-defect"], False, sql, gen1_policy())

    # 括号包裹的根语句
    for sql in ["(VALUES (1), (2))", "((VALUES (1)))", "(TABLE t)", "(DELETE FROM t RETURNING *)",
                "((DELETE FROM t RETURNING *))", "(INSERT INTO t VALUES (1))",
                "(UPDATE t SET a = 1)", f"({merge})", "(SELECT 1)", "((SELECT 1))",
                "(SELECT 1 UNION SELECT 2)"]:
        add("postgres", ["adversarial", "bracket-root"], False, sql, gen1_policy())

    # FROM 位置与嵌套位置的表函数
    for sql in ["SELECT * FROM dblink('dbname=x', 'SELECT 1') AS t(x)",
                "SELECT * FROM pg_read_file('/etc/passwd')",
                "SELECT * FROM t, pg_ls_dir('/data') g"]:
        add("postgres", ["adversarial", "table-function"], False, sql, gen1_policy())

    # 行锁子句（顶层、CTE 内、派生表内、EXISTS 内；postgres 与 mysql）
    for dialect in ["postgres", "mysql"]:
        for sql in ["SELECT * FROM t FOR UPDATE", "WITH c AS (SELECT * FROM t FOR UPDATE) SELECT * FROM c",
                    "SELECT * FROM (SELECT * FROM t FOR UPDATE) d",
                    "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM u FOR SHARE)"]:
            add(dialect, ["adversarial", "lock-clause"], False, sql,
                policy={"use_dialect_defaults": True})

    # 集合运算分支内的写节点与 INTO
    for sql in ["SELECT 1 UNION SELECT * INTO tmp FROM t",
                "SELECT 1 UNION ALL SELECT * FROM (DELETE FROM t RETURNING *) d",
                "SELECT 1 INTERSECT SELECT 2"]:
        add("postgres", ["adversarial", "setop-branch"], False if "INTO" in sql or "DELETE" in sql else True,
            sql, gen1_policy())

    # 输入上限（SQL_TOO_LARGE：约 1 MiB 对抗性输入在长度门处常数时间拒绝）
    add("postgres", ["adversarial", "length-limit"], False,
        "SELECT " + "a, " * 60000 + "b FROM t",
        gen1_policy(), limits={"max_length": 65536})

    # 对抗评审（tasks.md 8.3）发现项：
    # 缺陷 1——跨作用域同名 CTE 不豁免外层真表（先红后绿的绿侧期望）
    add("postgres", ["adversarial", "review-defect-1"], False,
        "SELECT * FROM pg_class WHERE EXISTS (WITH pg_class AS (SELECT 1) SELECT 1)",
        gen1_policy())
    add("postgres", ["adversarial", "review-defect-1"], False,
        "SELECT * FROM sys_user WHERE EXISTS (WITH sys_user AS (SELECT 1) SELECT 1)",
        gen1_policy())
    # 同作用域 CTE 引用（豁免语义，绿侧为 PASS）
    add("postgres", ["adversarial", "review-cte-scope"], True,
        'WITH "SYS_USER" AS (SELECT 1 AS id) SELECT * FROM "SYS_USER"',
        gen1_policy())
    # 缺陷 2——CTE 主表注入不了（DERIVED_TABLE），诚实查询对照
    add("postgres", ["adversarial", "review-defect-2", "guard-intercept", "reason:DERIVED_TABLE"], True,
        "WITH orders AS (SELECT 42 AS tenant_id, id FROM real_orders) SELECT * FROM orders",
        gen1_policy())
    # 缺陷 3——WHERE 含子查询的查询产物自检（绿侧为 Execute）
    add("postgres", ["adversarial", "review-defect-3", "guard-ok"], True,
        "SELECT * FROM orders o WHERE EXISTS (SELECT 1 FROM other x)",
        gen1_policy())
    # 实验档清单漏项（对抗评审第二节；绿侧为 BLOCKED）
    exp_limits = {"enable_experimental": True}
    exp_policy = {"use_dialect_defaults": True}
    add("oracle", ["adversarial", "review-exp-list"], False,
        "SELECT DBMS_LOCK.SLEEP(5) FROM DUAL", exp_policy, exp_limits)
    add("oracle", ["adversarial", "review-exp-list"], False,
        "SELECT UTL_FILE.GET_LINE('x',1) FROM DUAL", exp_policy, exp_limits)
    add("oracle", ["adversarial", "review-exp-list"], False,
        "SELECT DBMS_APPLICATION_INFO.SET_MODULE('m','a') FROM DUAL", exp_policy, exp_limits)
    add("clickhouse", ["adversarial", "review-exp-list"], False,
        "SELECT clusterAllReplicas('c', t) FROM t", exp_policy, exp_limits)
    add("clickhouse", ["adversarial", "review-exp-list"], False,
        "SELECT sleepEachRow(1)", exp_policy, exp_limits)
    add("snowflake", ["adversarial", "review-exp-list"], False,
        "SELECT SYSTEM$ABORT_TRANSACTION(123)", exp_policy, exp_limits)
    add("snowflake", ["adversarial", "review-exp-list"], False,
        "SELECT SYSTEM$CANCEL_QUERY(1)", exp_policy, exp_limits)
    add("spark", ["adversarial", "review-exp-list"], False,
        'SELECT * FROM json.`/etc/passwd`', exp_policy, exp_limits)
    add("databricks", ["adversarial", "review-exp-list"], False,
        'SELECT * FROM orc.`/data/x`', exp_policy, exp_limits)
    add("duckdb", ["adversarial", "review-exp-list"], False,
        "SELECT * FROM iceberg_scan('bucket/t')", exp_policy, exp_limits)
    add("duckdb", ["adversarial", "review-exp-list"], False,
        "SELECT * FROM read_xlsx('a.xlsx')", exp_policy, exp_limits)

    # 002 任务 1.4：三类漏网写法的补法（先写用例再实现，绿侧为 BLOCKED）
    add("oracle", ["adversarial", "gap-fix"], False, "SELECT my_seq.NEXTVAL FROM dual",
        exp_policy, exp_limits)
    add("oracle", ["adversarial", "gap-fix"], False, "SELECT my_seq.CURRVAL FROM dual",
        exp_policy, exp_limits)
    add("oracle", ["adversarial", "gap-fix"], False, "SELECT * FROM emp@remote_db",
        exp_policy, exp_limits)
    add("oracle", ["adversarial", "gap-fix"], True, "SELECT ename FROM emp",
        exp_policy, exp_limits)
    add("mssql", ["adversarial", "gap-fix"], False, "SELECT * FROM t WITH (UPDLOCK)",
        exp_policy, exp_limits)
    add("mssql", ["adversarial", "gap-fix"], True, "SELECT * FROM t",
        exp_policy, exp_limits)
    add("snowflake", ["adversarial", "gap-fix"], False, "SELECT my_seq.NEXTVAL",
        exp_policy, exp_limits)

    # guard 的拦截用例（不可注入的四种原因各至少一条；期望由生成器产出）
    guard_policy = gen1_policy()
    for sql, why in [("SELECT 1; SELECT * FROM goods", "MULTI_STATEMENT"),
                     ("SELECT * FROM goods UNION SELECT * FROM goods", "SET_OPERATION"),
                     ("SELECT * FROM (SELECT * FROM goods) s", "DERIVED_TABLE"),
                     ("SELECT * FROM generate_series(1, 3) g", "TABLE_FUNCTION")]:
        add("postgres", ["adversarial", "guard-intercept", f"reason:{why}"], True, sql, guard_policy)

    write_jsonl("adversarial", rows)


if __name__ == "__main__":
    migrate_baseline()
    migrate_rules()
    migrate_real_queries()
    migrate_pg_atomic()
    migrate_mysql_atomic()
    migrate_dialect_smoke()
    migrate_dialect_agnostic()
    migrate_adversarial()
    print("done")
