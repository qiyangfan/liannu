# -*- coding: utf-8 -*-
"""把输入 JSON 转成裁判用的单行 TSV（避免 Java 里手写 JSON 解析）。

用法:
  python3 -B to_tsv.py <json_path> <sanity_key|-> <out_tsv>

- 探针文件传 "-"：数组 [{idx, tag, sql}]，expected 留空。
- 自检文件传键名（如 spark）：{legal: [...], illegal: [...]}，expected 分别为 合法/不合法。
SQL 字段中反斜杠/制表符/换行/回车转义为 \\ \t \n \r，保证一行一条。
"""
import io
import json
import os
import sys

LEGAL = "\u5408\u6cd5"       # 合法
ILLEGAL = "\u4e0d\u5408\u6cd5"  # 不合法


def esc(s):
    return (s.replace("\\", "\\\\")
             .replace("\t", "\\t")
             .replace("\n", "\\n")
             .replace("\r", "\\r"))


def main():
    src, key, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    with io.open(src, "r", encoding="utf-8") as f:
        data = json.load(f)

    rows = []
    if key == "-":
        for item in data:
            rows.append((item["idx"], item["tag"], "", item["sql"]))
    else:
        node = data[key]
        legal = node.get("legal", [])
        illegal = node.get("illegal", [])
        for i, s in enumerate(legal):
            rows.append((i, "sanity", LEGAL, s))
        for i, s in enumerate(illegal):
            rows.append((len(legal) + i, "sanity", ILLEGAL, s))

    with io.open(dst, "w", encoding="utf-8") as f:
        for idx, tag, exp, sql in rows:
            f.write("%s\t%s\t%s\t%s\n" % (idx, tag, exp, esc(sql)))
    print("wrote %d rows -> %s" % (len(rows), dst))


if __name__ == "__main__":
    main()
