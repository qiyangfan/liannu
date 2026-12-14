# 沙箱事实实测（2026-12-13，主会话）

目的：给 010 的对拍裁判与对抗裁定选「样本读写不了文件、发不出网络请求」的做法，并确认它真的管用。

| 文件 | 做什么 |
| --- | --- |
| `duckdb_sandbox.py` / `.out` | DuckDB 2.0.1 不设防与 `SET enable_external_access=false` 之后，读文件、写文件、远程访问、内存表各自的可用性；同一连接里能不能改回去 |
| `duckdb_sandbox2.py` / `.out` | DuckDB 外联开关对 43 条语句的覆盖（其中 20 个是文件或网络入口） |
| `sqlite_sandbox.py` / `.out` | SQLite 3.53.2 的授权回调拦得住哪些动作（Python 自带的 sqlite3，库版本 3.53.2） |
| `sqlite_sandbox2.py` / `.out` | 授权回调的「黑名单」与「白名单」两种写法逐条对比；递归查询卡死与 `interrupt()` 掐断 |
| `sqlite_sandbox3.py` / `.out` | 白名单写法下，建索引、改表结构等语句实际触发的动作码 |

运行方式：`python3 -B duckdb_sandbox.py` 要用装了 duckdb 2.0.1 的环境；`python3 -B sqlite_sandbox*.py` 用系统 Python。
脚本与 `.out` 是当时原样跑出来的，没有事后改动，里面的路径指向当时的临时目录 `/tmp/liannu-audit-main/out/sandbox-facts`。
换地方重跑之前做两件事：

1. 改路径：`sed -i '' 's#/tmp/liannu-audit-main/out/sandbox-facts#<你的输出目录>#g' *.py`。
2. **把 `HOME` 指到一个临时目录再跑**：`HOME=$(mktemp -d) python3 -B duckdb_sandbox.py`。DuckDB 按 `HOME` 找
   用户目录，「不设防」那几段会让它自动下载扩展并写进 `.duckdb`；实测（2026-12-13）指到临时目录后，
   扩展目录建在临时目录下，真实用户目录不会被写。

归档后重跑过一遍（2026-12-13）：SQLite 的三个脚本除了随机值（`randomblob`）输出逐行相同；DuckDB 的两个脚本只重跑了
「设防」的部分（「不设防」的部分会触发自动下载扩展），除了随机值、当前时间与报错里的用户目录路径之外输出逐行相同——
设防之下 29 条被拒、17 条放行，与当时的记录一致。

## 结论

1. DuckDB：`SET enable_external_access=false` 之后，试的 20 个文件与网络入口全部被拒；内存表照常；
   同一连接里改不回去。不设防时 DuckDB 的自动安装扩展会往用户目录下的 `.duckdb` 写文件（实测一次 115 MB）。
2. SQLite：不设防时 `ATTACH` 能打开任意文件、`VACUUM INTO` 能写出库文件。授权回调要写成白名单：
   `CREATE INDEX` 触发 REINDEX、`ALTER TABLE` 触发 ALTER_TABLE、`ANALYZE` 触发 ANALYZE，
   语句内部还会调用 `printf` 这类函数；Python 的 `sqlite3` 没有导出 VACUUM 的动作码。
3. 卡死：一条递归上亿行的查询不掐的话两分钟还在跑；`interrupt()` 能掐断。沙箱必须带时间与内存上限。

ClickHouse 没有实测：含网络函数的语句不执行，裁定放断网容器里跑（设计决定）。
