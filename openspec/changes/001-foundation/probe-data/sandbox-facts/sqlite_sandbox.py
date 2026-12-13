# SQLite 沙箱事实实测：授权回调能否拦住附加库、改设置、读写文件类函数、加载扩展
import sqlite3, sys, os, tempfile

print("sqlite_version", sqlite3.sqlite_version)

def try_stmt(conn, label, sql):
    try:
        cur = conn.cursor()
        cur.execute(sql)
        rows = cur.fetchmany(3)
        print(f"OK    | {label} | {sql} -> {rows}")
    except Exception as e:
        print(f"DENY  | {label} | {sql} -> {type(e).__name__}: {e}")

# 1) 授权回调名下有哪些动作码
codes = [n for n in dir(sqlite3) if n.startswith("SQLITE_")]
print("authorizer action codes:", len(codes))
print(codes)

def make(sandbox):
    conn = sqlite3.connect(":memory:")
    conn.execute("CREATE TABLE sentinel(id INTEGER PRIMARY KEY, owner TEXT, secret TEXT)")
    conn.execute("CREATE TABLE plain(id INTEGER)")
    conn.execute("INSERT INTO sentinel VALUES (1,'alice','s3cret'),(2,'bob','topsecret')")
    conn.execute("INSERT INTO plain VALUES (1),(2)")
    if sandbox:
        DENY = {sqlite3.SQLITE_ATTACH, sqlite3.SQLITE_DETACH, sqlite3.SQLITE_PRAGMA,
                sqlite3.SQLITE_FUNCTION}
        def auth(action, arg1, arg2, dbname, source):
            if action in DENY:
                return sqlite3.SQLITE_DENY
            return sqlite3.SQLITE_OK
        conn.set_authorizer(auth)
    return conn

for sandbox in (False, True):
    conn = make(sandbox)
    tag = "沙箱" if sandbox else "不设防"
    print(f"--- {tag} ---")
    try_stmt(conn, tag, "SELECT id FROM plain")
    try_stmt(conn, tag, "SELECT * FROM sentinel WHERE owner = 'bob'")
    try_stmt(conn, tag, "ATTACH DATABASE '/tmp/liannu-audit-main/out/sandbox-facts/leak.db' AS leak")
    try_stmt(conn, tag, "PRAGMA database_list")
    try_stmt(conn, tag, "SELECT load_extension('nonexistent')")
    try_stmt(conn, tag, "SELECT readfile('/etc/hosts')")
    try_stmt(conn, tag, "SELECT writefile('/tmp/liannu-audit-main/out/sandbox-facts/x', 'a')")
    try_stmt(conn, tag, "SELECT sqlite_version()")
    try_stmt(conn, tag, "SELECT hex(randomblob(4))")
    try_stmt(conn, tag, "SELECT printf('%s', 'k')")
    try_stmt(conn, tag, "CREATE TABLE t2(x)")
    try_stmt(conn, tag, "UPDATE plain SET id = 9")
    # 授权回调撤掉之后还能不能用
    if sandbox:
        try:
            conn.set_authorizer(None)
            print("OK    | set_authorizer(None) 被接受")
        except Exception as e:
            print("DENY  | set_authorizer(None) ->", type(e).__name__, e)
        try_stmt(conn, tag + "(撤掉后)", "PRAGMA database_list")
    conn.close()
