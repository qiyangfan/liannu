# ADR-0002 判定契约：三态、码表、全量问题项与规范序列化

状态：已接受　日期：2026-12-12

## 决策

- **Rust 类型即契约**：报告与策略类型派生序列化与 JSON Schema 生成，`contracts/` 下的 Schema
  由类型生成并入库；其他语言的类型、文档都从它来，不手抄（红线 5）。
- **三态**：`verdict` 取 PASS / BLOCKED / ERROR。ERROR 优先于 BLOCKED：没看懂就不谈拦截。
- **码表固定 12 个**：错误级 3 个（`PARSE_ERROR`、`DEPTH_EXCEEDED`、`SQL_TOO_LARGE`）、
  拦截级 9 个（`EMPTY_STATEMENT`、`BLOCKED_ROOT`、`BLOCKED_INTO`、`BLOCKED_NODE`、
  `BLOCKED_LOCK`、`FORBIDDEN_FUNC`、`CROSS_SCHEMA`、`RESERVED_TABLE`、`SCOPE_NOT_APPLIED`）。
- **全量问题项**：第 1 代命中首个即返回；v2 输出全部命中项，先按语句序号、再按规则族排序
  （非只读根、SELECT INTO、嵌套写节点、行锁子句、禁止函数、保留表、schema 作用域）。
- **兼容文本**：`reason` = 「码」或「码: 明细」，继续满足 kongming 审计契约对
  `CROSS_SCHEMA`、`RESERVED_TABLE`、`FORBIDDEN_FUNC` 的要求。
- **语句类型词表**：只读为 `query`、`set_operation`、`subquery`；其余为 `insert`、`update`、
  `delete`、`merge`、`values`、`ddl`、`other`。不再借用第 1 代的 sqlglot 类名词表。
- **`contract_version` 独立于 `engine_version`**，首个版本均为 2.0.0。
- **问题项带 code 与 params**，message 与 suggestion 用英文；调用方按 code 与 params 自己本地化。
- **位置信息尽力而为**：取不到就省略，绝不给错位置。
- **规范序列化**：字段顺序取结构体声明顺序，映射一律用有序容器，不带时间与路径；数值字段只用
  整数且绝对值不超过 2^53−1，没有浮点数。

## 理由

三态取代 `(passed, reason)`：旧形态的三态靠字符串前缀区分，调用方只能做字符串匹配（kongming
的自愈正是这样），契约演进一次就要修一次消费方。全量问题项让自愈一次拿到全部问题，不用一轮改
一处。verdict 由 findings 派生（`Report::build` 是唯一写入点），三者不可能不一致——判定确定性
（红线 3）靠结构保证，不靠纪律。

## 备选方案

- **沿用 `(passed, reason)`**：拒绝，理由见上。
- **protobuf**：拒绝——纯 JSON 场景多一层工具链，MCP 与命令行都直接用 JSON。

## 影响

- `dialect_tier` 是本变更交付时的字段；002 新增 `dialect_evidence` 并让十四种方言全部默认可用，
  届时 `dialect_tier` 一律为 `certified`、保留字段以兼容。
- 新增码属向后兼容（次版本递增）；改变已有码的含义属破坏性变更（主版本递增）。
