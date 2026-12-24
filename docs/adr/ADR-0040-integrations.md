# ADR-0040 007 集成面：MCP、HTTP 边车与数据库确认

> 本篇按域并入原 ADR-0040~0043 共 4 篇（2026-12-14 合并；原始分篇内容见 git 历史）。
> 状态：已接受　日期：2026-12-13

## ADR-0040 MCP 服务：只检查、不执行

状态：已接受　日期：2026-12-13

## 决策

MCP 服务（liannu-mcp）暴露十一个工具（判定、分析、血缘、画像、解释、规则清单、策略导出等），只检查不执行；标准输入输出传输；用法错误走 isError（不回显 SQL、不含堆栈）；输入超限走正常结果；参数不接受文件路径；HTTP 传输默认只绑定本机。

## 理由

MCP 是 AI 代理的接入面；执行接口会绕过判定关卡（红线 2）。

## 影响

- 初版实现：服务层库函数（liannu-server 的 Service）与 HTTP 边车交付；rmcp 骨架为持续项（依赖版本核实）。

## ADR-0041 HTTP 边车

状态：已接受　日期：2026-12-13

## 决策

liannu-server：axum、/v1 路由（health/ready/check/analyze）、请求体上限、状态码（200/400/404/405/413/429/500）与英文错误体；无状态（无会话/Cookie/缓存）；日志不含请求体；默认只绑定本机；容器形态非 root、根文件系统只读。POST /v1/check 与 liannu check --json 输出逐字节相同（三入口一致性）。

## 理由

AI 代理与网关需要毫秒级 HTTP 调用；无执行接口是安全边界。

## 备选方案

- gRPC：生态窄；- SSE 长连接：无状态要求冲突。

## ADR-0042 持续集成的薄封装

状态：已接受　日期：2026-12-13

## 决策

GitHub Action（组合动作）与 GitLab 流水线模板都是命令行的薄封装：安装二进制、跑审核、上传 SARIF；配置项与命令行参数一一对应。

## 理由

CI 封装不做判定逻辑，升级走二进制版本。

## 影响

- 初版实现：supply-chain 工作流（cargo-deny）；SARIF 上传与 GitLab 模板为持续项。

## ADR-0043 数据库侧确认与摘要核对

状态：已接受　日期：2026-12-13

## 决策

liannu-verify 只认执行计划（plan/1）：摘要核对（SQL 与策略的 BLAKE3 必须与当前策略重算一致）→ 前置语句 → 预编译与绑定参数 → 取数上限 → 后置语句。凭据与 SQL 文本不进日志。连接地址走环境变量。目录拉取只读元数据。

## 理由

摘要核对防止「计划生成后策略被改」；驱动级执行把「判定」与「执行」用两个进程分开（MCP 只检查）。

## 备选方案

- 在边车里直接执行：破坏「只检查」边界。

## ADR-0074 MyBatis mapper 面：归属、骨架化与 `${}` 分类

**状态**：已采纳（2026-12-15，change 014）

## 决策

mapper 面是一个新输入面，不是内核的第十矢：新 crate `liannu-mapper`（依赖 `liannu`）承载
XML 抽取、include 展开、骨架化与内核编排，CLI 增 `liannu mapper` 子命令；内核零改动。
`MapperReport` 等纯数据契约类型放核心库（与 `FormatReport` 同例——`gen_contracts` 是核心库
的 example，反向依赖不成立）。XML 解析用 `roxmltree 0.21.3`（默认特性含 positions，
`allow_dtd: true` 接受 mapper 惯例 DOCTYPE 而绝不取回外部 DTD）：候选中唯一提供属性值
字节段的库，`#![forbid(unsafe_code)]` + 仅 memchr 依赖，wasm32 可编译，2026-12-11 发版
维护活跃。文本位置不信任 roxmltree 的文本节点 range（上游 issue #156：合并文本只覆盖
首段）——元素内部文本由子元素间隙重扫 + 自写实体/CDATA 逐字符解码得出，字节偏移天然精确。

骨架化按 MyBatis 运行时语义的静态保守近似（语义全部经官方文档与源码核实）：
`<if>` 恒纳入、`<choose>` 互斥分支产有界变体（每分支至少出现在一条骨架）、
`<where>/<set>/<trim>` 精确模拟（只剥首个 override 命中、内容空白不出关键字）、
`<foreach>` open/body/sep/body/close 两轮展开（separator 属性文本进骨架）。
顶层 `#{}` 与 `${}` 在骨架中统一化为 `$N` 占位符（探针实测：`?` 在 postgres/redshift
方言不解析，`$N` 全 14 方言可解析）；`${}` 的注入点信号由 `DOLLAR`(block) finding 承载
（原文在 params.token，context 区分 text/bind/wrapper/param_path 四类）。
位置映射用片表（每字符来源 → 压缩成片），内核 finding 的骨架坐标经片表回指源文件字节。
include 期属性替换先于运行时拼接消费 `${}`（MyBatis 装载期语义），未命中的原样保留并归
运行时注入点；展开环自建检测（MyBatis 运行时无保护、直接栈溢出，抽取器不得照搬）。

**新增判定类别的依据**（规格红线：不凭推测扩规则面）：MyBatis 官方文档明确 `${}` 为
字符串替换并警告 SQL 注入；公开注入模式（`order by ${column}`、`like '%${q}%'`、
`in (${})`、动态表名、`<bind>` + `${var}`、foreach `${item}`、MyBatis-Plus
`${ew.sqlSegment}`）为业界与漏洞报告的常客。`${ew.customSqlSegment}`（自带 WHERE）与
`${ew.sqlSegment}`（不带）在 finding 说明中区分语义。

## 理由

MyBatis 是 Java 生态最主流的持久层模板，mapper XML 里的 SQL 是「占位符 + 动态标签 +
拼接」的模板文本，直接喂内核审不了；`${}` 是该生态第一大注入来源。保守骨架（if 全纳入、
choose 变体化）保证「每段 SQL 文本至少被一条骨架覆盖」的安全性质，代价是可能命中运行时
不可达的组合——静态审计的已知代价，报告以语句/骨架结构透明呈现。

## 备选方案

- 骨架化时判 OGNL 条件：需要参数与运行时语义，超出确定性静态审计边界——拒绝。
- `${}` 保留原文进骨架：每条带 `${}` 的语句都落 PARSE_ERROR，PARSE_ERROR 淹没真实信号——拒绝（化为占位符，信号由 DOLLAR finding 承载）。
- quick-xml 流式解析：无属性级位置 API；xot：DOCTYPE 直接报错且依赖重；xml5ever：无位置且宽松解析与 fail-closed 相悖——均拒绝。

**边界裁决（2026-12-22，change 030）**：`DOLLAR` 是静态可见的风险点信号，不是已证明的
攻击者可控数据流——扫描输入只有 mapper XML，看不到 Java 调用点与值来源，故对受支持的
运行时 `${}` 一律保守拦截（码值、级别与报告结构不变），不依据变量名、注释或 SQL 外形
推定白名单安全。context 四类（text/bind/wrapper/param_path）的 finding 文案表达
「来源未验证的潜在注入面」；path 类只声称动态绑定路径选择风险，不称已改变 SQL 语法。
注解 `<script>`、Provider 与 Java DSL 是另外的源码输入面（[MyBatis 动态 SQL 文档](https://mybatis.org/mybatis-3/dynamic-sql.html)），不在 XML 扫描范围；`liannu mapper` 的
`PASS` 仅限本次提交且完成分析的 XML。威胁模型侧独立登记为 TH-13（与 TH-05 策略谓词
构造分立），Mapper 语料回放为机器验证（`cargo test --locked -p liannu-mapper --test
mapper_replay`）。官方依据：`${}` 原样替换不转义且有 SQL 注入警告、`#{}` 生成
`PreparedStatement` 参数、表名列名等结构位置无法用值参数替代，见
[MyBatis Mapper XML 文档](https://mybatis.org/mybatis-3/sqlmap-xml.html)；查询结构与值
分离、不可参数化位置用固定白名单并反对手工转义，见
[OWASP SQL 注入防御速查表](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html)。

## ADR-0076 MCP 服务：rmcp 3.14 采纳与 `liannu mcp` 子命令形态

**状态**：已采纳（2026-12-15，change 016）

## 决策

MCP 骨架的唯一阻塞（官方 Rust SDK）随 rmcp 3.14.0（2026-12-14 上架，MSRV 1.88 < 仓内
1.98.1，Apache-2.0，实现 MCP 2026-07-28 规范）解除。采纳要点：

- **分发形态**：`liannu mcp` 子命令，随 `liannu-cli` crate 分发——`cargo install
  liannu-cli` 一步同时给出 CLI 与 MCP server（crates.io 的 `liannu` 是纯库、无二进制，
  注册表条目装不出服务——发布前核对修正）；注册表条目（`registryType: cargo`、
  identifier: `liannu-cli`、`packageArguments: ["mcp"]`，sysknife 先例同构）。tokio
  （rmcp 无条件依赖）只进 liannu-cli 的依赖树，核心库零 IO 面不变（`cargo tree` 门禁
  断言）。
- **工具实现**：`#[tool_router]` + `#[tool]` 宏 + schemars 派生 inputSchema；结果走
  `CallToolResult::structured`（契约 JSON）+ `content`（英文摘要 + 同一份 JSON 文本）。
  错误二分按规格：用法错误（方言未登记、参数不合法、被限速）→ isError 真的执行错误；
  SQL 超限 → 正常结果（内核 verdict=ERROR、SQL_TOO_LARGE，与 CLI 逐字节一致）。
  策略/目录参数只接受内联 JSON 对象（启动期无登记名字机制），服务绝不按工具参数开文件。
- **并发限速**：tokio Semaphore 默认 32，`try_acquire` 立即拒绝不排队（规格场景）。
- **HTTP 传输**：rmcp `transport-streamable-http-server` + axum 直跑；无会话
  （legacy_session_mode=false——2026-07-28 版协议一律 stateless）；Origin 校验用 rmcp
  内建 allowed_origins（对不上 403、不带 Origin 照常）；默认只绑 127.0.0.1，
  对外必须显式 `--http`。
- **注册表上架**：liannu-cli 的 crate README（`crates/liannu-cli/README.md`，crates.io
  渲染面）含**可见** `mcp-name: io.github.qiyangfan/liannu` 行（crates.io 渲染 README 时
  剥离 HTML 注释——令牌必须可见文本）；`server.json` 入库（description ≤100 字符、
  版本与 crate 同步）；`mcp-publisher` GitHub 设备流认证（个人命名空间
  `io.github.qiyangfan/*` 设备流即可）；已发布版本元数据不可变，发版即新 server.json 版本。

## 理由

MCP 是「AI 代理执行 SQL 之前调用连弩」的最直接产品面。rmcp 3.14 解除阻塞后，stdio 面
一天内可交付 11 工具全量；注册表 cargo 条目是一等支持（约 210 个先例），上架门槛全部
自动校验、无人工审核。tokio 边界用依赖树门禁守住——若未来嫌 CLI 依赖树重，拆
`liannu-mcp` 独立 crate 的路径已核实（rustunnel 先例），注册表写法只差 identifier。

## 备选方案

- 独立 `liannu-mcp` crate：多一份安装文档与发布面；子命令形态一步到位——拒绝（保留为
  将来瘦身路径）。
- 手写 JSON-RPC 分帧：rmcp 已实现 2026-07-28 规范全量（含 SEP-2567 无会话化），自写
  得不到任何规格外收益——拒绝。


## ADR-0078 mapper 面：重复 id 拒绝与 choose 变体预算

状态：已接受　日期：2026-12-16（change 018，全量评审发现收口）

## 决策

评审发现 mapper 面两处与运行时口径的偏差，收口如下：

- **重复 id**：MyBatis 对重复的 `(namespace, id, databaseId)` 语句 id 与 `<sql>` 片段 id
  装载期整仓拒载（StrictMap "already contains value"）。静态面同口径新增 error 级
  `DUPLICATE_ID`，位置指向第二次出现的元素；`databaseId` 不同的同名变体是既有共存
  语义，不报。判定照做不跳过——finding 驱动 verdict，不制造「分析被跳过」的黑洞。
- **变体预算**：choose 变体总数（1 + Σ(分支数−1)）与文件内容线性相关，对抗 XML 可把
  逐变体「物化 + 内核判定」推到无界。新增硬预算 64：超界语句只分析前 64 个变体、出
  error 级 `VARIANT_BUDGET_EXCEEDED` 并记 `analyzed=false`——「没算完就不放行」。

## 理由

两条都是假绿方向（被拒载的配置报 PASS / 算不完的语句没记账），且都是对外契约增项
（新 MapperCode）——在 2.1.0 尚未发布时加入，码表「同主版本新增不改义」红线不破。
预算取 64：真实 mapper 的 choose 组合远低于此（语料 20 案最大为 1），而 64 已把单语句
的最坏算力钉死在常数界。

## 备选方案

- 重复 id 只告警不记 error：与运行时拒载口径不一致，假绿保留——拒绝。
- 变体预算按文件总量计：单语句预算更局部、finding 定位更准，文件总量另由内核
  SQL_TOO_LARGE 兜底——拒绝（两层各守各的界）。

## ADR-0096 HTTP 边车旧路由漂移按既有契约补齐

状态：已接受　日期：2026-12-23

## 决策

实现 `POST /v1/guard`、`/v1/lint`、`/v1/format`、`/v1/lineage`，保持与对应 CLI 操作的规范 JSON 逐字节一致。`liannu lint` CLI 操作一并补齐；guard 主体属性、format 范围与结构化 JSON、lineage 目录输入按既有能力规格补足。HTTP 的策略、目录和主体属性只接受内联 JSON，不打开调用方给出的文件路径。实现规划由 change 040 承载，设置 `skip_specs: true`，不复制或改写已有要求。

## 理由

`http-sidecar` 已明确承诺八个 POST 路由及 CLI parity，036 只是记录漂移并把裁决留出；收窄规格会撤销已承诺接口，补实现是兼容且范围明确的路径。复用现有核心 API、报告类型和确定性序列化可控制维护成本；逐字节回归测试可证明四条入口对同一输入没有语义分叉。输入以 JSON 内联可保持服务无状态且不引入文件访问。

## 备选方案

- 删除四条旧路由要求并缩窄 `http-sidecar`：拒绝，属于撤回已有接口契约。
- 只补 HTTP handler、不补缺失的 lint CLI 与 parity 所需参数：拒绝，无法满足现有一一对应要求。
