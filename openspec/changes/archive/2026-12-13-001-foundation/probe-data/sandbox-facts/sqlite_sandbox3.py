# SQLite 沙箱事实实测（第三组）：白名单写法下，普通的建索引、改表结构为什么会碰到哪些动作码
import sqlite3
ALLOWED = {"SELECT", "READ", "UPDATE", "INSERT", "DELETE", "CREATE_TABLE", "DROP_TABLE", "CREATE_VIEW",
           "DROP_VIEW", "CREATE_INDEX", "DROP_INDEX", "CREATE_TRIGGER", "DROP_TRIGGER", "TRANSACTION",
           "SAVEPOINT", "RECURSIVE"}
allowed = {getattr(sqlite3, "SQLITE_" + n) for n in ALLOWED}
names = {}
for n in dir(sqlite3):
    if n.startswith("SQLITE_") and isinstance(getattr(sqlite3, n), int) and 1 <= getattr(sqlite3, n) <= 33:
        names.setdefault(getattr(sqlite3, n), []).append(n[7:])
def mk(log):
    conn = sqlite3.connect(":memory:", isolation_level=None)
    conn.execute("CREATE TABLE plain(id INTEGER, c TEXT)")
    conn.execute("INSERT INTO plain VALUES (1,'a')")
    def auth(action, arg1, arg2, dbname, source):
        ok = action in allowed or action == sqlite3.SQLITE_FUNCTION
        if not ok:
            log.append((names.get(action, [action]), arg1, arg2))
        return sqlite3.SQLITE_OK if ok else sqlite3.SQLITE_DENY
    conn.set_authorizer(auth)
    return conn
for sql in ("CREATE INDEX i ON plain(id)", "ALTER TABLE plain ADD COLUMN d TEXT",
            "ALTER TABLE plain RENAME TO plain2", "CREATE TRIGGER tr AFTER INSERT ON plain BEGIN SELECT 1; END",
            "CREATE TABLE t2(x)", "DROP TABLE plain", "REINDEX", "ANALYZE", "CREATE VIEW v AS SELECT 1",
            "UPDATE plain SET c = 'b'", "SELECT * FROM plain", "DELETE FROM plain", "INSERT INTO plain VALUES (2,'b')"):
    log = []
    conn = mk(log)
    try:
        conn.execute(sql).fetchall()
        r = "OK"
    except Exception as e:
        r = "DENY " + str(e)
    # 只报「被拒时」那一次
    print("%-62s | %-40s | 被拒的动作: %s" % (sql, r, log[-1] if (r != "OK" and log) else "-"))
    conn.close()
