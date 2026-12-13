# 一致性语料审校记录（001，2026-12-13）

语料首次冻结前的逐条审校结论。语料是行为的可执行规格（ADR-0007）：期望值由引擎对
1950 条用例产出（`cargo run -p liannu --example gen_corpus`），本记录核对产出值与
第 1 代行为及官方裁判的对应关系；此后回放逐字节比对，修改期望须附理由。

## 语料构成（1950 条）

| 文件 | 条数 | 来源 | 对照任务 |
| --- | --- | --- | --- |
| gen1-baseline.jsonl | 123 | 第 1 代冻结基线 121 例 + 深度例 2 条（kongming packages/liannu tests/fixtures/kongming_baseline.json 与 test_depth.py），期望由 `passed/reason` 映射为 verdict/code | 3.2 |
| gen1-rules.jsonl | 87 | 第 1 代 pytest（test_rules.py / test_rewrite.py）与 Rust 单测的规则用例，全部带对抗或规则标签 | 3.3 |
| real-queries.jsonl | 120 | kongming apps/api/evals/*.yaml 的 gold_sql（去重后 120 条，与 research 1.2 一致），解析成功率门禁 100% | 3.4 |
| pg-atomic.jsonl | 319 | probe-data/corpus/pg_atomic_meta.json（320 条去掉 1 条多条只读语句探针）；合法性带官方裁判逐条裁定 | 3.5 |
| mysql-atomic.jsonl | 311 | probe-data/corpus/mysql_atomic_meta.json；合法性带真实 MySQL 8.4 PREPARE 裁定（probe-data/results/mysql_official.json） | 3.6 |
| dialect-smoke.jsonl | 905 | 前五种方言取 probe-data/corpus/dialects_1/2.json，后七种取 probe-data/results/<方言>_result.json；九种带官方裁定，五种按人工标注（hand_legality.json，legal-source 标签注明来源） | 3.7 |
| dialect-agnostic.jsonl | 20 | 标准写法 10 条 × postgres/mysql 两方言 | 3.8 |
| adversarial.jsonl | 65 | MySQL 可执行注释 24 条、第 1 代缺陷形态 11 种、括号包裹根语句 11 条、FROM 表函数 3 条、行锁子句 8 条、集合运算分支 3 条、guard 拦截 4 条、输入上限 1 条 | 3.9 |

## 与立项数字的核对

- **pg-atomic**：只读 220、应当拒绝 99（改标后口径，research 1.6 一致）；行锁用例 6 条中
  能解析的 4 条期望 BLOCKED_LOCK、解析不了的 2 条期望 PARSE_ERROR；只读组里解析器拒绝的
  **17 条**（见下「已知拒绝写法」）。
- **mysql-atomic**：只读 103、其中合法（官方裁定）99，合法只读中 12 条为解析器拒绝的
  「已知拒绝写法」；应当拒绝的写法里解析失败 5 条（research 1.8 一致）。
- **方言冒烟集**：905 条，逐方言条数与 tasks 3.7 一致（110+88+110+108+123+54+53+52+51+53+53+50）。
- **真实查询**：120/120 解析成功（回放门禁 `real_query_parse_success_rate` 强制）。
- **第 1 代基线**：121 例逐条对照 gen-1 的 check / check_reserved_tables / check_schema_scope
  三份子判定的映射结论——**120 例一致，1 例有意行为变化**（见下）。

## 有意的行为变化（对照第 1 代基线，均已登记）

1. `WITH sys_x AS (SELECT 1) SELECT * FROM sys_x`（基线 res_block_13）：第 1 代按保留前缀
   拦截；v2 按 CTE 遮蔽放行——引用命中 CTE 别名时是 CTE 引用，不是表（tasks 5.9 明确要求
   CTE 遮蔽；`public.sys_user` 等带 schema 限定的同名表照样拦，见 res_block_11/12 仍一致）。
2. 集合运算根语句（INTERSECT / EXCEPT，含 ALL）从拒绝变放行（基线原以 BLOCKED_ROOT 拒绝；
   只读根白名单收全集合运算，design.md「行为变化登记」）。
3. 括号包裹的 `(TABLE t)` 从拒绝变放行（同上登记）。
4. 行锁子句从放行变拦截（BLOCKED_LOCK，基线 fw 段无此类用例，探针语料覆盖 6 条）。

## 与 research 1.6 的偏差登记（已知拒绝写法清单）

research 1.6 手工归纳的「解析器解析不了的合法只读写法」为 14 条（7 个家族）；冻结语料
重跑引擎后为 **17 条（10 个家族）**，多出的三条是迁移时按逐条裁定重新发现的解析器缺口
（不改变「方向是拒绝」的处理，002 补解析器缺口时一并复核）：

1. 相邻字符串字面量连接 `SELECT 'a' 'b'`（PostgreSQL 连接相邻字面量，解析器拒绝）；
2. `ROWS FROM (generate_series(1, 2) AS (x), unnest(ARRAY[3]))`（多表函数并排）；
3. `JSONB_POPULATE_RECORD(NULL::t, j), JSONB_TO_RECORD(j) AS x(a int)`（列定义清单）。

research 的 14 条为立项时手工计数；本清单以冻结语料的逐条裁定为准（17 条）。

## 冻结

- 期望文件 `corpus/expected.jsonl`（1950 条）由实现产出、逐条审校后冻结；
- 回放门禁（`cargo test -p liannu --test corpus_replay`）对全量语料逐字节比对；
- 对抗语料与冒烟集只增不删由 `adversarial_corpus_append_only` 强制；
- 修改任何期望值须在本文件追加条目（改了什么、为什么）。
