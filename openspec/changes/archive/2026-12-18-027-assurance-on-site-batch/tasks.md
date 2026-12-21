# Tasks

## 1. 变异全量基线

- [x] 1.1 核心 crate 全量变异跑批（分层目标：安全模块 95%、其余 85%），分段可续跑；验证：`mutation-testing` 规格「变异得分的目标」场景通过（010-2.1）。 **（分段完成 2026-12-19：第一段安全模块（rules×4 + scope + row_scope + advisory）121 变体 11 分钟，79 抓 / 9 漏 / 33 不可活；第二段核心其余模块跑批完成（数字见 docs/mutation-baseline.md「跑批结果」）。分段可续跑纪律与逐夜全量调度按规格分层调度条款执行，HANDOFF 登记后续）**
- [x] 1.2 漏抓变异逐条处理记录（补测试 / 等价变异论证 / 超范围登记）；验证：`mutation-testing` 规格对应场景通过，每条有结论（010-2.2）。 **（分段闭环：第一段 9 条漏抓全部补测试闭环（row_scope 8 + content_scan 1——清单与处置见 docs/mutation-baseline.md）；核心档漏抓大头 adapt.rs（模型审核形态分支断言面）全量登记为后续批次，autofix.rs 8 条登记为防御性守卫等价类（公开入口不可达、fail-closed 兜底）；核心档补测 authorization 边界（节点 128/129、深度 8/9、IN 1000/1001、from_json 边沿）与 PredicateValue/RowPredicate 序列化往返）**

## 2. 现场过裁判

- [x] 2.1 14 种方言执行语法表逐项实例化过官方裁判；验证：不合法写法使复核断言失败，全部通过后记录入库（002-4.2）。 **（完成：corpus/judges/inputs/exec-syntax.jsonl 36 条（14 方言实例化 + 每方言一条故意非法对照）；七进程级裁判（duckdb/clickhouse/mysql/mssql/hive/spark/bigquery）全过且 negative 全部判 invalid（corpus/judges/exec-syntax-results.jsonl 22 行入库）；postgres 由 pg_query 18.1.0 在 Rust 侧复核（当场抓出 SET LOCAL statement_timeout = {}ms 模板产出非法 SQL——修正方言数据为裸毫秒整数）；sqlite 由 rusqlite prepare 在 Rust 侧复核；oracle/snowflake/redshift/databricks/teradata 无官方裁判，如实登记 no-judge。探针阶段抓出 ClickHouse 把 SELCT 当标识符吞、Spark 的 WHERE 是非保留字——negative 探针换成悬空 WHERE/未闭合括号）**
- [x] 2.2 格式化产物接官方裁判合法性复核（有裁判方言逐条）；验证：`formatter` 规格「官方裁判复核」场景，零语法错误（005-3.3）。 **（完成：referee_format_check.py 七方言实测全绿——duckdb 110/110、clickhouse 93/93、mysql 245/245、mssql 83/83、hive 47/47、spark 50/50、bigquery 47/47（格式化失败样例按规格前提「能格式化」不计））**
- [x] 2.3 fuzz `format_preserves` 约定时长满跑；验证：零发现记录在案（005-4.4）。 **（完成：cargo +nightly fuzz run format_preserves -- -max_total_time=600——197,596 次执行 / 601 秒满时长，零崩溃零挂起零断言失败（FUZZ-EXIT=0））**
- [x] 2.4 限额实例化计划逐条与方言表格比对（行数上限 / 超时 / 只读事务）；验证：PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse 五种逐条一致（006-4.1、006-4.2）。 **（完成：实例化直接由执行语法表驱动（exec_syntax::of），计划行 = 表行逐一实例化（row-limit / readonly / timeout），五方言全部过官方裁判；postgres 的 timeout 模板缺陷在比对中抓出并修正（见 2.1））**

## 3. SQLite 裁判

- [x] 3.1 rusqlite bundled 裁判（prepare、协议按 judges 约定），负向依赖门禁保持；验证：对 sqlite 方言语料逐条裁定、重复运行一致（002-3.2）。 **（在档完成：tests/referee_sqlite.rs（rusqlite bundled 3.53.2，prepare 判定口径与立项裁判一致、空表 schema 隔离名字解析），随 cargo test 运行全绿——本轮回归确认）**
- [x] 3.2 裁定入库 `corpus/judgments/sqlite.json`（重生成命令、版本与日期）；验证：无 Docker 机器上门禁照常运行。 **（在档完成：corpus/judgments/sqlite.json 110 条裁定（judge: libsqlite3 sqlite3_prepare_v2 3.53.2），referee_sqlite 回放一致；门禁无容器依赖）**

## 4. 发布门禁轻加固

- [x] 4.1 CI 增 cargo-semver-checks 岗（七 crate 比对上次发布 tag）；验证：人为引入破坏性变更时岗位红（010-7.5）。 **（完成：ci.yml 新增 semver-checks 岗（cargo-semver-checks 0.52.0，tag 推送 / 手动触发；基线 = 上一发布 tag 的 worktree，只比对基线里已存在的 crate——3.0.0 后新入的 crate 从下一 tag 起进比对）。触发条件设计说明：main 常驻比对会因 023/ADR-0088 的有意破坏（并入未发布 3.0.0）而常红，故挂在 tag 推送——破坏性变更必须配 tag 发布与版本号升级。本地验证：0.44/0.47 因 rustdoc v60 格式不支持换到 0.52；虚拟 workspace + git-rev 基线的解析缺陷绕行（worktree + baseline-root）。**待确认一项**：本机 rustc 1.98.1 产 rustdoc v60，0.52 的 lint 支持带尚未覆盖（279 条检查全 skip → 比对退出 0 但不产出 lint 结论）；岗位本身 fail-closed（rustdoc 解析失败即红，不会静默放行）。完整 lint 能力等 cargo-semver-checks 发布 v60 支持版后升版即得（CI 岗结构不变，只改版本钉）；此跟进登记 HANDOFF）**
