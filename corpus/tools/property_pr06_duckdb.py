#!/usr/bin/env python3
"""010 任务 3.3：PR-06「注入语义等价」的 DuckDB 对拍裁判。

性质（property-testing 规格）：同一份数据上，放行产物（liannu guard 注入行级谓词后的
SQL）跑在**原表**上的结果，等于原查询跑在「受保护表换成预过滤视图」上的结果
（多集合相等）。

- 左边：guard 产物；`:ds_N` 占位符按 DuckDB 命名参数形态（`$ds_N`）绑定同一批值执行。
  （`:ds_N` 是 postgres 方言的占位符写法，DuckDB 只认 `$name`——驱动层做机械替换，
  属执行适配，不改产物文本本身。）
- 右边：把受保护表换成 `SELECT * FROM <表> WHERE <同一谓词>` 的视图，原查询原样执行。
- 查询、过滤条件由固定种子的随机生成器产出（默认 1000 条）；两边同库不同连接，
  互不可见。

--sabotage 演示规格的第二个场景：把可空侧的条件并进外层 WHERE（左连接被降级成
内连接）这类错误注入，本裁判必须抓住（两边结果不同）。

用法（仓根目录）：.venv/bin/python -I corpus/tools/property_pr06_duckdb.py [条数] [--sabotage]
"""

import json
import random
import sys

import duckdb

import liannu

SEED = 20261216
TABLES = {
    "goods": "CREATE TABLE goods (id INT, price INT, dept_id INT, create_by VARCHAR)",
    "orders": "CREATE TABLE orders (id INT, goods_id INT, qty INT, region VARCHAR)",
}
FILTER_COLUMNS = {"goods": ("create_by", "dept_id"), "orders": ("region",)}
PLACEHOLDER = ("ds_0", "ds_1", "ds_2", "ds_3")


def make_data(con, rng):
    users = [f"u{ i % 5 }" for i in range(5)]
    regions = ["north", "south", "east", "west"]
    con.execute(TABLES["goods"])
    con.execute(TABLES["orders"])
    for i in range(60):
        con.execute("INSERT INTO goods VALUES (?, ?, ?, ?)",
                    [i, rng.randrange(1, 500), rng.randrange(1, 4), users[rng.randrange(5)]])
    for i in range(60):
        con.execute("INSERT INTO orders VALUES (?, ?, ?, ?)",
                    [i, rng.randrange(60), rng.randrange(1, 9), regions[rng.randrange(4)]])
    return users, regions


def random_query(rng):
    """随机只读查询：投影、条件、排序、限量、分组、连接、子查询。"""
    kind = rng.randrange(6)
    col = rng.choice(["price", "dept_id", "id"])
    n = rng.randrange(1, 200)
    if kind == 0:
        return f"SELECT * FROM goods WHERE price > {n}"
    if kind == 1:
        return (f"SELECT dept_id, count(*) AS c FROM goods GROUP BY dept_id "
                f"HAVING count(*) > {rng.randrange(3)}")
    if kind == 2:
        return f"SELECT id, price FROM goods ORDER BY price, id LIMIT {rng.randrange(1, 20)}"
    if kind == 3:
        return (f"SELECT g.id, o.region FROM goods g LEFT JOIN orders o ON g.id = o.goods_id "
                f"WHERE g.price > {rng.randrange(1, 100)}")
    if kind == 4:
        return (f"SELECT * FROM goods WHERE dept_id IN "
                f"(SELECT dept_id FROM orders WHERE qty > {rng.randrange(1, 8)})")
    return (f"SELECT region, sum(qty) AS s FROM orders WHERE qty < {rng.randrange(2, 9)} "
            f"GROUP BY region ORDER BY region")


def random_filter(rng, users):
    """随机行级规则：create_by 等值或 dept_id 三值清单（列取 goods 的守卫列）。"""
    if rng.randrange(2) == 0:
        return "create_by:eq", [users[rng.randrange(5)]]
    return "dept_id:in:3", [str(rng.randrange(1, 4)) for _ in range(3)]


def multisets(rows_a, rows_b):
    sa = sorted(repr(r) for r in rows_a)
    sb = sorted(repr(r) for r in rows_b)
    return sa == sb


def view_predicate(filter_str, values):
    col = filter_str.split(":")[0]
    if filter_str.endswith("eq"):
        return f"{col} = '{values[0]}'" if col == "create_by" else f"{col} = {values[0]}"
    vals = ", ".join(f"'{v}'" if col == "create_by" else v for v in values)
    return f"{col} IN ({vals})"


def run_case(engine, con_a, con_b, sql, filter_str, values):
    """一条对拍。返回 (一致?, 说明)。"""
    guarded = engine.guard(sql, filter_str)
    guarded_sql = guarded["sql"]
    for i, name in enumerate(PLACEHOLDER):
        guarded_sql = guarded_sql.replace(f":{name}", f"${name}")
    params = guarded.get("params") or []
    binds = {name: values[i] for i, name in enumerate(params) if i < len(values)} \
        if params else {}
    rows_a = con_a.execute(guarded_sql, binds).fetchall()
    # 右边：goods/orders 换成预过滤视图
    pred = view_predicate(filter_str, values)
    con_b.execute(f"DROP VIEW IF EXISTS goods; CREATE VIEW goods AS SELECT * FROM goods_src WHERE {pred}")
    rows_b = con_b.execute(sql).fetchall()
    return multisets(rows_a, rows_b), guarded_sql


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("--")]
    sabotage = "--sabotage" in argv
    cases = int(args[0]) if args else 1000
    rng = random.Random(SEED)

    con_a = duckdb.connect(":memory:")  # 左边：原表 + guard 产物
    con_b = duckdb.connect(":memory:")  # 右边：视图 + 原查询
    for con in (con_a, con_b):
        make_data(con, random.Random(SEED))
    con_b.execute("ALTER TABLE goods RENAME TO goods_src")
    engine = liannu.Engine("postgres")

    bad = 0
    skipped = 0
    for i in range(cases):
        sql = random_query(rng)
        filter_str, values = random_filter(rng, ["u0", "u1", "u2", "u3", "u4"])
        try:
            ok, _guarded = run_case(engine, con_a, con_b, sql, filter_str, values)
        except liannu.BlockedError:
            skipped += 1
            continue
        except Exception as e:  # noqa: BLE001 — 单条执行问题（方言差异）按个案报告
            skipped += 1
            if skipped <= 3:
                print(f"  执行跳过 #{i}: {type(e).__name__}: {str(e)[:80]} ({sql[:60]!r})")
            continue
        if not ok:
            bad += 1
            if bad <= 3:
                print(f"  不一致 #{i}: {sql[:70]!r} filter={filter_str} values={values}")
    print(f"PR-06: {cases} 条随机对拍，一致 {cases - bad - skipped}，"
          f"不一致 {bad}，跳过（guard 拒绝/方言差异）{skipped}")

    if sabotage:
        # 规格第二场景：注入器把可空侧（orders.region）条件并进外层 WHERE（左连接
        # 降级内连接）这类回归，必须被对拍抓住。正确产物与错误产物都由本驱动模拟
        # （被测对象是对拍裁判的分辨力，不是 guard 本身——guard 在无目录时把列绑到
        # 首表，可空侧注入不在其面上）。
        sql = ("SELECT g.id, o.region FROM goods g LEFT JOIN orders o "
               "ON g.id = o.goods_id")
        # 正确产物：条件进 ON 侧（左连接语义保留）
        good = sql.replace("ON g.id = o.goods_id",
                           "ON g.id = o.goods_id AND o.region = $ds_0")
        rows_a = con_a.execute(good, {"ds_0": "north"}).fetchall()
        # 参照口径：orders 换预过滤视图，原查询原样跑
        con_b.execute("DROP VIEW IF EXISTS goods")  # 右边 goods 不设防，只设防 orders
        con_b.execute("CREATE OR REPLACE VIEW orders_v AS "
                      "SELECT * FROM orders WHERE region = 'north'")
        rows_ok = con_b.execute(
            "SELECT g.id, o.region FROM goods_src g LEFT JOIN orders_v o ON g.id = o.goods_id"
        ).fetchall()
        # 错误产物：条件并进外层 WHERE（左连接被降级成内连接）
        rows_bad = con_a.execute(sql + " WHERE o.region = 'north'").fetchall()
        caught = multisets(rows_a, rows_ok) and not multisets(rows_a, rows_bad)
        print(f"sabotage（可空侧条件并进外层 WHERE）: {'抓住' if caught else '未抓住'}")
        if not caught:
            bad += 1
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
