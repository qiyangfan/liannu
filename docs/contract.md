# 判定契约（contract 2.0.0）

Rust 类型是契约的唯一来源（`crates/liannu/src/report.rs`、`policy.rs`）；本文是给人看的
说明，JSON Schema 由类型生成（`contracts/report.schema.json`、`contracts/policy.schema.json`，
一致性由测试强制）。所有入口（Rust 库、命令行、Python 包）对同一输入输出逐字节相同的
规范序列化报告。

## 报告字段

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| contract_version | string | 契约版本（2.0.0），独立于引擎版本演进 |
| engine_version | string | 引擎版本（CARGO_PKG_VERSION） |
| dialect | string | 方言标识（postgres / mysql / oracle / mssql / sqlite / clickhouse / duckdb / snowflake / bigquery / redshift / hive / spark / databricks / teradata） |
| dialect_tier | string | `certified`（契约保护）或 `experimental`（不承诺；002 以证据等级取代） |
| verdict | string | PASS / BLOCKED / ERROR；ERROR 优先于 BLOCKED |
| code | string? | 首个问题项的码；PASS 时省略 |
| reason | string | 「码」或「码: 明细」；供日志与审计，程序判断用 code |
| statement_count | int | 语句条数 |
| statements | array | 每项 {index, kind, readonly}；kind 词表见下 |
| main_table | object? | 最外层有效查询 FROM 首项 {schema?, name, kind}；取不到时省略 |
| tables | array | 全部 FROM 表引用（先序，schema 省略式） |
| findings | array | 全量问题项（先按语句序号、再按规则族排序） |

问题项（finding）：{code, severity(block/error), message(英文), statement, location?, params,
suggestion?}。位置为 {start, end}，行号列号从 1 起、字节偏移从 0 起，起点含终点不含；
取不到就省略，绝不给错位置。params 键有序，值只有字符串与整数（契约里没有浮点数）。

语句类型词表：只读 `query`、`set_operation`、`subquery`；其余 `insert`、`update`、`delete`、
`merge`、`values`、`ddl`、`other`。

## 问题码表（15 个，固定）

错误级（verdict=ERROR）：

| 码 | 触发 | params |
| --- | --- | --- |
| PARSE_ERROR | 解析失败（含方言不支持该写法） | detail |
| DEPTH_EXCEEDED | 括号预扫描深度超限、解析器递归保护触发或语法树深度超限 | limit |
| SQL_TOO_LARGE | 输入字节超过长度上限 | limit |

拦截级（verdict=BLOCKED）：

| 码 | 触发 | params |
| --- | --- | --- |
| EMPTY_STATEMENT | 空串、纯空白、纯注释或内部空段 | —— |
| BLOCKED_ROOT | 根语句不是只读三类（含 VALUES 与括号包裹写法） | kind |
| BLOCKED_INTO | 任意深度的 SELECT INTO（含 MySQL `SELECT … INTO @变量`） | —— |
| BLOCKED_NODE | 只读查询里嵌套的写节点（CTE / 派生表 / 集合运算分支 / 表达式子查询） | kind |
| BLOCKED_LOCK | 任意深度的行锁子句（FOR UPDATE / FOR SHARE；解析不了的形态按 PARSE_ERROR） | lock |
| FORBIDDEN_FUNC | 禁止函数命中（表达式与 FROM 表函数两种位置） | function |
| RESERVED_TABLE | 保留表命中（精确名 / 前缀 / 保留 schema；CTE 遮蔽除外） | table |
| CROSS_SCHEMA | 限定段不在允许的 schema 清单（未配置则不校验；三段式的 catalog 段同样受查） | schema |
| SCOPE_NOT_APPLIED | 行级过滤注入不了（仅 guard 通道） | reason（MULTI_STATEMENT / SET_OPERATION / DERIVED_TABLE / TABLE_FUNCTION / UNSUPPORTED_BODY / MAIN_TABLE_NOT_FOUND） |
| COLUMN_DENIED | 列级权限（006，仅 guard 通道）：拒绝列出现、显式引用不返回列、脱敏列出现在输出之外（reason=MASKED_IN_PREDICATE）、脱敏函数被禁（reason=MASK_FUNCTION_FORBIDDEN）、方言无可用脱敏形态（reason=MASK_UNSUPPORTED） | column、table、reason |
| LIMIT_NOT_ENFORCED | 策略限额超出且不改写查询（006，仅 guard 通道） | reason（COMPLEXITY / IN_LIST）、score、limit |

错误级续（006）：

| 码 | 触发 | params |
| --- | --- | --- |
| CATALOG_REQUIRED | 列级规则必须配目录：没给目录（NO_CATALOG）、涉及表不在目录或列不完整（INCOMPLETE）、表函数来源（UNSUPPORTED_SOURCE）、引用解析不了（UNRESOLVED）、星号展不开（STAR_UNRESOLVABLE） | reason、table / column |

同一主版本内已有码不改义；新增码属向后兼容（次版本递增）。

## 策略文档

```json
{
  "use_dialect_defaults": true,
  "reserved_table_prefixes": ["sys_", "chat_"],
  "reserved_table_names": ["alembic_version"],
  "reserved_schemas": ["rag"],
  "forbidden_functions": ["acme_internal_*"],
  "allowed_schemas": ["tenant_a", "public"]
}
```

- `use_dialect_defaults` 缺省为 true：方言通用默认清单与调用方清单合并生效；false 只按
  调用方清单判定。
- `allowed_schemas` 缺省（null）＝不做 schema 作用域校验；空清单＝拒绝全部带限定段的表引用。
- 构造即校验：空成员、空白成员、清单内重复成员、通配符位置非法（只允许末尾 `*`、
  前缀非空）都报策略错误。
- 禁止函数的匹配：不含点号与末段比对（折叠小写）；含点号与完整限定名比对（各段折叠）；
  末尾 `*` 与末段前缀比对。拒绝清单一律折叠小写（带引号也折叠）；允许清单按方言——
  PostgreSQL 未加引号折叠、加引号原文，MySQL 与实验档一律原文。
- 默认清单三类（有副作用的函数、系统 schema、系统表）逐条对照官方文档核实，复核记录
  在 `docs/dialect-defaults-review.md`（认证档）；实验档为初版，002 逐条核实。

## 带行级过滤放行（guard）

- 结果只有两种：可执行（{"status":"execute","sql":...,"params":[ds_0,…]}）或拒绝
  （判定报告，可含 SCOPE_NOT_APPLIED）；拒绝结果不含任何 SQL 文本。
- 过滤条件是 (列名, 比较方式, 值的个数)，**没有值本身**：`列名:eq` 恰 1 个值、
  `列名:in:N` N 在 1–1000；值由调用方按参数名绑定。
- 谓词 AND 进最外层 WHERE；限定名保留原引用的引号形态；参数从 ds_0 起编号。
- 产物自检：再判定 PASS 且语句类型与表引用一致才交出；不一致按引擎错误处理。
- 判定不通过的输入：拒绝，报告与直接判定逐字节相同。
