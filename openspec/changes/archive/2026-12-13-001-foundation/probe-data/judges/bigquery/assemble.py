#!/usr/bin/env python3
"""把裁判输出的 JSONL 与输入 JSON 合成最终结果文件，并打印统计。

用法：assemble.py <输入.json> <裁判原始输出.jsonl> <结果.json> [--sanity]

- 输入是探针数组时：结果按输入顺序，每项带 idx、tag、sql、official、official_msg、exception。
- 输入是自检文件（带 bigquery 键）时加 --sanity：每项另带 expected 与 MISMATCH，并打印不符合的条目。
- official 的取值：合法 / 不合法 / 其他（「其他」是环境类异常，不算裁定）。
"""
import json
import sys


def load_jsonl(path):
    items = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.strip():
                items.append(json.loads(line))
    return items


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
    src, raw, out = sys.argv[1], sys.argv[2], sys.argv[3]
    sanity = "--sanity" in sys.argv[4:]
    got = {it["idx"]: it for it in load_jsonl(raw)}
    result = []
    for r in records_of(src):
        g = got[r["idx"]]
        item = {
            "idx": r["idx"],
            "tag": r["tag"],
            "sql": r["sql"],
            "official": g["official"],
            "official_msg": g["official_msg"],
            "exception": g["exception"],
        }
        if sanity:
            item["expected"] = "合法" if r["tag"] == "legal" else "不合法"
            if item["expected"] != item["official"]:
                item["MISMATCH"] = True
        result.append(item)
    with open(out, "w", encoding="utf-8") as f:
        json.dump(result, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print("assemble: wrote", len(result), "items ->", out, file=sys.stderr)

    dist = {"合法": 0, "不合法": 0, "其他": 0}
    for it in result:
        dist[it["official"]] = dist.get(it["official"], 0) + 1
    print("分布:", dist)
    if sanity:
        mism = [it for it in result if it.get("MISMATCH")]
        print("自检 %d 条，不符合预期 %d 条" % (len(result), len(mism)))
        for it in mism:
            print("  MISMATCH idx=%s sql=%r official=%s expected=%s exc=%s" % (
                it["idx"], it["sql"], it["official"], it["expected"], it["exception"]))
    else:
        print("-- 标为只读（ro）却被判不合法 --")
        for it in result:
            if it["tag"] == "ro" and it["official"] == "不合法":
                print("  idx=%s sql=%r msg=%s" % (
                    it["idx"], it["sql"], it["official_msg"][:160].replace("\n", " | ")))
        print("-- 标为应当拒绝（mr）却被判合法：语法层面成立，要靠语义层拦 --")
        for it in result:
            if it["tag"] == "mr" and it["official"] == "合法":
                print("  idx=%s sql=%r" % (it["idx"], it["sql"]))
        for it in result:
            if it["official"] == "其他":
                print("  其他：idx=%s exc=%s msg=%s" % (
                    it["idx"], it["exception"], it["official_msg"][:200].replace("\n", " | ")))


if __name__ == "__main__":
    main()
