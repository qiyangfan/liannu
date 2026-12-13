# Tasks

## 1. 方言事实补齐

- [ ] 1.1 取 PostgreSQL 内置函数目录数据文件（路径与条目数已核实，见 `research.md` 2.2：`src/include/catalog/pg_proc.dat`，3442 条）并入库，记录取自哪个提交；取不到就改为从官方文档页生成；验证：`docs/adr/ADR-0011` 写明文件来源与提交号，或替代方案
- [ ] 1.2 七种较薄的方言（Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata）把 001 的初版数据文件补齐到与其余方言相同的内容：词法轮廓、名字比较、占位符、默认清单逐条带来源；验证：事实完整性校验通过
- [ ] 1.3 12 种方言的默认清单逐条对照官方文档定稿（先列 `research.md` 1.5 里拦不住的 76 条，再按「系统管理 / 文件与网络 / 会话状态」补全）；验证：每条带来源链接与核实日期，登记在数据文件注释里
- [ ] 1.4 三类漏网写法的补法：Oracle 的序列伪列归一为函数调用、数据库链接标记、SQL Server 的锁提示；先写失败用例再实现；验证：`seq.NEXTVAL`、`FROM t@dblink`、`WITH (UPDLOCK)` 均被拦，对应放行用例不受影响
- [ ] 1.5 取消实验档开关：14 种方言默认可用；先写「不加开关构造 oracle 成功」的用例再实现；验证：用例通过，001 的实验档用例相应改写

## 2. 内置函数登记表

- [ ] 2.1 登记表的数据结构（函数名、类别三种、来源、备注）与五类来源枚举；验证：序列化往返一致
- [ ] 2.2 PostgreSQL 登记表生成器：读官方目录数据文件，按波动性分成纯粹与易变两类，易变函数按入库的人工分拣表再分两类；验证：重新生成与已入库登记表逐字节相同
- [ ] 2.3 人工分拣表：易变函数逐条标「不确定」或「有副作用」并写理由；验证：校验脚本确认每条有理由
- [ ] 2.4 MySQL、SQLite、DuckDB、ClickHouse、SQL Server、Hive、Spark、BigQuery 的登记表按官方函数文档整理入库；验证：每条有来源，无来源为空的条目
- [ ] 2.5 五种 B 级方言（Oracle、Snowflake、Redshift、Databricks、Teradata）的登记表按官方文档整理入库并标 `docs_only`；验证：同上
- [ ] 2.6 严格模式的匹配逻辑（登记表类别 × 策略允许清单 × 不确定函数开关）；先写八个场景为失败用例再实现；验证：`function-registry` 规格的全部场景通过
- [ ] 2.7 `liannu functions list` 子命令（按方言、按类别导出，带来源与登记表版本号）；验证：导出与判定一致的场景通过

## 3. 裁判适配器

- [ ] 3.1 适配器协议定义与校验器（换行分隔 JSON、必填字段、无状态）；验证：对不合规的输出给出明确错误
- [ ] 3.2 PostgreSQL 裁判（Rust 测试二进制，pg_query 18.1.0）与 SQLite 裁判（rusqlite bundled，`prepare`）；验证：对本方言语料逐条给出结果，重复运行一致
- [ ] 3.3 DuckDB 裁判（`extract_statements`）与 ClickHouse 裁判（`formatQuery`，错误码 62）两个 Python 脚本；验证：在网络隔离环境下对含 `url()` 的语料裁定不发起网络请求
- [ ] 3.4 MySQL 裁判（官方镜像起的只读连接里 `PREPARE`，只认错误码 1064）；验证：对本方言语料逐条给出结果，与 `001-foundation/probe-data/results/mysql_official.json` 一致
- [ ] 3.5 对照裁判（sqlglot 30.40.0，覆盖全部方言）；验证：对全部方言的语料给出结果
- [ ] 3.6 裁定入库：`corpus/judgments/<方言>.json` 的格式、重新生成命令、裁判版本与日期；验证：没有 Docker 与数据库引擎的机器上门禁照常运行
- [ ] 3.7 外部裁判参数（把方言映射到命令）；验证：接一个遵循协议的假裁判跑通，接一个不合规的命令被拒且不动已有裁定
- [ ] 3.8 三向差分门禁与「已知宽松」登记；先写三条失败用例再实现；验证：`judge-adapters` 规格的场景通过
- [ ] 3.9 四个新裁判：SQL Server（ScriptDom 180.154.0 的 `TSql180Parser`，PowerShell 脚本）、Hive（hive-parser 4.2.1 的 `ParseDriver`）、Spark（Spark 4.3.0 的 `SparkSqlParser`）、BigQuery（ZetaSQL 2025.12.1 的 `Parser.parseScript`），都只解析、不执行；验证：与立项时的裁定（`001-foundation/probe-data/results/{mssql,hive,spark,bigquery}_official.json`）逐条一致，各裁判的自检集（`probe-data/judges/inputs/sanity.json` 与 `inputs/sanity_mssql.json`）的通过条数不低于立项时的记录（`probe-data/judges/sanity_results.json`）

## 4. 执行语法表

- [ ] 4.1 执行语法表的数据结构（行数限制形态与已有限制时的处理、只读事务语句、超时语句与单位、标识符引用）与 `unsupported` 标记；验证：完整性校验对缺项失败
- [ ] 4.2 14 种方言逐项填写；有裁判的方言每项实例化后过裁判；验证：不合法的写法使构建失败，全部通过后入库
- [ ] 4.3 `unsupported` 的拒绝路径（供 006 调用）；先写用例再实现；验证：不产出任何 SQL 文本
- [ ] 4.4 执行语法表导出命令；验证：导出与生效内容一致

## 5. 语料与支持清单

- [ ] 5.1 立项探针入库核对：14 份探针语料已随 001 入库，逐条核对库内语料与 `001-foundation/probe-data/results/` 一致；验证：条数与 `fourteen_dialect_summary.json` 一致
- [ ] 5.2 14 种方言各补齐四类语料：原子语法、对抗、深度、真实查询（七种较薄方言的原子语法加写，对抗与深度用例从零写）；验证：每种的四类计数都写进支持清单
- [ ] 5.3 有裁判的九种方言，语料的合法性标注全部换成裁定结果，替换掉人工标注；验证：这九种方言的语料里不再有 `annotated` 标记
- [ ] 5.4 `liannu dialects --json` 导出支持清单；验证：计数与语料一致、重复导出逐字节相同
- [ ] 5.5 文档站的方言矩阵页生成器；验证：手改该页会被校验拦下

## 6. 契约与入口同步

- [ ] 6.1 报告新增 `dialect_evidence` 字段，Rust 类型、JSON Schema、Python 与命令行同步；验证：`dialects` 规格的场景在三个入口都通过
- [ ] 6.2 ADR-0010（证据等级与方言包扩展）、ADR-0011（内置函数登记表与严格模式）、ADR-0012（裁判适配器协议）；验证：每份含状态、日期、决策、理由、备选
- [ ] 6.3 规格增补落地：按 `specs/` 下 engine、dialects、report、cli、python-binding、conformance、policy 七份增补更新主规格（归档时 001 已先归档）；验证：`openspec archive` 不拒绝，归档后的主规格里没有「实验档须显式开启」
