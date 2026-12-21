#!/usr/bin/env python3
# PR-06「注入语义等价」对拍裁判（026 任务 6.1；010 归档 3.3 落地）。
#
# 同一份数据建两套 schema：A 套基表直名（跑放行产物，绑定参数值）；B 套把
# 受保护表换成预过滤视图（跑原查询）。两边结果做多集合相等比较——相等即证明
# 注入后的产物与「预先过滤好的数据 + 原查询」语义一致（左连接不降级、分支
# 各自过滤）。
#
# 运行（duckdb 版本钉 2.0.1，与裁定入库口径一致）：
#   uv run --with duckdb==2.0.1 python -I corpus/judges/pr06_duckdb.py
# 输入：corpus/judges/inputs/pr06.jsonl（crates/liannu/tests/pr06_fixtures.rs 生成）
# 输出：corpus/judges/pr06-results.jsonl（证据 log，judges/README 同格式）
#
# 约束：产物文本里的 `:ds_N` 占位符按文本替换为 duckdb 的 `$ds_N`——样例集
# 的字符串字面量不得包含 ":ds_" 子串（夹具生成侧保证）。

import json
import os
import sys
from pathlib import Path

import duckdb

HERE = Path(__file__).resolve().parent
INPUT = HERE / "inputs" / "pr06.jsonl"
RESULTS = HERE / "pr06-results.jsonl"

# 与夹具同源：受保护表的预过滤谓词（create_by = 7）
RULE_VALUE = 7
SEED = {
    # 建表列序：goods(id, name, category_id, price, create_by)
    "goods_base": [
        (1, "a", 1, 10, 7),
        (2, "b", 1, 20, 9),
        (3, "c", 2, 30, 7),
        (4, "d", 2, 40, None),
    ],
    # orders(id, goods_id, create_by)；(3, 99, 7) 无匹配货品——左连接语义探针
    "orders_base": [
        (1, 1, 7),
        (2, 2, 9),
        (3, 99, 7),
        (4, 3, 7),
    ],
    # category(id, create_by)
    "category_base": [
        (1, 7),
        (2, 9),
    ],
}
COLUMNS = {
    "goods_base": "(id INT, name VARCHAR, category_id INT, price INT, create_by INT)",
    "orders_base": "(id INT, goods_id INT, create_by INT)",
    "category_base": "(id INT, create_by INT)",
}
# 未受保护表在两套 schema 里都按原名建表
UNPROTECTED = {"orders"}


def build_schema(con, protected_as_views):
    """protected_as_views=True：受保护表落 *_base 并建预过滤视图（B 套）。"""
    for table, rows in SEED.items():
        base = table.removesuffix("_base")
        if not protected_as_views:
            name = base  # A 套：全部基表直名（产物引用原名）
        elif base in UNPROTECTED:
            name = base  # B 套：未受保护表保持原名
        else:
            name = table  # B 套：受保护表落 *_base，预过滤视图顶原名
        con.execute(f"CREATE TABLE {name} {COLUMNS[table]}")
        for row in rows:
            marks = ", ".join(["?"] * len(row))
            con.execute(f"INSERT INTO {name} VALUES ({marks})", row)
    if protected_as_views:
        # 受保护表的视图定义来自夹具（每行自带 views 清单，按需建）
        return


def build_views(con, views):
    for view in views:
        con.execute(view["sql"])


def fetch_multiset(con, sql, params):
    placeholders = {}
    text = sql
    for i, value in enumerate(params):
        # :ds_N → $ds_N（duckdb 命名参数口径）
        name = f"ds_{i}"
        text = text.replace(f":{name}", f"${name}")
        placeholders[name] = value
    cur = con.execute(text, placeholders) if placeholders else con.execute(text)
    rows = cur.fetchall()
    return sorted(repr(tuple(r)) for r in rows)


def main():
    if not INPUT.exists():
        print(f"missing fixture input: {INPUT}; run `LIANNU_GEN_PR06=1 cargo test -p liannu --test pr06_fixtures` first", file=sys.stderr)
        return 2
    records = [json.loads(line) for line in INPUT.read_text().splitlines() if line.strip()]
    out = []
    failures = 0
    for rec in records:
        # A 套：基表直名，跑产物（绑定参数）
        con_a = duckdb.connect(":memory:")
        build_schema(con_a, protected_as_views=False)
        rows_a = fetch_multiset(con_a, rec["guarded_sql"], rec["param_values"])
        con_a.close()
        # B 套：受保护表换成预过滤视图，跑原查询
        con_b = duckdb.connect(":memory:")
        build_schema(con_b, protected_as_views=True)
        build_views(con_b, rec["views"])
        rows_b = fetch_multiset(con_b, rec["sql"], [])
        con_b.close()
        status = "match" if rows_a == rows_b else "mismatch"
        if status != "match":
            failures += 1
        out.append(json.dumps({
            "id": rec["id"],
            "dialect": "duckdb",
            "judge": f"duckdb {duckdb.__version__}",
            "date": "2026-12-19",
            "status": status,
            "rows_product": len(rows_a),
            "rows_view": len(rows_b),
        }, ensure_ascii=False))
        print(f"{rec['id']}: {status} (product={len(rows_a)} view={len(rows_b)})")
    RESULTS.write_text("\n".join(out) + "\n")
    print(f"wrote {RESULTS}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
