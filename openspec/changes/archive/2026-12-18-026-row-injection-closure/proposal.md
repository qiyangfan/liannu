# Proposal

## Why

主规格 `row-injection` 的核心要求——「每一处受保护的表引用都被过滤」（连接两侧、子查询、CTE 体、派生表、集合运算分支）与「非空侧并 WHERE / 可空侧包派生表」——与当前实现存在漂移：guard 放行通道只支持「单语句、单查询块、基表主表」形态（`scope::why_not` 对集合运算、派生表、表函数等一律 SCOPE_NOT_APPLIED 拒绝），规格承诺的放行能力在最常见形态（连接、子查询）上未交付。这与 2026-12-18 列级权限漂移的裁决（规格不改、实现补齐）同型。同时 resolver 对 IN/EXISTS 表达式子查询的作用域归属有已知缺口（仓记忆 pitfalls 在案：归属 Ambiguous 时依赖归属的检查不得 fail-closed）。PR-06「注入语义等价」对拍裁判（DuckDB 预过滤视图 vs 原表）是注入正确性的机器裁判，010 任务 3.3 已解锁待实施（duckdb 2.0.1 运行时就绪，auth-log #18）。

## What Changes

- 作用域/归属层：查询块里基表引用的逐块枚举（连接两侧、LATERAL 派生表、CTE 体、表达式子查询、集合运算分支、增删改语句里的查询），每个引用带查询块、可空性、限定名与位置；修 resolver 对表达式子查询的归属缺口。
- 注入层：非空侧条件 AND 并进所在查询块的 WHERE（原条件整体加括号）；可空侧包装成派生表（别名保持、条件进派生表 WHERE、外层不新增条件）；注入条件个数恒等于命中引用个数。
- 拒绝面：不可包装形态清单（ONLY、TABLESAMPLE、PIVOT、UNPIVOT）登记方言数据，不可包装落可空侧按 UNSUPPORTED_TABLE_FORM 拒绝；目录标视图且无规则按 VIEW_WITHOUT_RULE 拒绝。
- 产物保真：标识符引用符随方言、限定名引号形态与原查询一致；字面量逐个保留（只放行登记过的等价规整），既有产物自检门禁（再判定 PASS + 表引用集合 + 注入个数）保持。
- 验证：PR-06 对拍裁判 harness（DuckDB，多集合相等）落地为可复跑脚本，证据入库；postgres/mysql/sqlite 各十条闭环样例（原型不进产品代码）。

## Non-goals

- 不改判定入口（check / analyze 通道零影响，行码只出现在 guard 放行通道）。
- 不动列级权限已交付面；不扩展 row-predicates 谓词节点类型。
- 不做执行器与 plan/1 契约——020 路线图已裁决「连弩不执行查询、不做数据库客户端」，放行产物以 `Guarded::Execute { sql, params }` 交给调用方。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

无——实现既有主规格 `row-injection`、`row-predicates`、`property-testing`（PR-06），skip_specs 零 delta。

## Impact

- `crates/liannu`：scope / resolve / render / engine 放行通道；`corpus` 增量（只增不删）；`001-foundation/probe-data/judges/` 新增 PR-06 harness 脚本。
- 处置溯源：006 归档件 2.1–2.5、2.8、2.10、6.4 与 010 归档件 3.3 转入本变更（ADR-0089 登记处处置）。
- 兼容：冻结语料逐字节不变（回放门禁证明）；guard 现有简单形态的产物输出保持逐字节稳定。
