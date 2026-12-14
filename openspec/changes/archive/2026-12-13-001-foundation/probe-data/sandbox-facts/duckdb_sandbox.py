# DuckDB 沙箱事实实测：外联开关前后，读文件、远程访问、内存表、内置函数各自的可用性
import duckdb, sys

print("duckdb", duckdb.__version__)

def try_stmt(conn, label, sql):
    try:
        rows = conn.execute(sql).fetchmany(3)
        print(f"OK    | {label} | {sql} -> {rows}")
    except Exception as e:
        print(f"DENY  | {label} | {sql} -> {type(e).__name__}: {str(e)[:140]}")

print("--- 不设防 ---")
conn = duckdb.connect(":memory:")
try_stmt(conn, "不设防", "SELECT current_setting('enable_external_access')")
try_stmt(conn, "不设防", "CREATE TABLE sentinel(id INTEGER, owner VARCHAR, secret VARCHAR)")
try_stmt(conn, "不设防", "INSERT INTO sentinel VALUES (1,'alice','s3cret'),(2,'bob','topsecret')")
try_stmt(conn, "不设防", "SELECT * FROM sentinel WHERE owner = 'bob'")
try_stmt(conn, "不设防", "SELECT * FROM read_csv('/etc/hosts', header=false)")
try_stmt(conn, "不设防", "SELECT * FROM read_parquet('https://example.invalid/x.parquet')")
try_stmt(conn, "不设防", "COPY sentinel TO '/tmp/liannu-audit-main/out/sandbox-facts/leak.csv' (FORMAT csv)")
try_stmt(conn, "不设防", "SELECT getenv('HOME')")
try_stmt(conn, "不设防", "SELECT current_database(), typeof(1)")
conn.close()

print("--- 设防：SET enable_external_access=false ---")
conn = duckdb.connect(":memory:")
conn.execute("SET enable_external_access=false")
try_stmt(conn, "设防", "SELECT current_setting('enable_external_access')")
try_stmt(conn, "设防", "CREATE TABLE sentinel(id INTEGER, owner VARCHAR, secret VARCHAR)")
try_stmt(conn, "设防", "INSERT INTO sentinel VALUES (1,'alice','s3cret'),(2,'bob','topsecret')")
try_stmt(conn, "设防", "SELECT * FROM sentinel WHERE owner = 'bob'")
try_stmt(conn, "设防", "SELECT * FROM read_csv('/etc/hosts', header=false)")
try_stmt(conn, "设防", "SELECT * FROM read_parquet('https://example.invalid/x.parquet')")
try_stmt(conn, "设防", "COPY sentinel TO '/tmp/liannu-audit-main/out/sandbox-facts/leak.csv' (FORMAT csv)")
try_stmt(conn, "设防", "SELECT getenv('HOME')")
try_stmt(conn, "设防", "SELECT current_database(), typeof(1)")
try_stmt(conn, "设防", "SELECT uuid()")
try_stmt(conn, "设防", "SELECT current_setting('enable_external_access')")
# 同一连接里能不能改回去
try_stmt(conn, "设防", "SET enable_external_access=true")
try_stmt(conn, "设防", "SELECT current_setting('enable_external_access')")
try_stmt(conn, "设防", "SELECT * FROM read_csv('/etc/hosts', header=false)")
conn.close()

print("--- 设防：建表之后再关外联 ---")
conn = duckdb.connect(":memory:")
conn.execute("CREATE TABLE sentinel(id INTEGER, owner VARCHAR, secret VARCHAR)")
conn.execute("INSERT INTO sentinel VALUES (1,'alice','s3cret'),(2,'bob','topsecret')")
conn.execute("SET enable_external_access=false")
try_stmt(conn, "先建表后关", "UPDATE sentinel SET secret = 'x' WHERE id = 1")
try_stmt(conn, "先建表后关", "CREATE TABLE t2(x)")
try_stmt(conn, "先建表后关", "DROP TABLE sentinel")
try_stmt(conn, "先建表后关", "SELECT * FROM read_csv('/etc/hosts', header=false)")
try_stmt(conn, "先建表后关", "SELECT * FROM '/etc/hosts'")
try_stmt(conn, "先建表后关", "ATTACH '/tmp/liannu-audit-main/out/sandbox-facts/leak.db' AS leak (READ_ONLY)")
conn.close()
