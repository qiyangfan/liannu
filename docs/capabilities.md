# 连弩（liannu）能力与特性总览——接入评估材料

> 本文面向评估「是否接入连弩」的下游项目（孔明 / 墨斗），从能力、接入面、保证、
> 质量证据四个维度给出决策所需事实；不写实现细节。深入阅读见文末链接。
> 版本基准：最新发布版为 **liannu 3.0.2**（2026-12-23）；当前工作树版本为 **4.0.0**，尚未发布。本文同时描述当前工作树中的 031–046 变更；这些变更尚未发布。

## 一句话定位

连弩是静态数据访问安全与分析引擎：SQL 在到达数据库**之前**给出确定性判定，MongoDB、Elasticsearch、Redis、Milvus 与 Memcached 请求也可按各自模型契约作静态分析；统一输出放行（PASS）/ 拦截（BLOCKED）/ 需人工复核（ERROR），并提供查询理解、血缘画像、行级过滤改写、列级权限与脱敏、格式化、自动修正与规范审核。

## 能力总览

| 能力域 | 能力 | 说明 | 对外面 | JSON 契约 |
| --- | --- | --- | --- | --- |
| 判定 | `check` 只读判定 | 默认只放行真正的只读语句；藏在 CTE、派生表、子查询深处的写一律拦截 | CLI / 全部绑定 / MCP / HTTP | report/3.0.0 |
| 放行 | `guard` 行级放行 | 判定通过后注入行级过滤谓词（行数上限、超时、只读账号、按站点过滤），产出可执行 SQL 与注入计划 | CLI / 绑定 / HTTP | plan/1 |
| 放行 | 列级权限与限额 | 策略 `column_rules`：列级拒绝（`COLUMN_DENIED`）、执行限额（`LIMIT_NOT_ENFORCED`）、缺目录 fail-closed（`CATALOG_REQUIRED`）；无行级过滤的放行走 `release` 通道 | CLI `guard --catalog` / Rust API | report/3.0.0 |
| 放行 | 脱敏 | 13 种方言的可用脱敏形态登记，星号展开 | CLI / 绑定 | report/3.0.0 |
| 理解 | `interpret` / `analyze` | 语句级语义解释；统一分析信封（判定 + 血缘 + 画像一次拿全） | CLI / 绑定 | interpretation/1 |
| 理解 | `lineage` 血缘 | 表↔列引用图 | CLI / 绑定 | lineage/1 |
| 理解 | `profile` 画像 | 读写分类、写集合（含 Postgres `COPY … FROM` / Snowflake `COPY INTO`）、窗口函数、连接图 | CLI / 绑定 | profile/1 |
| 理解 | `workload` 负载分析 | 整批 SQL 的工作负载画像（`workload-analysis/1`；宿主采集默认关） | CLI / 十入口 | workload-analysis/1 |
| 治理 | `policy` 策略 | 判定与放行的声明式策略（行级/列级/限额/内容扫描），JSON Schema 门禁 | CLI / 绑定 | policy/2.0.0 |
| 治理 | `catalog` 目录 | 由 DDL 构建表/列/索引目录（按方言 canonical 化），列级权限与语义校验的输入 | CLI / 绑定 | — |
| 治理 | `rules` 规则清单 | **217 条**规范审核规则的权威清单（`liannu rules --json` 逐条一致），严重/警告/提示三档，部分可自动修正 | CLI / 绑定 | rules/1 |
| 审核 | `advisory` | 逐语句规范化审核结果（七类规则包之上的统一信封，级别三档；审核项永不改变安全判定结论） | 绑定 | advisory/1 |
| 生成 | `format` 格式化 | 文档式排版；MySQL 可执行注释 `/*! … */` 全形态逐字节保真；悬空分号 fail-closed 回原文 | CLI / 绑定 / LSP | format/1 |
| 生成 | `fix` 自动修正 | 可自动修正规则的补丁应用（autofix） | CLI / 绑定 | — |
| 生成 | `mapper` | MyBatis mapper XML 静态抽取：语句 → 骨架 → 逐骨架过内核 | CLI / 绑定 | — |
| 模型分析 | MongoDB / Elasticsearch / Redis / Milvus / Memcached | 按模型与显式产品、版本声明分析请求结构，统一由证据外壳承载 | Rust API / CLI / Python / Node / WASM / MCP / HTTP | model-envelope/1 + 五模型 input/analysis schema |
| 计划 | `explain` | 调用方提供的执行计划分析（`query-plan-analysis/1`，独立证据通道） | CLI / 绑定 | query-plan-analysis/1 |
| 生态 | MCP 服务 | `liannu mcp`（stdio），官方注册表上架 | MCP 客户端 | report/3.0.0 |
| 生态 | LSP | 语言服务器（wasm32 可编译的纯协议核）+ VS Code 宿主 | 编辑器 | — |

判定码表 **15** 个（`FORBIDDEN_FUNC`、`MULTI_STATEMENT`、`COLUMN_DENIED` …）；
已发布版本的码表与规则编号不改义，废弃保留两个次版本。

## 方言支持

14 种方言：**PostgreSQL、MySQL 为认证档**（证据等级 A，行为受契约
约束，默认清单逐条对照官方文档核实；语料按官方裁判逐条裁定）；SQLite、DuckDB、
ClickHouse、SQL Server、Hive、Spark、BigQuery、Oracle、Snowflake、Redshift、
Databricks、Teradata 为登记档，按证据等级给出支持承诺。
标识符匹配（带引号 × 大小写折叠）按方言官方行为逐方言定义（023）。

## 十个接入面

| 面 | 获取方式 | 适用场景 |
| --- | --- | --- |
| Rust API | `cargo add liannu`（MSRV 1.98.1） | Rust 服务进程内 |
| CLI | `cargo install liannu-cli`；或 GitHub Release 下载平台 tarball | 子进程调用、CI 接入、脚本 |
| Python | `uv pip install liannu`（abi3，Python ≥3.9，零运行时依赖；同时提供 `liannu` 命令行入口） | Python 服务进程内或本地 CLI |
| Node | `npm i @qiuyefei/liannu`（主包 + 五平台可选依赖自动选择） | Node 服务进程内 |
| WASM | `npm i @qiuyefei/liannu-wasm`（纯 wasm 面，浏览器/边缘可跑；接口与 Node 面一致） | 浏览器、无原生二进制环境 |
| JVM | `liannu-java`（FFM，需 JDK 22+，官方支持 LTS 25；无预览特性；源码构建） | Java 服务进程内 |
| Go | `liannu-go`（cgo，Go ≥1.24；源码构建） | Go 服务进程内 |
| C ABI | `liannu-c`（ABI 版本 2，cbindgen 头文件；加式扩展不升 ABI） | 任意有 C FFI 的运行时 |
| MCP | `liannu mcp`；注册表 identifier `io.github.qiyangfan/liannu` | Agent / 工具编排 |
| HTTP | `liannu-server` 边车（`/v1/*` 判定与计划面） | 多语言团队共享一个门禁实例 |

源码工作树（未发布，change 040/044）SQL 与模型 HTTP 路由：五模型各有 `POST /v1/<model>`、`GET /v1/openapi.json` 由共享登记表驱动；并发超限返回 429（`RATE_LIMITED`，默认并发 32，与 MCP 面同语义）。SQL 路由清单：`POST /v1/guard`（内联 policy/catalog/principal）、`POST /v1/lint`（`profile`）、`POST /v1/format`（UTF-8 字节范围可选）和
`POST /v1/lineage`（内联 catalog）。四条路由只接受 JSON 输入；完成分析返回 200 与规范
JSON（包括 BLOCKED/ERROR 报告），请求形状或范围无效返回 400，请求体超过 1 MiB 返回 413。

CLI 审核命令：`liannu lint [PATH...] [--dialect <方言>] [--fail-on error|warning|hint]`
（默认 warning）`[--profile migration] [--catalog <文件>] [--json]`。没有文件时读取标准输入；
方言也可由首行 `-- liannu:dialect=<方言>` 声明。审核只读文件，多个路径按字典序输出。

JVM / Go / WASM / Node / Python / C 等入口对同一份冻结语料（主案 1,979 + 执行计划
31 + autofix 8 + 负载 10 + 标识符对抗 43）输出**逐字节一致**——换面不换结论。

## 物理保证（内核性质）

- **纯计算零 IO**：核心库依赖树不含 tokio、数据库驱动、网络库（机器门禁强制）；
  所有副作用留在宿主面。
- **`#![forbid(unsafe_code)]`**：`unsafe` 仅允许出现在 C 接口 crate 且逐处写明不变量。
- **确定性**：序列化字段取结构体声明顺序、映射一律 `BTreeMap`、数值只用整数、
  不带时间与路径——同一输入在任何入口得到同一份字节。
- **fail-closed**：凡「漏了就放行」的位置穷尽匹配交编译器、或通配分支拒绝、
  或配对抗用例；判定方向永远倒向安全一侧。
- **契约独立语义化版本**：JSON 契约（report/policy 2.0.0 等）与 Rust 包版本（当前工作树为 4.0.0）
  独立演进；新增可选字段/码/规则/方言=次版本，删除字段/改码含义/收紧已发布方言
  默认行为=主版本。Rust API 破坏随主版本（3.0.0 的迁移表见 versioning.md）。
- **最低支持**：Rust 1.98.1（CI 固定跑最低版本检查）；Python 3.9+；JDK 22+（FFM 平台硬下限，官方支持只认 LTS 25，17/21 不支持）；Go 1.24+。

## 质量证据

- 行覆盖率 **87.07%**（红线 71 只升不降）；`cargo clippy -D warnings`、`cargo deny`、
  wasm32-unknown-unknown 编译门禁全绿。
- 变异测试：全仓战役 **3,363 变体，杀伤 98%+**（漏抓逐簇推演定性与补钉）。
- 模糊测试：五个目标 **268,273 次**零崩溃零产物（含「格式化保真」性质反证目标）。
- 跨方言一致性：**1,979 条主案语料**可离线复现；九种方言按官方裁判逐条裁定。
- 规格驱动：openspec 主规格与活跃变更 95 项 strict 校验通过；规则清单、契约 JSON Schema
  由类型生成，手改会被同步守卫拦下。
- 在线试用（零安装）：演练场 <https://qiyangfan.github.io/liannu/>。

## 三分钟上手

```sh
# CLI（crates.io）
cargo install liannu-cli
liannu check --dialect postgres "SELECT pg_sleep(10)"
#   → BLOCKED (FORBIDDEN_FUNC)

liannu check --dialect mysql --format json <<'SQL'
SELECT * FROM orders WHERE id = 1
SQL
#   → 判定报告 JSON：contract_version="3.0.0"、verdict、findings、tables、dialect_evidence…

# Python（PyPI；进程内）
uv pip install liannu
python -c "
from liannu import Engine, Policy
e = Engine('postgres')
print(e.check('SELECT pg_sleep(10)', Policy(None, dialect='postgres'))['verdict'])"
#   → BLOCKED（FORBIDDEN_FUNC 判定码；Python/Node/CLI 同一冻结语料逐字节一致）

# Node（npm；平台包自动选择）
npm i @qiuyefei/liannu
node -e "import('@qiuyefei/liannu').then(({Engine,Policy})=>{
  console.log(new Engine('postgres').check_text('SELECT pg_sleep(10)', new Policy(null,'postgres')))})"
```

## 面向孔明的接入评估

孔明现状：仓内自研第 1 代引擎（`packages/liannu` 0.2.0，PG 方言，sqlglot 对拍，
maturin 原生扩展），接口形态 `(passed, reason)`。连弩即由该引擎独立化重构而来，
第 1 代 → 2.x 的结论三态迁移表在 `docs/versioning.md`（passed=true 且 reason 空 →
PASS；reason 以 BLOCKED/EMPTY 开头 → BLOCKED；PARSE_ERROR/DEPTH_EXCEEDED → ERROR）。

连弩 3.0.0 相对第 1 代的增量：**14 方言**（孔明仅 PG）、**217 条规则 + 判定码表**、
**行级放行与列级权限/脱敏**（第 1 代无）、**确定性契约与十入口逐字节一致**、
**变异/模糊/语料三重证据**。可评估的接入路径：

1. **旁路预检（最低成本）**：不动现有引擎，把连弩 CLI/Python 包作为防火墙前的
   第二道独立判定或规则审核源（`liannu check` / advisory），两结论不一致即人工复核。
2. **进程内替换核心（中等成本）**：以 `liannu` Python 包替换 `packages/liannu`
   的原生扩展（同构建链路 maturin；结论迁移按上表逐处映射；PG 行为差异以
   冻结语料对拍后收口）。
3. **混合（按方言分流）**：PG 继续走现有引擎，非 PG 方言的判定/审核交给连弩
   （方言差距是第 1 代引擎最大的能力缺口）。

## 面向墨斗的接入评估

墨斗现状：`optimize preflight` 通过 `--liannu-bin` 调 CLI `check --dialect mysql
--format json` 做只读候选预检（BLOCKED/ERROR/不可用均 fail-closed 退出码 2）。
**现有集成升级注意**：JSON 契约 `contract_version` 随 4.0.0 升到 3.0.0（移除弃用字段 `dialect_tier`）
（与 crate 版本 3.0.0 独立）、必需字段全在位、mysql certified/A 未变、verdict 三值
枚举未变；新增字段（`resolved` / `catalog_digest`）对现有校验不可见。

升级与扩展候选（按成本递增）：

1. **二进制来源升级**：`uv pip install liannu` 直接提供 `liannu` 命令入口与进程内
   API，免去外部二进制分发（`--liannu-bin` 语义不变，指向新入口即可）。
2. **写路径预检**：现状 UPDATE/DELETE 不经过只读检查——可用 `profile` 的写集合
   （写目标识别）+ `guard` 的行级过滤（行数上限/超时注入）把写候选也纳入
   fail-closed 预检。
3. **优化建议增强**：`advisory`（逐语句规范化审核）与 `workload`（负载画像）可为
   索引优化器提供语法/结构证据面；`explain`（query-plan-analysis）可承接影子库
   EXPLAIN 计划的结构化分析。

## 深入阅读

- 版本与弃用政策（契约表、迁移表）：[docs/versioning.md](versioning.md)
- 规则总清单（217 条权威表）：[docs/rules.md](rules.md)
- 判定契约与示例：[docs/contract.md](contract.md)
- 性能基准：[docs/benchmarks.md](benchmarks.md)
- 变更日志与破坏性变更明细：[CHANGELOG.md](../CHANGELOG.md)
- 一致性语料（可执行规格）：[corpus/](../corpus/)
- 发布授权与对外动作留痕：[docs/release-auth-log.md](release-auth-log.md)
