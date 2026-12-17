#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""调度器：读 JSON 输入，把 SQL 以长度前缀协议喂给 Judge.java（单进程批量解析），
回收判定结果并写出结果 JSON。

用法：
  run.py <输入.json> <输出.json> <jars目录>              # 输入是探针数组 [{idx,tag,sql},...]
  run.py <输入.json> <输出.json> <jars目录> --sanity     # 输入是 sanity.json，取其中 hive 键
"""
import argparse
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
JAVA_BIN = "java"


def load_records(in_path, sanity):
    with open(in_path, "r", encoding="utf-8") as f:
        data = json.load(f)
    if sanity:
        recs = []
        hive = data["hive"]
        for s in hive.get("legal", []):
            recs.append({"idx": len(recs), "tag": "legal", "sql": s, "expected": "合法"})
        for s in hive.get("illegal", []):
            recs.append({"idx": len(recs), "tag": "illegal", "sql": s, "expected": "不合法"})
        return recs
    return data


def judge_all(sqls, jars_dir):
    cp = os.path.join(os.path.abspath(jars_dir), "*")
    cmd = [
        JAVA_BIN,
        "-XX:-UsePerfData",
        "-Duser.language=en",
        "-Duser.country=US",
        # JDK 17+ 强封装：Hive/Hadoop 启动脚本的标准解法，反射访问 JDK 内部字段需要显式 opens
        "--add-opens=java.base/java.net=ALL-UNNAMED",
        "--add-opens=java.base/java.lang=ALL-UNNAMED",
        "--add-opens=java.base/java.util=ALL-UNNAMED",
        "--add-opens=java.base/java.io=ALL-UNNAMED",
        "-cp", cp,
        os.path.join(HERE, "Judge.java"),
    ]
    payload = b"".join(
        str(len(s.encode("utf-8"))).encode("ascii") + b"\n" + s.encode("utf-8") + b"\n"
        for s in sqls
    )
    proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE)
    try:
        out_b, err_b = proc.communicate(payload, timeout=180)
    except subprocess.TimeoutExpired:
        proc.kill()
        out_b, err_b = proc.communicate()
        raise RuntimeError("java 超时（180s）被终止；stderr 尾部: %s" % err_b[-2000:].decode("utf-8", "replace"))
    if proc.returncode != 0:
        raise RuntimeError(
            "java 进程退出码 %d；stderr 尾部:\n%s"
            % (proc.returncode, err_b[-4000:].decode("utf-8", "replace"))
        )
    # 逐条解析响应流
    results = []
    pos = 0
    data = out_b
    for i in range(len(sqls)):
        nl = data.find(b"\n", pos)
        if nl < 0:
            raise RuntimeError("响应流在第 %d 条截断（无头部行）" % i)
        header = data[pos:nl].decode("utf-8")
        parts = header.split("\t")
        if len(parts) != 3:
            raise RuntimeError("第 %d 条头部格式不对: %r" % (i, header))
        verdict, exclass, mlen = parts[0], parts[1], int(parts[2])
        msg = data[nl + 1: nl + 1 + mlen].decode("utf-8", "replace")
        pos = nl + 1 + mlen + 1
        results.append({"official": verdict, "exception": exclass, "msg": msg})
    if len(results) != len(sqls):
        raise RuntimeError("响应条数 %d 与请求 %d 不一致" % (len(results), len(sqls)))
    return results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("input")
    ap.add_argument("output")
    ap.add_argument("jars")
    ap.add_argument("--sanity", action="store_true")
    args = ap.parse_args()

    records = load_records(args.input, args.sanity)
    results = judge_all([r["sql"] for r in records], args.jars)

    out = []
    for r, res in zip(records, results):
        item = {
            "idx": r["idx"],
            "tag": r.get("tag", ""),
            "sql": r["sql"],
            "official": res["official"],
            "official_msg": res["msg"][:300],
            "exception": res["exception"],
        }
        if args.sanity:
            item["expected"] = r["expected"]
        out.append(item)

    os.makedirs(os.path.dirname(os.path.abspath(args.output)), exist_ok=True)
    with open(args.output, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    # 摘要打 stdout
    legal = sum(1 for i in out if i["official"] == "合法")
    illegal = sum(1 for i in out if i["official"] == "不合法")
    other = sum(1 for i in out if i["official"] == "其他")
    print("total=%d legal=%d illegal=%d other=%d -> %s" % (len(out), legal, illegal, other, args.output))
    return 0


if __name__ == "__main__":
    sys.exit(main())
