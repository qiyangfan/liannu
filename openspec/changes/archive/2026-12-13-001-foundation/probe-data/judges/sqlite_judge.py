"""SQLite 官方裁判：只预编译（prepare），不执行任何语句，逐条给出「合法 / 语法错误」。

做法：用 ctypes 直接调 SQLite 的 C 接口——打开一个内存库、建几张空表（t、t1、t2、u，免得「表不存在」
干扰），对每条语句只调用 `sqlite3_prepare_v2`，随后立刻 `sqlite3_finalize`。预编译会走完语法分析与
名字解析，但一步都不执行。只有报「syntax error」一类才算不合法；「没有这个函数」这类不是语法问题。

为什么不用 Python 自带的 `sqlite3` 模块：它的 `execute` 对非查询语句会直接执行；用「一律拒绝的授权
回调」也不行——SQLite 在每条 SELECT 开始生成代码时就先问一次授权，拒绝了就停在那里，后面真正的
语法错被盖住（2026-12-13 实测：`SELECT * FROM (VALUES …) AS v(id, name)` 被这种做法误判成合法）。

用法：
    python judges/sqlite_judge.py            # 复核 results/sqlite_result.json 里登记的裁定
    python judges/sqlite_judge.py --write    # 把裁定写进 results/sqlite_official.json
"""
import ctypes
import ctypes.util
import json
import sqlite3
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
SCHEMA = ("CREATE TABLE t(a INT, b TEXT)", "CREATE TABLE t1(a INT)", "CREATE TABLE t2(a INT)",
          "CREATE TABLE u(tid INT, x INT)", "CREATE TABLE log(id INT)")


def load_libsqlite():
    """找到与 Python 的 sqlite3 模块同一个版本的动态库。"""
    prefix = getattr(sys.base_prefix, "realpath", lambda: sys.base_prefix)()
    cands = [ctypes.util.find_library("sqlite3"),
             *(str(p) for p in sorted(Path(prefix, "lib").glob("libsqlite3*.dylib"))),
             *(str(p) for p in sorted(Path(prefix, "lib").glob("libsqlite3*.so*"))),
             "/opt/homebrew/opt/sqlite/lib/libsqlite3.dylib", "/usr/lib/libsqlite3.dylib"]
    for path in cands:
        if not path:
            continue
        try:
            lib = ctypes.CDLL(path)
            lib.sqlite3_libversion.restype = ctypes.c_char_p
            if lib.sqlite3_libversion().decode() == sqlite3.sqlite_version:
                return lib, path
        except OSError:
            continue
    raise SystemExit(f"找不到版本为 {sqlite3.sqlite_version} 的 libsqlite3")


LIB, LIBPATH = load_libsqlite()
SQLITE_OPEN_READWRITE = 0x2
db = ctypes.c_void_p()
if LIB.sqlite3_open_v2(b":memory:", ctypes.byref(db), SQLITE_OPEN_READWRITE, None) != 0:
    raise SystemExit("打不开内存库")
for ddl in SCHEMA:
    err = ctypes.c_char_p()
    rc = LIB.sqlite3_exec(db, ddl.encode(), None, None, ctypes.byref(err))
    if rc != 0:
        raise SystemExit(f"建示例表失败：{err.value!r}")


def sqlite_judge(sql):
    stmt = ctypes.c_void_p()
    tail = ctypes.c_char_p()
    rc = LIB.sqlite3_prepare_v2(db, sql.encode("utf-8"), -1, ctypes.byref(stmt), ctypes.byref(tail))
    try:
        if rc == 0:
            rest = (tail.value or b"").strip(b" \t\r\n;")
            return "合法", ("多条语句：" + rest.decode("utf-8", "replace")[:80]) if rest else ""
        LIB.sqlite3_errmsg.restype = ctypes.c_char_p
        msg = (LIB.sqlite3_errmsg(db) or b"").decode("utf-8", "replace")
        low = msg.lower()
        if any(k in low for k in ("syntax error", "unrecognized token", "incomplete input")):
            return "语法错误", msg[:160]
        # 「没有这个表 / 列 / 函数」「列数与值的个数对不上」是预编译后段的名字解析与结构检查报的：
        # 语法已经过了，按合法记，把原话留在明细里
        return "合法", msg[:160]
    finally:
        if stmt.value:
            LIB.sqlite3_finalize(stmt)


def main():
    rows = json.loads((BASE / "results/sqlite_result.json").read_text(encoding="utf-8"))
    out, diff = [], 0
    for r in rows:
        official, msg = sqlite_judge(r["sql"])
        stored = "合法" if r["sqlite"][0] == "OK" else "语法错误"
        if official != stored:
            diff += 1
            print("与立项时的登记不同：", r["tag"], "|", r["sql"][:80], "| 当时", stored, "| 现在", official, "|", msg[:60])
        out.append({"tag": r["tag"], "sql": r["sql"], "official": official, "official_msg": msg,
                    "exception": "", "rust": r["rust"], "rust_kind": r.get("rust_kind") or r.get("detail")})
    print(f"libsqlite3 {LIBPATH}，版本 {sqlite3.sqlite_version}；{len(out)} 条；与立项时不同 {diff} 条；"
          f"合法 {sum(o['official'] == '合法' for o in out)}、语法错误 {sum(o['official'] == '语法错误' for o in out)}、"
          f"其他 {sum(o['official'] == '其他' for o in out)}")
    if "--write" in sys.argv:
        (BASE / "results/sqlite_official.json").write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        print("已写 results/sqlite_official.json")


if __name__ == "__main__":
    main()
