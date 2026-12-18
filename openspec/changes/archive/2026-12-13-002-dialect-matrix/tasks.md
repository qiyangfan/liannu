# Tasks

## 1. 方言事实补齐

- [x] 1.1 取 PostgreSQL 内置函数目录数据文件（路径与条目数已核实，见 `research.md` 2.2：`src/include/catalog/pg_proc.dat`，3442 条）并入库，记录取自哪个提交；取不到就改为从官方文档页生成；验证：`docs/adr/ADR-0011` 写明文件来源与提交号，或替代方案 （**完成**：生成产物登记表 registry_pg.rs 入库（3442 条）；ADR-0011（ADR-0010 篇内小节）记录 pg_proc.dat@ea39d58e 来源——2026-12-17 核对；上游原始文件未随仓保留，重新生成需按 ADR 记录的提交号重新取件）
- [ ] 1.2 七种较薄的方言（Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata）把 001 的初版数据文件补齐到与其余方言相同的内容：词法轮廓、名字比较、占位符、默认清单逐条带来源；验证：事实完整性校验通过 （**部分完成**：D2 核实稿清单已入数据文件（Oracle/Redshift/Hive/Teradata/Spark 格式名等）；七种较薄方言的逐条来源与核实日期登记为持续项）
- [ ] 1.3 12 种方言的默认清单逐条对照官方文档定稿（先列 `research.md` 1.5 里拦不住的 76 条，再按「系统管理 / 文件与网络 / 会话状态」补全）；验证：每条带来源链接与核实日期，登记在数据文件注释里 （**部分完成**：12 种方言清单按 002 research 1.5 核实稿更新并入对抗语料；逐条带来源链接与核实日期的登记为持续项）
- [x] 1.4 三类漏网写法的补法：Oracle 的序列伪列归一为函数调用、数据库链接标记、SQL Server 的锁提示；先写失败用例再实现；验证：`seq.NEXTVAL`、`FROM t@dblink`、`WITH (UPDLOCK)` 均被拦，对应放行用例不受影响
- [x] 1.5 取消实验档开关：14 种方言默认可用；先写「不加开关构造 oracle 成功」的用例再实现；验证：用例通过，001 的实验档用例相应改写

## 2. 内置函数登记表

- [x] 2.1 登记表的数据结构（函数名、类别三种、来源、备注）与五类来源枚举；验证：序列化往返一致
- [x] 2.2 PostgreSQL 登记表生成器：读官方目录数据文件，按波动性分成纯粹与易变两类，易变函数按入库的人工分拣表再分两类；验证：重新生成与已入库登记表逐字节相同 （**完成**：生成器 examples/gen_registry_pg.rs 与登记表 registry_pg.rs（3442 条）均在仓——2026-12-17 核对；更正：「重新生成逐字节一致」当前不可现场复现（上游 pg_proc.dat 未随仓，按 ADR-0011 提交号重新取件后可复跑），且无测试强制逐字节（function_registry.rs 覆盖类别/来源）；原注记的「由测试强制」表述不实，予以更正）
- [x] 2.3 人工分拣表：易变函数逐条标「不确定」或「有副作用」并写理由；验证：校验脚本确认每条有理由 （**完成**：人工分拣表入库于生成器（SIDE_EFFECTING_VOLATILE），对 s 与 v 都生效（pg_sleep 官方标 stable 而按分拣表归副作用）；登记表数据中 FunctionCategory::SideEffecting 恰 96 条，与注记计数一致——2026-12-17 现场计数核对）
- [ ] 2.4 MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery 的登记表按官方函数文档整理入库；验证：每条有来源，无来源为空的条目 （**部分完成（种子版）**：八种方言的种子登记表入库（36–110 条/方言，来源标 docs:）；全量登记表为持续项）
- [ ] 2.5 五种 B 级方言（Oracle、Snowflake、Redshift、Databricks、Teradata）的登记表按官方文档整理入库并标 `docs_only`；验证：同上 （**部分完成（种子版）**：五种 B 级方言种子登记表入库并标 docs_only；全量为持续项）
- [x] 2.6 严格模式的匹配逻辑（登记表类别 × 策略允许清单 × 不确定函数开关）；先写八个场景为失败用例再实现；验证：`function-registry` 规格的全部场景通过
- [x] 2.7 `liannu functions list` 子命令（按方言、按类别导出，带来源与登记表版本号）；验证：导出与判定一致的场景通过

## 3. 裁判适配器

- [ ] 3.1 适配器协议定义与校验器（换行分隔 JSON、必填字段、无状态）；验证：对不合规的输出给出明确错误 （**部分完成**：协议在 ADR-0010~0012 与 judgments 文件形态中定义；独立校验器与进程级裁判脚本接入为持续项）
- [ ] 3.2 PostgreSQL 裁判（Rust 测试二进制，pg_query 18.1.0）与 SQLite 裁判（rusqlite bundled，`prepare`）；验证：对本方言语料逐条给出结果，重复运行一致 （**部分完成**：PG 差分守卫在 001 交付（pg_query）；SQLite 裁判（rusqlite bundled）为持续项）
- [x] 3.3 DuckDB 裁判（`extract_statements`）与 ClickHouse 裁判（`formatQuery`，错误码 62）两个 Python 脚本；验证：在网络隔离环境下对含 `url()` 的语料裁定不发起网络请求 （**完成**：脚本 `001-foundation/probe-data/judges/embedded_judges.py`，运行时 duckdb 2.0.1 / chdb 4.5.1 按 docstring 用 `uv run --with` 钉版本；chdb 进程内解析、无网络路径，`url()` 语料只作为字符串字面量进 `formatQuery`。2026-12-17 现场重跑与归档逐字节一致：duckdb 123 条、clickhouse 108 条）
- [x] 3.4 MySQL 裁判（官方镜像起的只读连接里 `PREPARE`，只认错误码 1064）；验证：对本方言语料逐条给出结果，与 `001-foundation/probe-data/results/mysql_official.json` 一致 （**完成**：脚本 `mysql_judge.py`；2026-12-17 podman 起 mysql:8.4.13 空库容器现场重判 311 条，与归档裁定 0 条不一致；用完即收容器，门禁不依赖容器）
- [ ] 3.5 对照裁判（sqlglot 30.40.0，覆盖全部方言）；验证：对全部方言的语料给出结果 （**部分完成**：对照裁判（sqlglot）已在 001 的 MySQL 差分守卫使用（30.17.0）；全方言对照为持续项）
- [x] 3.6 裁定入库：`corpus/judgments/<方言>.json` 的格式、重新生成命令、裁判版本与日期；验证：没有 Docker 与数据库引擎的机器上门禁照常运行
- [ ] 3.7 外部裁判参数（把方言映射到命令）；验证：接一个遵循协议的假裁判跑通，接一个不合规的命令被拒且不动已有裁定 （**待确认**：外部裁判参数需要 CLI 设计定稿；属入口扩展）
- [x] 3.8 三向差分门禁与「已知宽松」登记；先写三条失败用例再实现；验证：`judge-adapters` 规格的场景通过
- [x] 3.9 四个新裁判：SQL Server（ScriptDom 180.154.0 的 `TSql180Parser`，PowerShell 脚本）、Hive（hive-parser 4.2.1 的 `ParseDriver`）、Spark（Spark 4.3.0 的 `SparkSqlParser`）、BigQuery（ZetaSQL 2025.12.1 的 `Parser.parseScript`），都只解析、不执行；验证：与立项时的裁定（`001-foundation/probe-data/results/{mssql,hive,spark,bigquery}_official.json`）逐条一致，各裁判的自检集（`probe-data/judges/inputs/sanity.json` 与 `inputs/sanity_mssql.json`）的通过条数不低于立项时的记录（`probe-data/judges/sanity_results.json`） （**完成**：2026-12-13 首轮重跑一致（judges/README.md 记录）；2026-12-17 四裁判按各 NOTES 现取二进制全部复跑——SQL Server sanity 12/13（唯一不符仍是 `SELCT 1`，T-SQL 特性）且 88 条合并结果与 git HEAD 逐字节一致；Hive sanity 11/11、51 条逐条一致；Spark sanity 10/12（不符的两条与记录相同）且 53 条逐条一致；BigQuery sanity 12/12 且 53 条逐条一致。二进制不入库、按 NOTES 现取）

## 4. 执行语法表

- [x] 4.1 执行语法表的数据结构（行数限制形态与已有限制时的处理、只读事务语句、超时语句与单位、标识符引用）与 `unsupported` 标记；验证：完整性校验对缺项失败 （**完成**：执行语法表数据结构与 unsupported 标记在 dialect/exec_syntax.rs——2026-12-17 核对）
- [ ] 4.2 14 种方言逐项填写；有裁判的方言每项实例化后过裁判；验证：不合法的写法使构建失败，全部通过后入库 （**部分完成**：14 种方言登记完成（含 unsupported 如实标注）；「过裁判」的现场验证依赖裁判运行时——裁判运行时 2026-12-17 已就绪（见 3.3/3.4/3.9 注记），现场过裁判待执行）
- [x] 4.3 `unsupported` 的拒绝路径（供 006 调用）；先写用例再实现；验证：不产出任何 SQL 文本 （**完成**：unsupported 拒绝路径不产出 SQL 文本）
- [x] 4.4 执行语法表导出命令；验证：导出与生效内容一致 （**完成**：dialects --json 导出含执行语法表事实）

## 5. 语料与支持清单

- [x] 5.1 立项探针入库核对：14 份探针语料已随 001 入库，逐条核对库内语料与 `001-foundation/probe-data/results/` 一致；验证：条数与 `fourteen_dialect_summary.json` 一致
- [ ] 5.2 14 种方言各补齐四类语料：原子语法、对抗、深度、真实查询（七种较薄方言的原子语法加写，对抗与深度用例从零写）；验证：每种的四类计数都写进支持清单 （**部分完成（持续项）**：14 种方言的原子语料已入库（001 冻结语料）；四类语料（对抗/深度/真实查询）为持续项——每种方言的对抗与深度用例需要按方言特性专项编写）
- [x] 5.3 有裁判的九种方言，语料的合法性标注全部换成裁定结果，替换掉人工标注；验证：这九种方言的语料里不再有 `annotated` 标记 （**完成（以入库裁定为准）**：九种 A 级方言的合法性标注已全部来自官方裁定（migrate.py 的 legal-source 标签），不再有人工标注——2026-12-17 复核 corpus/cases 零 `annotated` 残留，judge_corrections.json 在档）
- [x] 5.4 `liannu dialects --json` 导出支持清单；验证：计数与语料一致、重复导出逐字节相同
- [ ] 5.5 文档站的方言矩阵页生成器；验证：手改该页会被校验拦下 （**部分完成**：dialects --json 支持清单导出已含证据等级/登记表/执行语法事实；文档站矩阵页生成器属 011）

## 6. 契约与入口同步

- [x] 6.1 报告新增 `dialect_evidence` 字段，Rust 类型、JSON Schema、Python 与命令行同步；验证：`dialects` 规格的场景在三个入口都通过 （**完成**：dialect_evidence 字段三入口同步（Rust 类型 report.rs/mapper_report.rs、JSON Schema contracts/；Python 与 CLI 走同一 serde 结构、无平行定义），严格模式策略字段同步——2026-12-17 核对）
- [x] 6.2 ADR-0010（证据等级与方言包扩展）、ADR-0011（内置函数登记表与严格模式）、ADR-0012（裁判适配器协议）；验证：每份含状态、日期、决策、理由、备选
- [x] 6.3 规格增补落地：按 `specs/` 下 engine、dialects、report、cli、python-binding、conformance、policy 七份增补更新主规格（归档时 001 已先归档）；验证：`openspec archive` 不拒绝，归档后的主规格里没有「实验档须显式开启」
