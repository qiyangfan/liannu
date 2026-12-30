# 变更日志

## 4.0.0（2026-12-30 发布）

### 破坏性变更

- Rust formatter 的公开 `Newline` 新增 `Auto`，`Doc` 新增 `SoftLineOrEmpty`；穷尽匹配这些枚举的调用方需要更新。`FormatOptions` JSON 中 `Newline::CrLf` 的值从 `cr_lf` 改为 `crlf`。
- `liannu-cli::Cli` / `Command` 现在以单一公开模型覆盖完整命令面。`Command` 新增命令变体与参数字段，直接构造或穷尽匹配的调用方需要更新。
- 移除报告 JSON 的弃用字段 `dialect_tier`（恒 `certified`，002 弃用政策保留期已过；证据等级由 `dialect_evidence` 承载）。SQL 判定与 mapper 报告契约版本升到 3.0.0；穷尽匹配 `Report`/`MapperReport` 字段或按名消费 `dialect_tier` 的调用方需要更新。
- 移除 `RowPredicate::render` 与 `CompareOp::sql`（4.0.0 评审修复）：文本渲染器是零生产调用的双轨实现，其 Decimal/Boolean/Null 内联形态与「值不进 SQL 文本」不变量矛盾；行级谓词的 SQL 形态唯一出口是 AST 注入（值一律走绑定占位符）。构造行级谓词的调用方不受影响。
- 配置文件键面按 009 规格场景重排（change 047）：嵌套 `lint`（`disable`/`thresholds`）与 `format`（八个排版选项）段；平铺 `keyword_case`/`line_width`/`disabled_rules` 与无消费方的 `profile` 键移除；配置解析单点进核心库 `WorkspaceConfig::parse`（YAML/JSON 按文件名，重复键与未登记键一律拒绝）。4.0.0 未发布，配置文件既有用户面为零。
- 计划分析阈值从 Rust `PlanOptions` 移入共享 `PlanInput`（可选 `plan003_ratio_min: Option<u32>`）；MCP 工具入参同步由 `ratio_min` 改为该字段，所有入口与绑定统一从输入信封读取。
- Go 绑定 `Decimal.Coefficient` 改为 `*big.Int`，Java 绑定 `Decimal.coefficient` 改为 `BigInteger`，完整承载契约声明的 128 位系数；Node/WASM 工作负载对象接口遇到无法精确表示的大整数（超出 JavaScript 安全整数）时返回 `input` 错误并提示使用 `workload_text()`，精确文本接口保持原值。

### 新增

- 配置文件补齐 009 归档规格（评审 2026-12-27 E-1 / change 047）：`.liannu.yaml`（规格主形态）与 `.liannu.json` 就近发现、级联合并（标量近者优先、映射逐键合并，工作区根按 `--root`/Git 根/主目录推定且不越过主目录）；`liannu lint` 消费配置方言（旗标 > 首行声明 > 路径规则 > 默认方言，未知方言按用法错误）与 `lint.disable`/`lint.thresholds`；`liannu format` 消费 `format` 段；新子命令 `liannu schema config` 导出 `config.schema.json`（gen_contracts 由类型生成、contracts_sync 守卫，VS Code 扩展 jsonValidation 关联、打包时随 vsix 携带）。
- 新增 MongoDB、Elasticsearch、Redis、Milvus 请求的静态分析入口，四种模型共用证据外壳，并接入 Rust、CLI、Python、Node、WASM、MCP 与 HTTP。
- HTTP 增加 guard、lint、format 与 lineage 路由；guard 支持内联 policy/catalog/principal，lint 支持目录输入与迁移审核，format 支持 UTF-8 字节范围。
- formatter 调整 CTE 内部查询的断行行为：子句使用自适应软换行，紧凑时可同行，空间不足时换行。
- Python 增加带 catalog 的 guard/release 与 advisory 入口。

### 修复

- CLI 与 HTTP 共用 lint 预处理，MySQL `DELIMITER` 与 routine 处理保持一致；HTTP lint 输出与 CLI 对齐。
- Python 外壳与 `model-envelope/1` schema 对齐：接受任意精度整数及数学上为整数的 JSON 数值，拒绝非整数数值；TimeWindow 类型桩限定必需字段与单位值。
- 模型请求与 SQL 语句输入的 CLI 文件/标准输入均在读取阶段有界；Python 与 Rust CLI 共用命令解析结果选择 stdin 行为和限额，模型按 `max_input_bytes`、SQL 语句按引擎 `max_length`（含 `check`/`guard --max-length`），超限输入的判定输出不变。catalog DDL 与 workload 输入不受 SQL 长度门限制。
- Redis 将 `SFLUSH` 与 `TRIMSLOTS` 识别为破坏性命令；MongoDB 接受根级 `$db` wire 元数据，并拒绝超出有符号 64 位范围的 limit。
- HTTP guard 将引擎内部错误映射为 500 且不回显内部详情；Milvus 空 `notes` 保留为必需的空数组字段。
- Policy/Catalog/主体绑定的 JSON 文档拒绝对象级重复键（此前 serde 以 last-wins 静默覆盖，会静默丢前一份规则或绑定）；HTTP 全部 JSON 路由在传输层同样拒绝。`PolicyDoc::from_json` 成为策略 JSON 的统一文本入口，C/JVM/Go 绑定同步。
- 全量评审修复（2026-12-28）：普通子查询建立独立解析作用域，相关引用逐层上查，歧义列引用在列级权限中改为拒绝（消除敏感列漏拦）；工作负载 `i128` 对齐溢出导致阈值无法比较时置缺口标记，结果至少 `BLOCKED`，并修正十进制输入边界；Go/Java 句柄关闭与在途原生调用互斥，消除并发关闭释放后使用；分享链接压缩输入与解压结果均限 2 MiB 并分块读取；CLI 显式 `--root` 高于主目录时配置查找截断在主目录；LSP 实现 `textDocument/completion`、未先 `shutdown` 的 `exit` 返回非零退出码并修正每文档配置继承；mapper include 缺失/循环时语句与文件标记未完整分析，占位符扫描改为线性；C 工作负载接口拒绝空输出指针；Node 包类型入口指向实际生成的 `binding.d.ts`；HTTP OpenAPI 补齐工作负载请求 Schema；契约同步测试覆盖全部生成 Schema；性能回退脚本缺少基线基准时非零退出；`PlanInput.plan003_ratio_min` 贯通 CLI、MCP、HTTP、LSP、C 与各语言绑定，四条带阈值计划语料由全部入口逐字节回放。

## 3.0.2（2026-12-23）

- 全量评审修复批（2026-12-27）：mapper include 展开下按偏移反查索引的骨架物化死循环修复（对抗语料入库）；LSP 策略装载走内核统一入口并预检（坏策略文件不再崩溃服务器、重复键不再静默吞）；C ABI 旧四入口收编统一骨架（错误文案两族合一）；CTE 名比较单源方言感知匹配（`UNION TABLE FOO` 大小写漂移）；release 通道 CTE 星号兜底死赋值删除；Python/CLI 默认限额改取内核单点；五模型入口（HTTP/Node/WASM）统一接内核 `analyze_model`；Invalid 通道改封闭枚举（编译器穷尽映射）；Python 门面外壳校验下沉内核；JS 绑定错误码常量单点；五模型回放测试收敛共享 harness；redis 登记表补三道护栏（有序性/冻结快照锚定/破坏性名单）。

### 新增

- 新增 `Engine.guard_with_catalog`、`Engine.release_with_catalog` 与 `Engine.advisory` Python 入口：行过滤与列规则一并注入 / 无行过滤的列级放行 / advisory/1 只读审核报告，catalog 归一与 detach 均镜像 `interpret` 模式（孔明列级权限与理解面承接）。

### 修复

- **限定列引用（`t.col` 形态）在选择列表的脱敏改写漏改**（孔明列级承接实测暴露）：投影改写此前只命中裸列引用，`SELECT t.email ...` 这类限定列不会替换成脱敏表达式；现在限定列按最后一段标识符同样命中，且脱敏产物输出列名恒保持原列名（引用样式随标识符保留）。

## 3.0.1（2026-12-22）

### 修复

- **Python 门面 `Engine.guard` 成功路径误抛 `BlockedError`**（3.0.0 发布缺陷，孔明接入实测暴露）：018 迁移后执行计划序列化不再含 `status` 字段（`plan/1` 以 `plan_version` 与 `sql`/`params` 承载），门面仍按旧形态 `status == "execute"` 判定，导致任何可执行放行都被当成拒绝抛出——拒绝路径反而正常。CLI / Rust / Node 入口不受影响（共用的 `to_canonical_json` 输出本就正确），仅 Python 门面判据过期。修复后按「解析结果含 `verdict` 即拒绝、否则为执行计划」判定，同时修掉误抛时 `BlockedError` 消息呈现 `None:` 的问题。门禁缺口定性：`python/tests` 原无 guard 用例，补 `test_guard.py`（成功计划 / BLOCKED / PARSE_ERROR 三路径 + 契约版本导出）。

## 3.0.0（2026-12-22 发布；2026-12-16 起实施）

### 格式化器注释保真加固（2026-12-21 增量评审轮）

- **注释保真机制对抗加固**（增量评审揪出四缺陷，全部 CLI 实证复现后修复）：
  ① 无空白紧跟形态 `SELECT/*!x*/`——重切令牌的伪 span 覆盖定界字节、缺口判定
  不触发，注释被静默丢弃；② 纯版本号 `/*!50110 */` 被分词器整体吞成空白令牌，
  三个通道全盲，且区域起点缺口（分号与首令牌之间）无人检查；③ `exec_comment_start`
  回溯无下界，`/*!` 落在前一语句字符串字面量内时劫持下一语句切片起点；④ 回扫
  逐字节回退在多字节字符内部切片 panic（`SELECT '中文'; …` exit 101，wasm 侧为
  trap）——fail-closed 红线破口。修复：新增 `region_begin` 区域起点定界（区域内
  最早 `/*!` 头收编 + 回溯未闭合残段）、`bearing_slice` 字面判定（切片区域含
  `/*!` 语法标记即原样返回，完备覆盖全部重切形态；误伤面=字符串含 `/*!` 子串，
  落在保真安全侧）、`exec_comment_start` 加 `floor` 下界（不越上一语句区域）与
  字符边界对齐（`align_back`）。五形态补对抗钉（含双 `/*!` 单语句——收编最早头
  时原 rfind 会丢首条，评审修复中途揪出的第五缺陷）。
- **冗余防线删除（认证对账甄别）**：加固后复认证暴露 14 条漏抓，逐簇推演定性
  ——令牌缺口判定（prev_end 机制）与起点空白回退循环被 `bearing_slice` 字面
  判定 + `rfind`/`find` 收编**完备替代**（缺口判定的触发集合恰为重切形态，
  与字面判定重合），按死代码即删；`exec_comment_start` 的窗口闭合判定
  （`p+3`）与步进回退在收编最早头后结构不可达/恒等价，登记 B 类；`align_back`
  的 `-=→+=` 在可达形态等价，登记 B。
- **规格随动**：「带版本号的可执行注释」场景 THEN 改为逐字节原样返回（注释
  保真优先于版式重排——可执行注释语句整段 passthrough）；formatter-cli 的
  「占位符声明」Requirement 同轮删除（`--placeholder` flag 实现零命中、交叉
  引用悬空）；「拿不准就原样返回」枚举补「选项非法」。

### 格式化器修复 + 写目标补收（2026-12-21 裁决轮）

- **词流门禁空白槽位修复**（行为发现 5a）：门禁的位置比较曾把纯空白
  （空格/换行/制表）映射成空串后**保留槽位**，违反规格「忽略空白、注释的位置」
  SHALL（formatter/spec.md 词流保真）——紧排输入 `a=1` 与译文 `a = 1` 的空白
  槽位数差被误判为词流变动，UPDATE/多 CTE/规格紧排场景恒误拦（原样返回）。
  现真过滤纯空白；注释（分词器的 Whitespace 子类型）保留为门禁令牌以兑现
  「注释一条不丢」。引号规范化轴同步修单射（MSSQL 方括号闭侧取 `]`，不再
  产出 `[x[` 撞裸词）。
- **译文臂缺陷修复**（行为发现 5b，同一缺陷的第二个根因）：DELETE 双 FROM/
  多目标丢臂/USING 丢弃、JOIN 只渲染关系丢 JOIN/ON、CTE 别名裸值丢引号、
  WITH 体缺分隔空格——修复后紧排与小写输入照常格式化（9 个「恒 passthrough」
  钉死测试翻转为格式化字节钉）。
- **注释保真三重盲区修复**（行为发现 6，认证对账中新发现）：语句前的先导注释
  不在任何切片、末尾分号后的尾注没有可依附语句、可执行注释（`/*! … */`）被
  分词器重切为内容令牌后前缀字节不在任何令牌 span 内且门禁失明（分词同切，
  内容恰好与译文对齐，如 `/*! 1 */` → `SELECT 1`）——「注释一条不丢」SHALL
  （多重集语义）三处失守。修复：切片起点扩到先导注释（门禁见注释令牌即原样
  返回）、尾注由信封兜底追加、重切残迹由令牌间非空白字节缺口判定强制原样
  返回。行首注释/语句间注释/尾注/纯注释输入/重切五形态逐字节钉死。
- **写目标补收（owner 裁决轮拍板「该收」）**：`COPY … FROM`（Postgres 数据
  装载，写目标在 `source.table_name`）与 Snowflake `COPY INTO 表`（装载，
  `kind=Table`）进 `write_tables`；`COPY … TO`（导出=读）与
  `COPY INTO @stage`（卸载到阶段，非表对象）按方向/对象口径不收。判定防火墙
  本就 fail-closed 拒绝 COPY（BLOCKED_ROOT），此修复收敛的是画像写集合的
  指标承诺面，非安全缺口。
- 变异认证对账勘误：format/mod.rs 幸存登记 3 条为假账——同坐标双变异
  （`+→-` 与 `+→*`）混账 + cargo-mutants flaky 重试「running 0 tests」把真杀
  降级 MISSED。实况：exec_comment_start 两处 `+→-` 为真杀（基线日志实证），
  两处 `+→*` 补确定性对抗用例击杀（回溯起点劫持/已闭合窗口错位）。终版认证
  数字见 docs/mutation-baseline.md。
- **休眠规格承诺处置（owner 委托裁决=删除）**：formatter 主规格删除两条
  「承诺了但实现零行」的 SHALL——「改动区间以语句为单位」（区间数据结构
  不存在；消费者零：LSP 整段替换已工作、CLI 整段写回）与「模板占位符不被
  排坏」（占位符声明输入面不存在；MyBatis `${}` 走 mapper 独立通道）；
  「拿不准就原样返回」的枚举同步收敛占位符两项并补「选项非法」
  （PassthroughReason::InvalidOptions 此前在规格枚举无着落）。姊妹规格
  formatter-cli 的「占位符声明」Requirement（承诺 `--placeholder` flag）
  同轮删除——CLI 实现零命中、交叉引用「见 formatter 规格」随主规格删除
  悬空（增量评审轮甄别）。排版引擎删除 `Doc::LineSuffix` 死变体（行尾注释
  重排原语，生产从不构造——注释保真已由整句原样返回机制承载）；「行尾注释
  跟在原行」场景不受影响（由原样返回兑现）。未来需要时按 OpenSpec 流程
  重新立项。

### 画像与写集合落位 + guard 空计划 fail-open 修复（2026-12-21 评审轮）

- **`window_functions` 指标落位**（行为发现 1）：评分公式与 profile/1 契约承诺的
  窗口函数计数此前恒 0（死字段），现按 OVER 子句计数（内联与命名窗口同口径）。
  guard 复杂度预算随之对窗口密集语句变严——按旧恒 0 口径调参的存量策略需复查。
- **写集合落位**（行为发现 2/3）：平铺 `DELETE FROM t`（目标在 delete.from）、
  MySQL `DELETE t1,t2 FROM src` 与 `DELETE FROM t1,t2 USING c` 逗号多目标、
  多表 UPDATE 的 JOIN 链、DDL（CREATE TABLE / DROP 表类对象 / ALTER TABLE /
  MERGE INTO / TRUNCATE 多目标）全部进 `write_tables`；DROP 仅收表类对象
  （TABLE / FOREIGN TABLE），SCHEMA / VIEW / INDEX 等非表对象不收。
- **guard 空注入计划 fail-open 修复**：行规则与列规则并存、查询只触及「有列
  规则无行规则」的表且不带过滤时，空注入计划分支曾直接返回原文——脱敏静默
  失效而 `masked_columns` 元数据仍承诺 >0。修复后产物恒取列改写副本。
- **row_scope 写语句 WHERE 并入**：UPDATE/DELETE 目标站点的 Where 动作计划项
  此前被静默丢弃（现行判定防火墙下不可达的潜伏面，IsNull 类零占位符谓词
  自检拦不住）；现并入语句 WHERE。
- **评审杂项**：criterion 移入 `[dev-dependencies]`（此前落在 `[dependencies]`
  会进运行时依赖树，与自述注释相反）；回退门禁脚本 candidate 侧空数据判错；
  `TableRef` 恢复 lib.rs 门面再导出（Report 字段类型须可命名）。

### 006 收口：列级权限与执行限额（新增判定码，guard 通道）

- **列级权限落地**（column-permissions 规格）：策略新增 `column_rules`
  （按目录标签 / 列名通配 / 表+列名选列；拒绝 / 脱敏 / 不返回三种动作）与
  `max_complexity` / `max_in_values` 限额。脱敏表达式按方言形态生成
  （本批登记 PostgreSQL 与 MySQL，形态函数逐一登记为纯粹；其余方言
  fail-closed 拒绝，随 002 全量登记表补齐）。
- **新增判定码**：`COLUMN_DENIED`（拦截）、`LIMIT_NOT_ENFORCED`（拦截）、
  `CATALOG_REQUIRED`（错误级）——码表 12→15，见 docs/contract.md。
- **Rust API**：`Engine::guard` 新增 `guard_with_catalog`（目录为第二个输入；
  策略含列级规则而未给目录即 CATALOG_REQUIRED，fail-closed）；旧 `guard`
  签名不变。CLI `guard` 子命令新增 `--catalog`。
- **`SCOPE_NOT_APPLIED` 新原因 `MAIN_TABLE_NOT_FOUND`**：语句连任何表引用都
  没有、行级过滤定位不到主表（原 DERIVED_TABLE 口径保留给「有 FROM 但不可归属」）。
- **列级放行通道**：`Engine::release_with_catalog`（无行级过滤的放行——列级权限、
  脱敏与星号展开照常生效，不做谓词注入，CTE 等主表形态可用）；CLI `guard` 的
  `--filter` 改为可选（省略即列级放行）。
- **脱敏形态全量登记**：13 种方言的可用形态（redshift 种子登记表无可用纯粹函数，
  全模板 fail-closed）；静态测试断言每个形态的函数在其方言登记为纯粹。
- **画像连接边修复（003-5.4）**：joins 指标与连接图从模型 `QueryNode.joins`
  落位（此前恒为空）；复杂度评分的 joins 分项随之生效。
- **语料冻结证明**：既有冻结语料（1979 主案 + plans 31 + autofix 8 + workload 10）
  逐字节不变；列级权限规格场景以 `tests/column_permissions.rs` 逐场景回放
  （19 条：拒绝×3、目录强制×2、判定入口隔离、脱敏×3、严格模式、不返回×2、
  限额×3、主表缺失、纯度保险、列级放行×2）。

### 023：标识符匹配语义方言化（破坏性 Rust API）

- **方言包新事实 `identifier_matching`**：表类（含 CTE 与别名）与列类两个
  `MatchMode`（未引号轴 fold_lower / fold_upper / exact；引号轴 fold / exact），
  14 方言逐条登记官方证据（ADR-0088；023 变更 research.md）。
- **三调用点统一**：名称解析、目录表匹配、画像 CTE 判定共用 resolve 的共享匹配
  函数 `identifier_matches`（ASCII 折叠）；CTE 与别名使用方言事实，目录对象查找再合并
  `case_sensitive` 策略（fail-closed）。消除「带引号定义 + 大小写不同引用」上血缘与
  画像的自相矛盾。
- **Rust API 破坏**：`catalog::find_table` 签名增加引用侧引号标记与匹配模式
  （`find_table(schema: Option<(&str, bool)>, table: (&str, bool), mode: MatchMode)`）；
  迁移表与结论变化清单见 `docs/versioning.md` 023 节。
- **结论变化**（集中在「带引号 × 大小写不同」组合，另含两处同向收紧：带引号列定义
  按引号轴精确、schema 限定段同口径）：SQLite 族带引号 CTE 引用从漏匹配变匹配；
  PG/Oracle/Snowflake/ClickHouse/BigQuery 表类带引号引用从误匹配变精确不命中
  （如实给出「表不在目录里」）；JSON 契约结构不变。
- **目录 canonical 与性能审核补口**：`build_from_ddl` 按方言把未引号 DDL 名落成
  数据库 canonical 名；目录校验/合并按方言身份键执行。PERF 目录相关规则的表/列/
  索引证明改用同一共享匹配，不再用私有折叠覆盖语义解析已判「列不存在」的输入。
- **语料**：新增 `corpus/identifiers/` 43 案对抗矩阵（14 方言 ≥2 案），十契约入口
  逐字节回放一致；既有冻结语料（1979 主案、plans 31、autofix 8、workload 10）
  逐字节不变——变化组合零踩踏的机器证明。

### 019：JVM / Go 绑定（十入口闭环）与 C 面加式扩展

- **`liannu-java`（JVM/FFM）**：JDK 22+（无预览特性）、AutoCloseable 句柄、
  七个操作（check/guard/format/analyze/interpret/lineage/explain）、异常层级
  对齐 C 错误码、虚拟线程并发逐字节一致（ADR-0084）。
- **`liannu-go`（cgo）**：Go 1.24+、`Result[T].Raw()` 原文口径、显式 Close +
  `runtime.AddCleanup` 兜底、`*Error` 错误码对齐（ADR-0085）。
- 两入口回放同一份语料：`corpus/` 1979 案（含策略与限额）与计划语料跨入口
  27 案，输出与冻结期望逐字节一致；CI 工作流 `jvm-go-bindings`（linux+macOS，
  JDK 22/25 矩阵；Windows cgo 矩阵后补不阻塞）。
- C 接口加式扩展：策略/目录/限额句柄与带句柄操作变体，`liannu_abi_version`
  保持 2；c-abi 规格对账到真实接口面（ADR-0083）。
- 类型声明生成器 `gen_java_types`/`gen_go_types` 入库，同步守卫逐字节。
- Go 4.0.0 模块路径按 Go 主版本规则更新为
  `github.com/qiyangfan/liannu/go/v4`；升级 Go 绑定的调用方需同步修改 import 路径。

### 019：工作负载分析（workload-analysis/1）

- 新增纯计算零 IO 内核操作 `liannu::workload`：分析调用方导入的执行样本与
  聚合观测（指标 envelope：语义 ID + 精确十进制 + 单位 + 统计函数 +
  temporality），**无默认阈值**——发现只由调用方策略显式定义（ADR-0086）。
- 推导统计（observed_input）：完整导入样本组推导 count/sum/min/max/mean，
  不推导 percentile，mean 不可精确表示时省略；样本与聚合不隐式相加。
- 关联证据 `related_evidence`：外部声明（advisory / profile /
  query-plan-analysis 引用 + association_kind）并列保留，不验证、不派生发现。
- 宿主采集开关默认关闭：核心不连接数据库；CLI `workload --collect` 无已配置
  适配器即稳定配置错误，环境变量不隐式启用。
- 接口面：CLI `workload` 子命令（退出码 0/1/2）、MCP 工具 12 → 13
  （`workload_analyze`）、HTTP `/v1/workload`、C `liannu_workload` 与
  JVM/Go/Py/Node/WASM 绑定。冻结语料 `corpus/workload/` 10 案十入口逐字节
  回放一致；输入超限（记录数/载荷）整批拒绝不截断。

### 021：autofix 自动修正

- 新增 `liannu fix` 与内核 `apply_fixes`（纯函数零 IO）：可修正规则把修法
  表达为原文字节区间 + 替换文本（`Advisory.fix`，advisory/1 加式字段）。
  默认只应用安全修法（STY.013 `COUNT(1)`→`COUNT(*)`）；不安全修法
  （SEM.005 丢弃越选排序项）只在报告出现并需 `--unsafe-fixes` 显式开启；
  应用后复检回滚、重叠整组放弃、幂等（ADR-0082）。冻结语料
  `corpus/autofix/` 8 案回放逐字节一致。

### 021 边界收口：修法草稿扫描不越过解析门

- **解析门拒绝的文档不再全文 tokenize**：修法草稿扫描（021 引入，纯增益步骤）
  此前对任何输入都分词——超过长度门（64 KiB）的大文档在 LSP 会话里逐编辑
  全文分词，交错的大块分配让 macOS malloc Large 区逐迭代铺新区域，200 次
  连续修改后 RSS 饱和在 ~400× 文档大小（009 退出条件② 19.22×，专项调研
  勘误回归归属：0bd80ea/021 引入，非 024）。现在门拒绝文档跳过草稿扫描，
  内容扫描照常（规格「解析失败时内容扫描照常」不受影响）；冻结语料
  逐字节不变。bench_session 复测：RSS 比 1.43 PASS，open/change 延迟
  提速 ~4-6×。回归测试见 tests/advisory.rs。

### 010 保障批次：名字折叠与 CTE 可见性修复

- **名字折叠改 ASCII 口径（KP-05）**：`allow_key`、名字解析（name_key/CTE 匹配）、
  策略清单成员侧、adapt/profile 的 CTE 判定统一改为 ASCII 折叠——Unicode 折叠会让
  İ(U+0130，展开两字符)、开尔文 K(U+212A，折成 k) 与 ASCII 名撞键误匹配。Kani 形式化
  证明同步收敛为纯函数切口（2026-12-17 owner 拍板，口径见 formal-verification 规格）。
- **CTE 可见性引号感知**：CTE 定义/引用携带引号形态，按目录大小写策略匹配——目录区分
  大小写时全精确（ClickHouse/MySQL 实测语义），否则未引号折叠、引号原文（PostgreSQL
  实测语义）；此前「一律折叠不看引号方言」会错误解析 CTE 遮蔽。

### 018：查询计划审计（破坏性 API 迁移）

- **`explain` → `interpret`**：旧语义解释报告（契约 `explain/1`）整体迁移为
  `interpret`（契约 `interpretation/1`）；`explain` 让位给查询计划分析（契约
  `query-plan-analysis/1`）。旧语义名称不留兼容别名（迁移表见 `docs/versioning.md`；
  ADR-0081）。
- 新增查询计划分析：调用方提供计划载荷（信封 dialect/format_id/product_version/
  source_kind/payload），14 种登记方言各至少一种官方格式轮廓（静态注册、版本门控），
  发现编号 `PLAN.001`–`.005`（ADR-0080）。计划发现不进 `advisories`、不改变
  `report.verdict`；BLOCKED 状态表示需复核，不是安全拦截。
- 接口面：CLI `interpret`/`explain` 子命令；MCP 工具 11 → 12（`interpret_sql`、
  `explain_plan`）；HTTP `/v1/interpret`、`/v1/explain`；C ABI 2（`liannu_interpret`、
  `liannu_explain`、`liannu_abi_version`；cbindgen 生成头文件入库）；LSP 显式
  `liannu/explainPlan`；VS Code 五命令（解释 SQL / 分析查询计划 / 查看血缘 / 检查
  文件 / 切换方言 + 复制血缘源码兜底）；演练场计划面板（载荷不进分享链接）。
- 计划语料：`corpus/plans/` 冻结 31 份样例（含 14 方言全覆盖与 ERROR/混格式对照），
  Rust/CLI/Python/Node/WASM 回放逐字节一致。

### 017：性能风险审核（破坏性 Rust API 批次）

#### Rust API：主版本（破坏性）

新增公开结构体字段使外部调用方的结构体字面量构造不再编译（Cargo SemVer 口径），核心库
与全部 Rust 包按 `3.0.0` 主版本发布。迁移说明：

- `advisory::RuleMetadata` 新增 `requires_column_completeness`、`requires_index_completeness`
  两个依赖标记（列完整 / 索引完整）。
- `advisory::Advisory` 新增 `location: Option<Span>`（可信源码范围；取不到时省略）。
- `advisory::AdvisoryOptions` 新增 `perf_thresholds: BTreeMap<PerfThreshold, usize>`
  （性能阈值覆盖；枚举键序列化名即 PERF 编号）。
- `catalog::Table` 新增 `indexes: Vec<IndexDefinition>` 与 `indexes_complete: bool`
  （索引元数据；缺省不完整）。
- 构造上述类型的调用方补 `..Default::default()`（AdvisoryOptions）或补显式字段值。
- 约束升级：`AdvisoryOptions::perf_thresholds` 的值类型为 `usize`（负数在反序列化即拒）。

### JSON 契约：兼容演进（各契约主版本不变）

JSON 与 Rust API 版本相互独立（版本政策见 `docs/versioning.md`）：

- 审核契约 `advisory/1`：新增可选字段 `location` 与可选阈值表，主版本不变；旧 JSON 可读。
- 目录契约：新增可选字段 `indexes` / `indexes_complete` / 索引定义，主版本不变；
  旧目录 JSON 缺省按索引信息不完整处理；目录摘要会因索引数据改变。
- 规则清单：总内置规则 216 → 217 条；PERF 输出编号 39 个（`.007` 空出），CNT 输出
  编号 14 个（`.010`/`.014` 随合并空出）。`v2.0.0` 已发布的 PERF.001–.004 与
  CNT.001–.004 含义不变；004 规划清单里冲突的旧编号迁移到 PERF.039/.040、CNT.015/.016，
  交叉映射见 `docs/rules.md` 第 9 节。
- 判定报告（report）、策略（policy）契约结构不变；审核结果只进 `advisories`，
  不改变 `report.verdict` 与 `report.findings`。

### 新能力

- 性能包 39 个静态风险规则（PERF.001–.006、.008–.040）：结构线索可定位（params 带观测值
  与阈值）、可解释；不连接数据库、不执行 SQL、不读执行计划，不输出「慢/不慢」结论。
- 目录索引元数据（索引名、唯一性、方法、key parts、前缀长度）与完整性标记；分片合并
  完整性取逻辑 AND。
- 审核 skipping 契约：依赖列完整 / 索引完整的规则（PERF.008/.016/.018/.023/.031/.033）
  在输入不完整时逐条进 `skipped_rules`（原因 `columns_complete` / `indexes_complete`）。
- 审核语料（`corpus/advisory/`）与 Rust / Node / WASM / Python 全入口回放。

### 兼容基线记录

- `v2.0.0` 运行时 PERF.001（SELECT 星号）、PERF.002（无行数上限）的触发实现从全文子串
  改为按查询块结构判定；编号含义不变（查询块无行数上限 / 投影含星号），词面干扰
  （注释、字符串里的 `limit` / `select *`）不再误判。
- 注册表此前只登记 30 条元数据，本版本补齐到 217 条；未实现的包（DDL/MIG/STY/ANA）
  只登记元数据，检查实现随各自域的后续变更交付。
