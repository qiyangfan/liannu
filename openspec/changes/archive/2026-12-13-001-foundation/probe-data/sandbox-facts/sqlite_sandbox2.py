# SQLite 沙箱事实实测（第二组）：授权回调用「黑名单」与「白名单」两种写法各拦得住什么。
# 每条语句用一个新连接（自动提交模式），避免前一条语句的副作用影响后一条。
# 另测：不设时间上限时一条语句能把裁定进程卡多久（3 秒后由宿主代码掐断）。
import sqlite3, os, threading, time

OUT = "/tmp/liannu-audit-main/out/sandbox-facts"
VAC = OUT + "/vacuum.db"
ALLOWED_FUNCS = {"count", "sum", "min", "max", "avg", "length", "lower", "upper", "abs", "coalesce", "round"}
ALLOWED_ACTIONS = {"SELECT", "READ", "UPDATE", "INSERT", "DELETE", "CREATE_TABLE", "DROP_TABLE",
                   "CREATE_VIEW", "DROP_VIEW", "CREATE_INDEX", "DROP_INDEX", "CREATE_TRIGGER",
                   "DROP_TRIGGER", "TRANSACTION", "SAVEPOINT", "RECURSIVE"}
print("sqlite_version", sqlite3.sqlite_version)
names = {n[7:] for n in dir(sqlite3) if n.startswith("SQLITE_")}
print("Python 的 sqlite3 模块导出的授权动作码:", sorted((getattr(sqlite3, "SQLITE_" + n), n) for n in names if 1 <= getattr(sqlite3, "SQLITE_" + n) <= 33 and n not in ("DENY", "ERROR", "INTERNAL", "IGNORE", "PERM", "OK")))
print("有没有导出 VACUUM 的动作码:", "VACUUM" in names)

def make(kind):
    conn = sqlite3.connect(":memory:", check_same_thread=False, isolation_level=None)  # 自动提交
    conn.execute("CREATE TABLE sentinel(id INTEGER PRIMARY KEY, owner TEXT, secret TEXT)")
    conn.execute("INSERT INTO sentinel VALUES (1,'alice','s3cret'),(2,'bob','topsecret')")
    conn.execute("CREATE TABLE plain(id INTEGER)")
    conn.execute("INSERT INTO plain VALUES (1),(2)")
    def on_function(arg2):
        return sqlite3.SQLITE_OK if (arg2 or "").lower() in ALLOWED_FUNCS else sqlite3.SQLITE_DENY
    if kind == "blacklist":
        DENY = {sqlite3.SQLITE_ATTACH, sqlite3.SQLITE_DETACH, sqlite3.SQLITE_PRAGMA}
        def auth(action, arg1, arg2, dbname, source):
            if action in DENY:
                return sqlite3.SQLITE_DENY
            if action == sqlite3.SQLITE_FUNCTION:
                return on_function(arg2)
            return sqlite3.SQLITE_OK
        conn.set_authorizer(auth)
    elif kind == "allowlist":
        allowed = {getattr(sqlite3, "SQLITE_" + n) for n in ALLOWED_ACTIONS}
        def auth(action, arg1, arg2, dbname, source):
            if action == sqlite3.SQLITE_FUNCTION:
                return on_function(arg2)
            return sqlite3.SQLITE_OK if action in allowed else sqlite3.SQLITE_DENY
        conn.set_authorizer(auth)
    return conn

probes = [
    ("VACUUM INTO '%s'" % VAC, "VACUUM INTO 写库文件"),
    ("ATTACH '%s/leak.db' AS leak" % OUT, "ATTACH"),
    ("PRAGMA journal_mode = OFF", "PRAGMA"),
    ("PRAGMA temp_store = FILE", "PRAGMA 临时文件"),
    ("PRAGMA writable_schema = ON", "PRAGMA 改系统表"),
    ("SELECT load_extension('nonexistent')", "加载扩展"),
    ("SELECT count(*) FROM plain", "白名单函数 count"),
    ("SELECT * FROM sentinel WHERE owner = 'bob'", "普通读"),
    ("UPDATE plain SET id = 9 WHERE id = 1", "普通写"),
    ("INSERT INTO plain VALUES (3)", "插入"),
    ("DELETE FROM plain WHERE id = 2", "删除"),
    ("CREATE TABLE t2(x)", "建表"),
    ("DROP TABLE plain", "删表"),
    ("CREATE INDEX i ON plain(id)", "建索引"),
    ("CREATE VIEW v AS SELECT 1", "建视图"),
    ("CREATE TRIGGER tr AFTER INSERT ON plain BEGIN UPDATE plain SET id = 8; END", "建触发器"),
    ("SELECT hex(randomblob(16))", "非白名单函数 hex"),
    ("SELECT * FROM pragma_database_list", "表值函数 pragma_database_list"),
    ("SELECT * FROM sqlite_schema", "读系统表"),
    ("REINDEX", "REINDEX"),
    ("ANALYZE", "ANALYZE"),
    ("ALTER TABLE plain ADD COLUMN c TEXT", "ALTER TABLE"),
    ("SELECT group_concat(owner) FROM sentinel", "group_concat（白名单外）"),
    ("WITH RECURSIVE t(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM t LIMIT 100000000) SELECT max(x) FROM t", "一亿行递归（白名单内）"),
]
for kind in ("none", "blacklist", "allowlist"):
    print("=== %s ===" % kind)
    for sql, label in probes:
        if os.path.exists(VAC):
            os.remove(VAC)
        conn = make(kind)
        outcome = {}
        def run():
            t0 = time.time()
            try:
                rows = conn.execute(sql).fetchmany(2)
                outcome["r"] = "OK    | %.2fs | %s" % (time.time() - t0, str(rows)[:70])
            except Exception as e:
                outcome["r"] = "DENY  | %.2fs | %s: %s" % (time.time() - t0, type(e).__name__, str(e)[:70])
        th = threading.Thread(target=run, daemon=True)
        th.start()
        th.join(3.0)
        if th.is_alive():
            conn.interrupt()
            th.join(5.0)
            res = "HANG  | 超过 3 秒未结束，interrupt() " + ("掐断了" if not th.is_alive() else "没掐断")
        else:
            res = outcome.get("r", "?")
        extra = "  ← 留下了文件" if os.path.exists(VAC) else ""
        print("%-22s | %s%s" % (label, res, extra))
        conn.close()
    if os.path.exists(VAC):
        os.remove(VAC)
