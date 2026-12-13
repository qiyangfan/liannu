#!/usr/bin/env python3
"""把输入 JSON 转成 Java 裁判用的转义 TSV，每行一条：###RECORD###\\tidx\\ttag\\tsql（sql 已转义）。

转义规则（Judge.java 按同一规则还原）：反斜杠 -> 两个反斜杠，换行 -> \\n，回车 -> \\r，制表符 -> \\t。

输入有两种：
  - 探针：一个数组，每项带 idx、tag、sql；
  - 自检：带 bigquery 键的对象（legal 与 illegal 两组），按「前若干条合法、其后不合法」依次编号。
用法：mkinput.py <输入.json> <输出.tsv>
"""
import json
import sys


def esc(s):
    return (s.replace("\\", "\\\\").replace("\r", "\\r")
             .replace("\n", "\\n").replace("\t", "\\t"))


def records_of(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    if isinstance(data, list):
        return data
    sanity = data["bigquery"]
    n_legal = len(sanity["legal"])
    return [{"idx": i, "tag": ("legal" if i < n_legal else "illegal"), "sql": s}
            for i, s in enumerate(sanity["legal"] + sanity["illegal"])]


def main():
    src, dst = sys.argv[1], sys.argv[2]
    rows = records_of(src)
    with open(dst, "w", encoding="utf-8") as f:
        for r in rows:
            f.write("###RECORD###\t%s\t%s\t%s\n" % (r["idx"], r["tag"], esc(r["sql"])))
    print("mkinput: wrote", len(rows), "records ->", dst, file=sys.stderr)


if __name__ == "__main__":
    main()
