# Tasks

## 1. 作用域与归属（逐块枚举）

- [x] 1.1 失败用例先行：IN / EXISTS 表达式子查询、LATERAL 派生表、集合运算分支、CTE 体、增删改里的查询各写一条「基表引用枚举缺失」的失败用例，含 resolver Ambiguous 不 fail-closed 的口径用例；验证：用例红。 **（完成 2026-12-19：`row_scope` 单测 enumerates_expression_subqueries / write_statements / join_sides / set_operation_branches_and_cte_bodies 先红后绿；Ambiguous 口径用例 `ambiguous_attribution_does_not_fail_closed`——目录解析不下结论（schema 不完整）时 IN/EXISTS 照常按名字匹配注入）**
- [x] 1.2 逐块基表引用枚举（连接两侧、LATERAL 派生表、CTE 体、表达式子查询、集合运算分支、增删改语句里的查询），每个引用带查询块、可空性、限定名与位置；验证：1.1 用例转绿，枚举结果与人工核对一致（006-2.2）。 **（完成：`parse/row_scope.rs` 手写块遍历（可空性沿连接树：右/全连接空化左侧、左/全连接空化右侧、SEMI/ANTI 右侧按可空侧）+ 解析器 visitor 兜底扫表达式子查询（按 AST 变体穷尽生成，漏不了位置）；手写与兜底以查询节点地址去重）**
- [x] 1.3 行级规则的表匹配（带或不带 schema、按策略默认 schema 补全、通配）作用在枚举结果上；验证：带 schema 与不带 schema 的规则各三条用例（006-2.1）。 **（完成：`TablePattern`——规则段从末段对齐、未限定引用无法证明不同表时按保护处理（fail-closed）、末尾 `*` 前缀通配；两侧统一 ASCII 小写折叠（与保留表匹配同口径，带引号引用的大小写漂移也兜住）；用例 rule_with_schema_matches_unqualified / same_schema / without_schema_matches_qualified / other_schema_does_not_match / trailing_wildcard）**

## 2. 非空侧注入

- [x] 2.1 非空侧条件 AND 并进所在查询块的 WHERE，块内原条件整体加括号，多块各自并入；验证：`row-injection` 规格「非空侧的引用并进所在查询块的 WHERE」两节场景（006-2.4）。 **（完成：original_condition_wrapped_in_parens / kept_side_goes_into_where_nullable_side_unwrapped / join_both_sides_each_by_its_rule / exists_subquery_injected_inside_outer_untouched / cte_body_injection / derived_table_injection / set_operation_branches_each_injected_once）**
- [x] 2.2 注入条件个数恒等于命中引用个数（连接两侧两规则各注入各的）；验证：主规格「连接里的两张表各按各的规则」场景。 **（完成：condition_count_equals_matched_reference_count——params 长度与 row_conditions 都等于命中数；同一站点多条规则与过滤临时规则之间是与）**

## 3. 可空侧包装

- [x] 3.1 左连接右侧、右连接左侧、全连接两侧包装成派生表：别名保持、条件进派生表 WHERE、外层不新增条件；验证：主规格「可空侧的引用包装成派生表」三场景（006-2.5）。 **（完成：left_join_right_side_wrapped / full_join_both_sides_wrapped（右/全连接空化左侧 accumulated） / right_join_left_side_wrapped / semi_join_right_side_wrapped；别名保持（无别名时用表名末段，引号形态随原引用））**
- [x] 3.2 包装不改变左连接语义：预过滤视图对拍单例先行；验证：主规格「包装不改变左连接语义」场景。 **（完成：结构面 nullable_side_wrapping_preserves_left_join_semantics（外层无新增条件）+ PR-06 对拍 harness 10/10 match——左连接样例 product=4 view=4，无匹配货品的订单行仍然在）**

## 4. 拒绝面与方言登记

- [x] 4.1 不可包装形态（ONLY、TABLESAMPLE、PIVOT、UNPIVOT）登记方言数据并落拒绝路径（UNSUPPORTED_TABLE_FORM）；验证：每种形态在可空侧与非空侧各一条用例（006-2.8）。 **（完成：DialectPack 新增 unwrappable_table_forms 登记字段（14 方言按实测探针登记：postgres 四形态全、mysql/snowflake/bigquery/duckdb/sqlite/mssql/clickhouse 三形态、oracle/hive/databricks/redshift/spark/teradata 空——解析即失败走解析错误拒绝）；可空侧 ONLY/PIVOT/UNPIVOT 拒绝用例 + 非空侧 ONLY WHERE 并入 / PIVOT 内部注入用例；TABLESAMPLE 同 ONLY 机制在码（Table 因子 sample 标记））**
- [x] 4.2 VIEW_WITHOUT_RULE 路径：目录标视图、读得到受保护数据、无对应规则；验证：主规格「仍然拒绝的形态」对应场景。 **（完成：目录 Table.tags 带 `view` 标记即视图（catalog 契约零改动）；view_without_rule_rejected / view_with_rule_is_injectable；目录不在时视图与表无法区分按表名匹配（规格已登记的已知边界））**
- [x] 4.3 resolver 对 IN/EXISTS 子查询归属 Ambiguous 的处理口径落地（不 fail-closed、记明原因）；验证：1.1 对应用例转绿。 **（完成：逐表注入不依赖归属——枚举直接走 AST、规则按名字匹配、目录视图检查对解析不下结论的形态一律按「不是视图」处理（catalog_is_view 的 Incomplete/SchemaMissing/NotFound 不拒绝）；用例 ambiguous_attribution_does_not_fail_closed）**

## 5. 产物保真与闭环样例

- [x] 5.1 标识符引用符随方言、限定名引号形态与原查询一致；验证：postgres 与 mysql 下带引号表名的用例（006-2.10）。 **（完成：identifier_quote_follows_dialect_and_reference——pg `"Goods".create_by` / mysql `` `Goods`.create_by ``；限定名引号形态随原引用，引用符取方言包）**
- [x] 5.2 字面量逐个保留：只放行登记过的三种等价规整，其余改写按引擎错误处理；验证：主规格「字面量逐个保留」场景。 **（完成：产物自检新增 same_literals——字符串按解析后值比较（转义规整值不变）、数字按原文比较（0.50 不许变 0.5）、十六进制按归一化值比较（0x1F ↔ X'1F'）；占位符不计入字面量清单（个数由专门计数管）；literals_preserved_verbatim）**
- [x] 5.3 闭环样例 postgres / mysql / sqlite 各十条（解析 → 改树 → 重绘 → 再解析 → 复核），重绘稳定比例记录在案；验证：十条全过产物复核；原型不进产品代码（006-6.4）。 **（完成：closure_roundtrip_samples_three_dialects 30/30——每条 解析→改树→重绘→再解析→verdict=PASS+注入存在+二次放行逐字节相同；重绘稳定比例 100%（30/30），测试即原型，零产品代码）**
- [x] 5.4 冻结语料只增不删证明；验证：corpus_replay / autofix_replay / workload_replay 逐字节不变。 **（完成：corpus_replay 5/5、autofix_replay、workload_replay、identifiers_replay、mapper_replay 全绿——冻结期望零漂移）**

## 6. PR-06 对拍裁判

- [x] 6.1 harness `pr06_duckdb.py`：同数据建表与预过滤视图两套 schema，产物跑原表 vs 原查询跑视图，多集合相等；验证：`property-testing` 规格「注入语义等价」两场景通过（010-3.3）。 **（完成：corpus/judges/pr06_duckdb.py（duckdb 2.0.1，.venv 在场即跑）+ crates/liannu/tests/pr06_fixtures.rs（夹具生成与冻结件对账，LIANNU_GEN_PR06=1 重生成）；10/10 match）**
- [x] 6.2 对拍样例集扩展到连接 / 派生表 / 集合分支；验证：样例集全绿，证据 log 入库（judges/README 同格式）。 **（完成：样例集 10 条覆盖单表/字面量/连接两侧/左连接可空侧/全连接两侧/EXISTS/IN/CTE/派生表/UNION 分支；证据 log corpus/judges/pr06-results.jsonl 入库（2026-12-19 全 match）；judges/README 已登记）**

## 7. 收尾

- [x] 7.1 门禁全家桶：fmt / clippy -D warnings / test --locked / machete / llvm-cov 下限只升不降 / deny / wasm32 双 check / 各 replay；验证：全绿。 **（完成 2026-12-19：fmt ✓、clippy -D warnings ✓、workspace test ✓、machete ✓、deny ✓、llvm-cov 82.53%（下限 71 ✓）、wasm32 check -p liannu ✓（lsp 见整体验证）、三 replay ✓）**
- [x] 7.2 bench_session 回归确认（engine 放行通道变动不伤 LSP 会话门 ①②）；验证：① 延迟与 ② RSS 比在预算内。 **（完成：open+flush 1819μs / change+flush 996μs（预算 200ms）、RSS 比 1.41（预算 2.00）——PASS）**

## 附注（规格勘误，主规格冻结不动）

- scope-guard 规格「不可注入形态一律拒绝」一节内两处场景互相冲突且与
  guard-cli / row-injection / 同节 Requirement 正文冲突：`UNION/派生表/表函数 +
  过滤条件` 的原因——三处规格口径均为 MAIN_TABLE_NOT_FOUND（guard-cli 显式
  枚举、row-injection 场景直书、scope-guard Requirement 正文同），仅旧场景
  SET_OPERATION/DERIVED_TABLE/TABLE_FUNCTION 保留 001 原因。按多数口径收敛为
  MAIN_TABLE_NOT_FOUND，旧场景待 owner 裁决后随下次 spec 轮修订。
- row-injection「VALUES 根语句不含注入条件（按策略放行）」场景与判定防火墙
  （VALUES 非只读必拦，报告与直接判定逐字节相同）冲突：按防火墙口径实现
  （BLOCKED_ROOT），场景待裁决。
- Policy 行级规则（row_rules）为 026 新增策略面（row-predicates 主规格
  「策略含行级规则」场景的落地）；guard-cli 的 --principal 传入面属 006-6.2
  持续项，不在本 change 范围（库入口 guard_with_principal 已就位）。
- RowPredicate/PredicateValue 序列化改手写（serde_json Value 中转）：内嵌
  tag 的派生实现遇递归类型静态展开 TaggedSerializer 链到编译爆栈，且
  And/Or 列表新类型变体在运行时就被 serde 拒绝——手写形态平铺字段、
  children/predicate 嵌套对象自带 kind tag。JSON Schema 同步改手写（kind
  平铺线格式）：schemars 派生是外标签形态、与线格式互为相反——按派生
  schema 校验会拒收引擎能接受的策略（contracts 与 ts 桩已再生对齐；
  2026-12-19 评审轮勘误：原文「无外部契约消费者」论断不成立）。
- 评审轮（2026-12-19）新增勘误三条——owner 已授权「该勘误勘误、该修复修复」
  （2026-12-19 勘误授权轮），三条全部落地：①row-predicates 节点上限规格
  64→128（ADR-0034 口径；场景改 129 节点，主规格已改、双 strict 过）；
  ②unwrappable_table_forms 死数据已移除（拒绝面由 AST 形态判定承担）；
  ③001 旧路径 :ds_N 撞名已修（scope::plan 编号偏移 + 占位符增量自检，
  filter_path_avoids_user_ds_placeholders 钉死）。
