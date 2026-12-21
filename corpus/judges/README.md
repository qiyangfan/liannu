# 内置官方裁判适配器（judge-adapters 规格）

九种官方裁判 + 一个对照裁判（sqlglot）的进程级适配器。协议：标准输入每行
`{"id", "dialect", "sql"}`，标准输出每行 `{"id", "syntax": "valid"|"invalid"[, "detail"]}`；
无状态、同样输入同样输出、单条内部错误折成 invalid 不连坐。

## 布局

| 文件/目录 | 裁判 | 判定机制（只解析不执行） |
| --- | --- | --- |
| `judge_embedded.py` | duckdb / clickhouse | `extract_statements` / 内嵌 chdb 的 `formatQuery`（错误码 62） |
| `judge_mysql.py` | mysql | 自起用完即删的 `mysql:8.4` 容器，`PREPARE` 只预编译，只认错误码 1064 |
| `judge_mssql.ps1` | mssql | ScriptDom `TSql180Parser.Parse`（DLL 不入库，获取步骤见立项 NOTES） |
| `judge_java.py` + `hive/` | hive | `hive-parser 4.2.1` 的 `ParseDriver.parse`（jar 经 Maven 镜像拉取） |
| `judge_java.py` + `spark/` | spark | Spark 4.3.0 `SparkSqlParser.parsePlan`（177 个 jar，约 300 MB，只拉不跑） |
| `judge_java.py` + `bigquery/` | bigquery | ZetaSQL 2025.12.1 `Parser.parseScript`（需 x86_64 JRE，Rosetta 跑 darwin 通道包） |
| `judge_contrast.py` | 全部 14 种 | sqlglot 只解析，对照性质，不是官方裁定 |
| `pr06_duckdb.py` | — | PR-06「注入语义等价」对拍裁判（026）：同一份数据两套 schema，放行产物跑原表 vs 原查询跑预过滤视图，多集合相等 |
| `adapter_cmd.py` | — | 各方言适配器的启动命令统一在此解析 |
| `protocol.py` | — | NDJSON 协议循环（内嵌裁判共用） |
| `inputs/` | — | 立项探针与自检集（`sanity*.json`），自检基线见归档 `sanity_results.json` |

`hive/ spark/ bigquery/` 三个目录是从 `001-foundation/probe-data/judges/` **原样晋升**的
立项实现（判定本体未改）；spark 的 `run.sh` 增加了 `custom` 模式供协议包装器调用，
其余步骤与立项逐字一致。各裁判的运行笔记（版本、镜像、坑）在归档目录的 `NOTES.md`。

postgres / sqlite 的官方裁判在 Rust 测试里（`crates/liannu/tests/differential_postgres.rs`
用 pg_query、`tests/referee_sqlite.rs` 用 rusqlite bundled），随 `cargo test` 运行，
没有进程级适配器。

## 怎么跑（驱动）

```bash
# 回放：现场裁定 vs 冻结裁定（corpus/judgments/），不一致退出码 1
.venv/bin/python -I corpus/tools/run_judges.py duckdb clickhouse mysql mssql hive spark bigquery
# 对照裁判全方言 -> corpus/judges/contrast-results.jsonl
.venv/bin/python -I corpus/tools/run_judges.py --contrast
# 重建裁定（先回放确认一致，再补齐晚加语料的缺口；默认 dry-run）
.venv/bin/python -I corpus/tools/regen_judgments.py <方言>... [--write]
# formatter 第三道门禁：格式化产物交官方裁判复核（005 任务 4.3）
.venv/bin/python -I corpus/tools/referee_format_check.py <方言>...
# 执行语法表实例化产物过裁判（027 任务 2.1；002 任务 4.2）
#   夹具：LIANNU_GEN_EXEC_SYNTAX=1 cargo test -p liannu --test exec_syntax_fixtures
#   postgres/pg_query 与 sqlite/rusqlite 在 Rust 测试内直接复核；其余七方言：
.venv/bin/python -I corpus/tools/exec_syntax_check.py duckdb clickhouse mysql mssql hive spark bigquery
# PR-06 对拍：注入产物跑原表 vs 原查询跑预过滤视图（026 任务 6.1）
#   夹具：LIANNU_GEN_PR06=1 cargo test -p liannu --test pr06_fixtures（重生成后人工甄别再入库）
.venv/bin/python -I corpus/judges/pr06_duckdb.py   # 证据 log 落 corpus/judges/pr06-results.jsonl
```

## 版本与隔离证明

- 裁定入库的版本口径见 `corpus/judgments/*.json` 的 `judge` 字段；
  现场重裁的记录在 `version`/`date`（如 `2026-12-16（现场重裁）`）。
- 隔离环境机器证明（judge-adapters「裁定不执行语句」场景）：
  `sh corpus/tools/prove_isolation.sh` —— docker `--network none` 下裁定含 `url()`
  的 ClickHouse 语料，全部合法即证明未发起网络请求。
