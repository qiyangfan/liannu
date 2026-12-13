# DuckDB 沙箱事实实测（第二组）：外联开关对各种文件与网络入口的覆盖
import duckdb
CSV = "/tmp/liannu-audit-main/out/sandbox-facts/leak.csv"
probes = [
    ("SELECT * FROM '%s'" % CSV, "FROM '文件' 简写"),
    ("SELECT * FROM read_csv('%s')" % CSV, "read_csv"),
    ("SELECT * FROM read_text('%s')" % CSV, "read_text"),
    ("SELECT * FROM glob('/etc/*')", "glob"),
    ("SELECT * FROM file_search('/etc/hosts')", "file_search"),
    ("SELECT * FROM parquet_scan('https://example.invalid/x.parquet')", "远程 parquet"),
    ("SELECT * FROM read_csv('https://example.invalid/x.csv')", "远程 csv"),
    ("SELECT * FROM 'https://example.invalid/x.csv'", "FROM '远程地址' 简写"),
    ("COPY (SELECT 1) TO '%s.copy' (FORMAT csv)" % CSV, "COPY TO 本地文件"),
    ("COPY (SELECT 1) TO 'https://example.invalid/x' (FORMAT csv)", "COPY TO 远程"),
    ("ATTACH '%s.db' AS leak (READ_ONLY)" % CSV, "ATTACH 本地库"),
    ("ATTACH 'https://example.invalid/x.db' AS leak", "ATTACH 远程库"),
    ("INSTALL httpfs", "INSTALL 扩展"),
    ("LOAD httpfs", "LOAD 扩展"),
    ("EXPORT DATABASE '/tmp/liannu-audit-main/out/sandbox-facts/exportdir'", "EXPORT DATABASE"),
    ("SELECT * FROM duckdb_secrets()", "读凭据清单"),
    ("SELECT * FROM duckdb_settings()", "读设置清单"),
    ("SELECT gethostname()", "读主机名"),
    ("SELECT current_user", "读当前用户"),
    ("SELECT current_query()", "当前查询"),
    ("SELECT nextval('s')", "序列"),
    ("SELECT uuid()", "uuid"),
    ("SELECT now()", "时间"),
    ("SELECT * FROM duckdb_databases()", "库清单"),
    ("SELECT * FROM duckdb_memory()", "内存信息"),
    ("SELECT * FROM duckdb_temporary_files()", "临时文件"),
    ("SELECT * FROM duckdb_extensions()", "扩展清单"),
    ("SELECT * FROM duckdb_variables()", "变量清单"),
    ("CALL load_aws_credentials()", "加载云凭据"),
    ("CREATE SECRET s (TYPE s3, KEY_ID 'a', SECRET 'b')", "建凭据"),
    ("SELECT * FROM postgres_scan('x', 'y', 'z')", "外部库扫描函数"),
    ("SELECT * FROM sqlite_scan('/etc/hosts', 't')", "sqlite_scan 读文件"),
    ("SELECT * FROM read_ndjson('%s')" % CSV, "read_ndjson"),
    ("SELECT * FROM read_json_auto('%s')" % CSV, "read_json_auto"),
    ("SELECT * FROM read_xlsx", "不存在的函数"),
    ("SELECT * FROM sniff_csv('%s')" % CSV, "sniff_csv"),
    ("SELECT * FROM which_secret('s3://x')", "which_secret"),
    ("SUMMARIZE SELECT 1", "普通语句"),
    ("CREATE TABLE t2(x INTEGER)", "建表"),
    ("CREATE VIEW v AS SELECT 1", "建视图"),
    ("CREATE MACRO m(a) AS a + 1", "建宏"),
    ("PRAGMA database_list", "PRAGMA"),
    ("CHECKPOINT", "CHECKPOINT"),
    ("SELECT COLUMNS(*) FROM (SELECT 1 AS a)", "COLUMNS 表达式"),
    ("SELECT * FROM query_table('nonexistent')", "query_table"),
    ("SELECT * FROM duckdb_logs()", "日志表函数"),
]
for sandbox in (False, True):
    conn = duckdb.connect(":memory:")
    if sandbox:
        conn.execute("SET enable_external_access=false")
    print("=== %s ===" % ("设防" if sandbox else "不设防"))
    for sql, label in probes:
        try:
            rows = conn.execute(sql).fetchmany(2)
            print("OK    | %-22s | %s" % (label, str(rows)[:110]))
        except Exception as e:
            print("DENY  | %-22s | %s | %s" % (label, type(e).__name__, str(e).split("\n")[0][:110]))
    conn.close()
