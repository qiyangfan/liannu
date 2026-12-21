# Design

## D1 逐块枚举落在模型层

基表引用枚举复用 003 归属表与 `StatementModel` 的查询块结构（QueryNode 树；023 joins 边落位是同一承载层的先例）。每个命中行级规则的引用记录：所在查询块、可空性（沿连接树：左连接右侧/右连接左侧/全连接两侧为可空侧）、限定名（别名优先）、span。枚举是纯函数，输入模型与目录（可选），输出引用清单——不碰解析器类型以外的层。

## D2 注入机制

- 非空侧：现有 `scope::plan` → `render` 的 WHERE 并入路径扩展到多条件多块；每块内原 WHERE 表达式整体加括号后 AND 注入条件。
- 可空侧：包装成派生表走 parse 层 span 改写先例（`parse/columns.rs::rewrite` 的脱敏/星号展开同机制），FROM 项整体替换为 `(SELECT * FROM 原项 WHERE 条件) 别名`，别名与引号形态保持。

## D3 Ambiguous 不 fail-closed

表达式子查询的归属缺口按仓记忆 pitfalls 口径修：依赖归属结果的检查遇 `ResolveStatus::Ambiguous` 不得当作「受保护但归属不了」而拒绝放行，按「无规则→不受保护」处理并记明原因参数。先写失败用例（IN/EXISTS 各一条）再实现。

## D4 拒绝面收敛

真正不可注入的形态维持 SCOPE_NOT_APPLIED 拒绝（fail-closed 红线不动），原因词表按主规格补 `UNSUPPORTED_TABLE_FORM`（ONLY/TABLESAMPLE/PIVOT/UNPIVOT 落可空侧）与 `VIEW_WITHOUT_RULE`（目录标视图、读得到受保护数据、无对应规则）。现行 MULTI_STATEMENT / MAIN_TABLE_NOT_FOUND 保持。

## D5 PR-06 对拍裁判

harness 放 `001-foundation/probe-data/judges/pr06_duckdb.py`，docstring 用 `uv run --with duckdb==2.0.1` 钉版本（judges 目录既有风格）。同一份数据建表与「受保护表换成预过滤视图」两套 schema：放行产物跑原表 vs 原查询跑视图，结果做多集合相等比较。样例集覆盖单表/连接/派生表/集合分支；证据 log 与 judges/README 同格式入库。不进 CI 门禁（运行时不在 CI），作为可复跑的现场验证。

## D6 兼容与冻结

冻结语料只增不删：corpus_replay / autofix_replay / workload_replay 逐字节不变是每任务的红线。guard 现有「单块基表」形态的产物输出逐字节稳定（现有测试即门）。新增语料进 corpus/ 时按既有裁决与冻结流程。
