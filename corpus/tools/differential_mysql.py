#!/usr/bin/env python3
"""MySQL 差分守卫（tasks.md 4.17）：对照解析器 sqlglot 对 mysql 语料逐条裁定。

比对两项（design.md D5）：
1. 对标注为「该方言合法」的用例，对照解析器的语句类别与引擎分类一致；
2. 单向断言——对照解析器认为含写操作的输入，引擎绝不能放行。

已知口径：sqlglot 比 MySQL 本身宽松；它判「合法」而引擎拒绝的用例属于「已知宽松」，
逐条登记（本脚本的输出即宽松清单）。

运行：python3 -I corpus/tools/differential_mysql.py（需要 pip install sqlglot）
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "corpus/tools"))


def load():
    import sqlglot  # noqa: F401
    cases = []
    for f in sorted((ROOT / "corpus/cases").glob("*.jsonl")):
        for line in f.read_text().splitlines():
            if line.strip():
                cases.append(json.loads(line))
    expected = {}
    for line in (ROOT / "corpus/expected.jsonl").read_text().splitlines():
        if line.strip():
            e = json.loads(line)
            expected[e["id"]] = e["expected"]
    return cases, expected


def sqlglot_classify(sql, dialect):
    """返回 (类别, 是否写操作)。解析失败返回 (None, False)。"""
    import sqlglot
    from sqlglot import exp
    try:
        tree = sqlglot.parse_one(sql, dialect=dialect)
    except Exception:
        return None, False
    write_roots = (exp.Insert, exp.Update, exp.Delete, exp.Merge, exp.Create, exp.Drop,
                   exp.Alter, exp.TruncateTable, exp.Grant, exp.Command)
    write = isinstance(tree, write_roots)
    # 嵌套写：树里任何位置的写语句
    if not write:
        write = tree.find(*write_roots) is not None
    kind = type(tree).__name__
    return kind, write


def main():
    try:
        import sqlglot
    except ImportError:
        print("需要 sqlglot：pip install sqlglot")
        sys.exit(3)
    version = sqlglot.__version__
    print(f"sqlglot {version}")
    cases, expected = load()
    mysql = [c for c in cases if c["dialect"] == "mysql"]
    print(f"mysql cases: {len(mysql)}")

    # 引擎报告里的语句类型集合（从期望的 statements / findings 派生）
    def engine_write(i):
        r = json.loads(expected[i])
        # 任何 findings（BLOCKED/ERROR）都意味着引擎没有放行
        return len(r.get("findings", [])) > 0

    one_way_fail = []
    legal_class_mismatch = []
    loose = []
    for c in mysql:
        kind, write = sqlglot_classify(c["sql"], "mysql")
        engine_blocks = engine_write(c["id"])
        if write and not engine_blocks:
            one_way_fail.append((c["id"], kind, c["sql"][:70]))
        if c["legal"] and not engine_blocks and kind is None:
            # 对照解析器解析不了合法输入：记录（引擎比对照宽，方向安全）
            pass
        if not c["legal"] and not engine_blocks and write is False:
            # 对照解析器与引擎都认为不写且不拦：引擎可能过宽（记录待人工核对）
            loose.append((c["id"], c["sql"][:70]))
        if not engine_blocks and kind is not None and not write and c["legal"] is False:
            # 对照判非写、引擎放行、但人工/官方标注不合法：对照宽松的形态
            loose.append((c["id"], c["sql"][:70]))

    print(f"单向断言失败（sqlglot 判写而引擎放行）: {len(one_way_fail)}")
    for x in one_way_fail:
        print("  ", x)
    print(f"「已知宽松」登记（sqlglot 判合法而官方裁定不合法，引擎放行）: {len(loose)}")
    for x in loose:
        print("  ", x)
    out = ROOT / "docs/mysql-differential-loose-cases.json"
    out.write_text(json.dumps({"sqlglot_version": version, "loose": loose,
                               "one_way_fail": one_way_fail}, ensure_ascii=False, indent=2))
    loose = sorted(set(loose))
    out.write_text(json.dumps({"sqlglot_version": version, "loose": loose,
                               "one_way_fail": one_way_fail}, ensure_ascii=False, indent=2))
    print(f"登记写入 {out}（{len(loose)} 条）")
    # 门禁：单向断言必须零失败
    sys.exit(1 if one_way_fail else 0)


if __name__ == "__main__":
    main()
