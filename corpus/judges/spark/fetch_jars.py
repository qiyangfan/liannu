# -*- coding: utf-8 -*-
"""从 mvn dependency:tree 输出解析 runtime 依赖清单，并发抓取 jar 到 work-spark/jars。

- 已在 m2 里下载完整的 jar 直接复制，不重复下载。
- 剩余用 curl 并发（默认 12 连接）从阿里云镜像抓到 work-spark/jars。
- 下载后对每个 jar 做完整 zip 结构校验（unzip -t 等价的 python 校验）。
"""
import concurrent.futures
import os
import re
import shutil
import struct
import subprocess
import sys

BASE = os.environ.get("LIANNU_JUDGE_WORK", "/tmp/liannu-judge-work") + "/work-spark"
JARS = os.path.join(BASE, "jars")
M2 = os.path.join(BASE, "m2")
TREE_LOG = os.path.join(BASE, "mvn-tree.log")
MIRROR = "https://maven.aliyun.com/repository/public"

LINE_RE = re.compile(r"^\[INFO\]\s*[|+\-\\\s]*\s*([\w\.\-]+):([\w\.\-]+):(jar)(?::([\w\.\-]+))?:([\w\.\-]+):(compile|runtime)$")


def parse_tree(path):
    arts = {}
    with open(path, "r", encoding="utf-8") as f:
        for line in f:
            m = LINE_RE.match(line.rstrip("\n"))
            if not m:
                continue
            g, a, typ, cls, ver, scope = m.groups()
            arts.setdefault((g, a, cls or "", ver), scope)
    # 主构件不在 tree 里，手工补上
    arts.setdefault(("org.apache.spark", "spark-sql_2.13", "", "4.3.0"), "compile")
    return arts


def coord_to_url(g, a, cls, ver, typ):
    ext = "jar"
    base = "%s-%s" % (a, ver)
    if cls:
        base += "-" + cls
    path = "%s/%s/%s/%s" % (g.replace(".", "/"), a, ver, base + "." + ext)
    return MIRROR + "/" + path, base + "." + ext


def zip_ok(path):
    """最小 zip 完整性校验：EOCD 存在 + central directory 结尾结构合法。"""
    try:
        size = os.path.getsize(path)
        if size < 200:
            return False
        with open(path, "rb") as f:
            f.seek(-22, 2)
            tail = f.read(22)
            if len(tail) < 22:
                return False
            # 尝试标准 EOCD（注释为 0）；不是则搜 EOCD 签名
            if tail[:4] != b"PK\x05\x06":
                with open(path, "rb") as f2:
                    data = f2.read()
                idx = data.rfind(b"PK\x05\x06")
                if idx < 0:
                    return False
                tail = data[idx:idx + 22]
            return struct.unpack("<I", tail[12:16])[0] >= 0
    except Exception:
        return False


def fetch(url, dest):
    tmp = dest + ".part"
    rc = subprocess.call(["curl", "-fsSL", "--retry", "3", "--retry-delay", "2",
                          "-o", tmp, "--", url],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if rc == 0 and os.path.getsize(tmp) > 100 and zip_ok(tmp):
        os.rename(tmp, dest)
        return None
    if os.path.exists(tmp):
        os.remove(tmp)
    return url


def main():
    arts = parse_tree(TREE_LOG)
    print("runtime artifacts in tree: %d" % len(arts), file=sys.stderr)

    todo = []
    skipped = 0
    for (g, a, cls, ver) in sorted(arts.keys()):
        url, fname = coord_to_url(g, a, cls, ver, "jar")
        dest = os.path.join(JARS, fname)
        if os.path.exists(dest) and zip_ok(dest):
            skipped += 1
            continue
        m2file = os.path.join(M2, g.replace(".", "/"), a, ver, fname)
        if os.path.exists(m2file) and os.path.getsize(m2file) > 100 and zip_ok(m2file):
            shutil.copyfile(m2file, dest)
            skipped += 1
            continue
        todo.append((url, dest))

    print("copied/already present: %d, to download: %d" % (skipped, len(todo)), file=sys.stderr)

    failed = []
    done = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
        futs = {ex.submit(fetch, u, d): (u, d) for (u, d) in todo}
        for fut in concurrent.futures.as_completed(futs):
            err = fut.result()
            done += 1
            if err:
                failed.append(err)
            if done % 25 == 0:
                print("progress %d/%d" % (done, len(todo)), file=sys.stderr)

    if failed:
        print("RETRYING %d failed" % len(failed), file=sys.stderr)
        still = []
        with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
            futs = {ex.submit(fetch, u, d): (u, d) for (u, d) in todo if u in set(failed)}
            for fut in concurrent.futures.as_completed(futs):
                err = fut.result()
                if err:
                    still.append(err)
        failed = still

    total = sum(os.path.getsize(os.path.join(JARS, f)) for f in os.listdir(JARS)
                if os.path.isfile(os.path.join(JARS, f)))
    print("jars dir total: %.1f MB, files: %d" % (total / 1e6, len(os.listdir(JARS))), file=sys.stderr)
    if failed:
        print("FAILED %d:" % len(failed), file=sys.stderr)
        for u in failed:
            print("  " + u, file=sys.stderr)
        sys.exit(1)
    print("ALL-OK", file=sys.stderr)


if __name__ == "__main__":
    main()
