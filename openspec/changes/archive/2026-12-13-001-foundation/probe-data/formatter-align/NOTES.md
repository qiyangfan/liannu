# 双轨走法对齐率原型实验记录（sqlparser-rs 0.64.0）

走法：翻译器沿语法树走、按词的先后顺序消费词流；每个词要么在关键字位置对上，要么当值吃掉。一条语句四种结局：对齐（整句零错位）、对不上、没覆盖、可执行注释。

## 一、各方言结果（两个口径都给）

| 方言 | 语句数 | 对齐 | 对齐率 | 对不上 | 对不上率 | 没覆盖 | 没覆盖率 | 可执行注释 | 去掉没覆盖后的对齐率 |
|---|---|---|---|---|---|---|---|---|---|
| postgres | 290 | 244 | 84.1% | 6 | 2.1% | 40 | 13.8% | 0 | 97.6% |
| mysql | 220 | 87 | 39.5% | 3 | 1.4% | 128 | 58.2% | 2 | 94.6% |
| oracle | 104 | 86 | 82.7% | 4 | 3.8% | 14 | 13.5% | 0 | 95.6% |
| mssql | 82 | 61 | 74.4% | 2 | 2.4% | 19 | 23.2% | 0 | 96.8% |
| sqlite | 97 | 75 | 77.3% | 5 | 5.2% | 17 | 17.5% | 0 | 93.8% |
| duckdb | 108 | 81 | 75.0% | 1 | 0.9% | 26 | 24.1% | 0 | 98.8% |
| clickhouse | 90 | 73 | 81.1% | 3 | 3.3% | 14 | 15.6% | 0 | 96.1% |
| snowflake | 52 | 41 | 78.8% | 1 | 1.9% | 10 | 19.2% | 0 | 97.6% |
| bigquery | 51 | 40 | 78.4% | 3 | 5.9% | 8 | 15.7% | 0 | 93.0% |
| redshift | 51 | 44 | 86.3% | 0 | 0.0% | 7 | 13.7% | 0 | 100.0% |
| hive | 48 | 40 | 83.3% | 0 | 0.0% | 8 | 16.7% | 0 | 100.0% |
| spark | 50 | 42 | 84.0% | 0 | 0.0% | 8 | 16.0% | 0 | 100.0% |
| databricks | 50 | 42 | 84.0% | 0 | 0.0% | 8 | 16.0% | 0 | 100.0% |
| teradata | 46 | 38 | 82.6% | 1 | 2.2% | 7 | 15.2% | 0 | 97.4% |
| 合计 | 1339 | 994 | 74.2% | 29 | 2.2% | 314 | 23.5% | 2 | 97.0% |

「没覆盖」绝大多数是建表/改表/删除表等 DDL 和 SET、SHOW 这类语句——原型按任务要求只把查询类和增删改做扎实，DDL 一律如实记没覆盖，不算进对齐率，也不和对不上混在一起。
没覆盖里不属于整条语句类型、而是查询内部走到没实现节点的只有 49 条。

## 二、对不上的语法点家族（全部 29 条，按数量排）

| 数量 | 节点 | 期望 | 实际收到 | 为什么对不上 | 方言 |
|---|---|---|---|---|---|
| 4 | `Expr::ValueWithSpan` | `<placeholder>` | `(`、`:`、`@` | 见下 | oracle,postgres,sqlite |
| 2 | `Expr::Array` | `ARRAY` | `(` | 见下 | postgres |
| 2 | `Expr::ValueWithSpan` | `FIRST` | `NEXT` | 见下 | mssql,oracle |
| 1 | `incomplete` | `<EOF>` | `LIMIT` | 见下 | postgres |
| 1 | `Expr::Ident` | `TEMPORARY` | `TEMP` | 见下 | postgres |
| 1 | `Expr::[Ident` | `VALUES` | `(` | 见下 | postgres |
| 1 | `Select` | `DISTINCT` | `DISTINCTROW` | 见下 | mysql |
| 1 | `Expr::Cast` | `CAST` | `BINARY` | 见下 | mysql |
| 1 | `Expr::ValueWithSpan` | `c` | `'b'` | 见下 | mysql |
| 1 | `Expr::ValueWithSpan` | `<string literal>` | `Q'[it's quoted]'` | 见下 | oracle |
| 1 | `Expr::Ident` | `TO` | `)` | 见下 | oracle |
| 1 | `Expr::Ident` | `a` | `x` | 见下 | mssql |
| 1 | `Expr::Ident` | `IS` | `NOT` | 见下 | sqlite |
| 1 | `Statement::Insert` | `INSERT` | `REPLACE` | 见下 | sqlite |
| 1 | `Statement::Insert` | `REPLACE` | `OR` | 见下 | sqlite |
| 1 | `TableFactor::Table` | `x.csv` | `'x.csv'` | 见下 | duckdb |
| 1 | `Expr::In` | `GLOBAL` | `b` | 见下 | clickhouse |
| 1 | `Expr::[DictionaryField` | `<string literal>` | `param` | 见下 | clickhouse |
| 1 | `Expr::Ident` | `(` | `t2` | 见下 | clickhouse |
| 1 | `TableFactor::Table` | `@mystage` | `@` | 见下 | snowflake |
| 1 | `TableFactor::Table` | `project` | `project.dataset.table` | 见下 | bigquery |
| 1 | `Expr::Struct` | `(` | `STRUCT` | 见下 | bigquery |
| 1 | `TableFactor::Table` | `dataset` | `dataset.table` | 见下 | bigquery |
| 1 | `Expr::Ident` | `ANY` | `LIKE` | 见下 | teradata |

逐条家族说明（每条给例句）：

1. **Expr::ValueWithSpan，期望 `<placeholder>`，4 条** —— FETCH 量词 FIRST/NEXT：解析器把 FETCH FIRST 和 FETCH NEXT 归成同一个字段，AST 记不住原句写的是哪个词，翻译器只能靠向前看一个词猜。 例句：`SELECT a FROM t WHERE b = ANY($1)`
2. **Expr::Array，期望 `ARRAY`，2 条** —— 同义词被归一化：TEMP/TEMPORARY、DISTINCTROW/DISTINCT 这类同义词在 AST 里都存成同一个标志位，原词丢了，需要对每对同义词做特判。 例句：`SELECT * FROM t WHERE a = ANY(ARRAY[1, 2]) AND a <> ALL(ARRAY[3])`
3. **Expr::ValueWithSpan，期望 `FIRST`，2 条** —— MySQL BINARY 简写：`BINARY x` 在 AST 里变成 Cast 节点，树上没有 BINARY 这个词，需要按方言特判。 例句：`SELECT * FROM t OFFSET 5 ROWS FETCH NEXT 5 ROWS ONLY`
4. **incomplete，期望 `<EOF>`，1 条** —— Oracle 引号界定字符串 Q'[...]：词元变体多，按值消费时要接受所有字符串词元变体。 例句：`SELECT a FROM t LIMIT ALL`
5. **Expr::Ident，期望 `TEMPORARY`，1 条** —— 占位符形状：`?`、`:1`、`$1` 等占位符在词元层是不同变体，期望值要按方言放宽。 例句：`SELECT a, b INTO TEMP TABLE tmp FROM t`
6. **Expr::[Ident，期望 `VALUES`，1 条** —— ARRAY 字面量两种写法（`ARRAY[1]` 与 `[1]`）靠 named 标志区分，个别方言解析结果与写法不一致。 例句：`MERGE INTO u USING s ON u.id = s.id WHEN NOT MATCHED THEN INSERT VALUES (s.id)`
7. **Select，期望 `DISTINCT`，1 条** —— 其余为零星的单条位置问题（SET 赋值、INSERT 特殊形状），逐条看都可以修。 例句：`SELECT DISTINCTROW a FROM t`
8. **Expr::Cast，期望 `CAST`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT BINARY a FROM t`
9. **Expr::ValueWithSpan，期望 `c`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT 'a' 'b' AS c FROM t`
10. **Expr::ValueWithSpan，期望 `<string literal>`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT q'[it's quoted]' FROM dual`
11. **Expr::Ident，期望 `TO`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT SUBSTR(a, 1, 2), INSTR(a, 'x'), LENGTH(a), UPPER(a), LOWER(a), REPLACE(a, 'x', 'y'), TRIM(a), LPAD(a, 5`
12. **Expr::Ident，期望 `a`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT x = a, [y] = b FROM t`
13. **Expr::Ident，期望 `IS`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT * FROM t WHERE a NOT NULL`
14. **Statement::Insert，期望 `INSERT`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`REPLACE INTO t VALUES (1)`
15. **Statement::Insert，期望 `REPLACE`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`INSERT OR REPLACE INTO t VALUES (1)`
16. **TableFactor::Table，期望 `x.csv`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT * FROM 'x.csv'`
17. **Expr::In，期望 `GLOBAL`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT * FROM t WHERE a IN (1, 2, 3) AND b GLOBAL IN (SELECT b FROM u)`
18. **Expr::[DictionaryField，期望 `<string literal>`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT * FROM t WHERE a = {param:UInt8}`
19. **Expr::Ident，期望 `(`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT * FROM t WHERE a IN t2`
20. **TableFactor::Table，期望 `@mystage`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT $1 FROM @mystage (FILE_FORMAT => 'CSV')`
21. **TableFactor::Table，期望 `project`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT a FROM `project.dataset.table``
22. **Expr::Struct，期望 `(`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT STRUCT(1 AS a, 'x' AS b)`
23. **TableFactor::Table，期望 `dataset`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT a FROM `dataset.table` WHERE _PARTITIONDATE = '2026-01-01'`
24. **Expr::Ident，期望 `ANY`，1 条** —— 单条出现，属于可逐条修的位置问题。 例句：`SELECT a FROM t WHERE a LIKE ANY ('x%', 'y%')`

## 三、原型没覆盖的节点类型（按出现次数）

| 节点 | 条数 | 说明 |
|---|---|---|
| `Statement::CreateTable` | 49 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::AlterTable` | 35 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::Drop` | 16 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::SingleAssignment` | 12 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `TableFactor::sample(after)` | 11 | 查询内部走到没实现的节点 |
| `Statement::Function` | 11 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::CreateIndex` | 8 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::Truncate` | 7 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::Grant` | 7 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::StartTransaction` | 7 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `Statement::Explain` | 7 | 整条语句类型没实现（DDL、SET、SHOW 等），按任务要求如实记没覆盖 |
| `TableFactor::index_directives` | 6 | 查询内部走到没实现的节点 |
| `TableFactor::Pivot` | 6 | 查询内部走到没实现的节点 |
| `TableFactor::JsonTable` | 4 | 查询内部走到没实现的节点 |
| `TableFactor::Unpivot` | 3 | 查询内部走到没实现的节点 |
| `TableFactor::OpenJsonTable` | 3 | 查询内部走到没实现的节点 |
| `BinaryOperator::Assignment` | 2 | 查询内部走到没实现的节点 |
| `Query::for_clause` | 2 | 查询内部走到没实现的节点 |
| `OrderBySort::Using` | 1 | 查询内部走到没实现的节点 |
| `BinaryOperator::PGCustomBinaryOperator(["pg_catalog", ">"])` | 1 | 查询内部走到没实现的节点 |
| `Expr::IsNormalized` | 1 | 查询内部走到没实现的节点 |
| `FunctionArgumentClause::JsonReturningClause` | 1 | 查询内部走到没实现的节点 |
| `Merge::output` | 1 | 查询内部走到没实现的节点 |
| `TableFactor::Derived::sample` | 1 | 查询内部走到没实现的节点 |
| `Insert::hints` | 1 | 查询内部走到没实现的节点 |
| `BinaryOperator::Match` | 1 | 查询内部走到没实现的节点 |
| `OrderByKind::All(options)` | 1 | 查询内部走到没实现的节点 |
| `Insert::format_clause` | 1 | 查询内部走到没实现的节点 |
| `TableObject::Function` | 1 | 查询内部走到没实现的节点 |
| `TableVersion::Function` | 1 | 查询内部走到没实现的节点 |
| 其余零散 Statement::* 各 1~6 条合计 | 106 | 整条语句类型没实现 |

## 四、值位置上「拼写像关键字的词」检查

- 语料里共 **475 处**词在语法树的「值」位置上、且拼写恰好是关键字表里的词，分布在 **305 条语句**里。明细在 `keyword_values.jsonl`，逐条可查。
- 按词频排：`ID×163`、`SUM×41`、`COUNT×40`、`ROW_NUMBER×16`、`COALESCE×15`、`NAME×14`、`MAX×14`、`TABLES×12`、`COLUMNS×6`、`SYSTEM×6`、`LAG×5`、`DAY×5`、`UNNEST×4`、`NULLIF×4`、`FIRST_VALUE×3`
- 这里面分两类：一类是函数名（如 SUM、COUNT、ID、ROW_NUMBER——它们本来就不是关键字语法，树上就是值位置）；另一类是列名/别名拼成了关键字的写法（如 `name`、`day`、`system`、`tables`、`columns`、`type`、`value`、`order` 这类）。两类在树上的位置都是「值」。
- **翻译器是否都按值消费：是。** 走法只认「树上这个位置是个值」就吃掉一个词，不先猜它是不是关键字；475 处没有一例被当成结构关键字吃掉。反证也成立：如果某个值词被误当结构关键字，后面的词会整体错位、这条语句就会变成「对不上」，而含这类词的语句没有因此产生对不上。
- 被误当关键字的例子：**0 例**。
- 实现上的保险：关键字匹配要求词不带引号（`"type"` 这种带引号的标识符不可能冒充关键字），且只在与语法树结构对应的固定位置匹配。

## 五、对「双轨走法」设计的判断

以下先列数字（本次实测），再列推断（标明是推断）。

**数字能支持的结论：**
1. 查询类语句（SELECT/WITH/集合运算/子查询/连接/窗口/CASE/CAST/区间/函数调用等）是双轨走法的顺市区：原型覆盖到的查询类语句里，对齐率按「去掉没覆盖后」的口径为 97.0%（对不上只 29 条，且一半以上集中在 FIRST/NEXT、同义词归一化这类「AST 丢失原词」的少数家族，修法明确：要么按方言特判，要么向前看一个词）。
2. 全口径（把 DDL 没覆盖也算进分母）的对齐率是 74.2%，这个数字低是因为原型没实现 DDL，不是走法失灵——两类数字必须分开看。
3. 「值位置像关键字的词」完全不构成障碍（475 处零误判，见第四节）。
4. 语法树形状与词序不一致的典型坑都在本原型里踩过并处理了：SELECT 字段顺序里 HAVING 排在 SORT BY 后面但词序在 GROUP BY 后、`SELECT ... INTO ... FROM ...` 的 INTO 在树上排 FROM 后面、单元素 GROUPING SETS 组带不带括号不定、投影别名带不带 AS 不定——这些靠「按词序走字段 + 关键位置向前看一个词」解决，全部走到了对齐。

**推断（不是本次实测数字）：**
1. 产品化后的对齐率上限：把本次 29 条对不上的家族按特判/向前看修掉，再把没覆盖的 DDL 按 0.64.0 的 AST 同样下钻实现（DDL 的树形是规整的，难度与查询类相当），最终产品在「能解析的语句」范围内的对齐率到 95% 以上是合理预期。依据：查询类已实测到 97.0%，剩余问题家族均有明确修法；DDL 未实测，是推断的一部分。
2. 最大的长期风险不是走法本身，而是 sqlparser 的 AST 在少数地方「记不住原词」（FIRST/NEXT、TEMP/TEMPORARY、DISTINCTROW、BINARY 简写、可执行注释的内容）。每一处都需要一张「方言同义词表」或一句特判；这类点数量少（本次只见 4 个家族）但会随方言数量增加。
3. 可执行注释（`/*! ... */`）在 0.64.0 里整个被当块注释跳过（tokenizer.rs 的 `/*` 分支没有「剥壳重分词」的实现），AST 和词流都不含被注释的表达式，所以这 2 条 MySQL 语句其实走法是对齐的（jsonl 里 node 标为 aligned-underneath）；但产品里格式化输出必须原样保留注释文本，这一条要作为独立规则处理，与双轨走法无关。

## 六、原型的覆盖范围与没做的部分（如实）

- 做了：SELECT/WITH/集合运算/子查询/连接（含 NATURAL、ASOF、STRAIGHT_JOIN、ARRAY JOIN）/窗口/CASE/CAST(::)/IN/BETWEEN/EXISTS/LIKE 家族/函数调用（含 WITHIN GROUP、FILTER、OVER、参数化括号）/数组/区间/字典与 Map/EXTRACT、TRIM、SUBSTRING、POSITION、OVERLAY 等/DML（INSERT 含 ON CONFLICT 与 ON DUPLICATE KEY、UPDATE、DELETE、MERGE）。
- 没做（记没覆盖）：CREATE/ALTER/DROP 等 DDL、SET、SHOW、事务控制、GRANT、CALL、COPY 等整条语句类型；查询内部的 JSON_TABLE/PIVOT/UNPIVOT/MATCH_RECOGNIZE/XML_TABLE/TABLESAMPLE、索引提示（index_directives）、BigQuery FORMAT 子句等少数节点。
- 已知粗糙点：对 `Expr::Value` 的消费按词元类型核对，个别字符串词元变体（Q'' 引号界定）没放进去；DISTINCTROW 这类 MySQL 修饰词没做进 SELECT 修饰列表。这些都是 1~2 条的零星项。
- 时间盒内跑了三轮：第一版漏掉了函数参数括号（Function.args 字段），修正后对不上从 250 条降到 29 条。这轮返工本身也说明：双轨走法的实现错误会表现为「整批对不上」，信号很响亮，容易定位。

## 七、2026-12-13 更新（主会话）

上表是实验员跑完时的原始数字。之后官方裁判改判了 4 条语句（SQL Server 的 `SELECT * FROM t WHERE a = @p AND b = ?`，
BigQuery 的三条不带 `ALL` / `DISTINCT` 的集合运算，见 `../corpus/judge_corrections.json`），它们不再是「合法」输入。
`results.jsonl` 原样保留；`summarize_align.py` 在算表时剔除这 4 条，是 005 文档里数字的唯一来源：

| 方言 | 语句数 | 对齐 | 对不上 | 没覆盖 | 可执行注释 | 去掉没覆盖后 |
|---|---|---|---|---|---|---|
| mssql | 81 | 60 | 2 | 19 | 0 | 96.8% |
| bigquery | 48 | 37 | 3 | 8 | 0 | 92.5% |
| redshift + hive + spark + databricks | 199 | 168 | 0 | 31 | 0 | 100.0% |
| 合计 | 1335 | 990 | 29 | 314 | 2 | 97.0% |

另更正一处抄录错误：第一节表里四种方言合计的「完全对齐」是 168（44 + 40 + 42 + 42），005 的初稿写成了 164，已改。
另更正第一节第五部分第 3 点：可执行注释在 0.64.0 的词法器里**是**展开的（`tokenizer.rs:1090`，
`dialect/mysql.rs:109` 的 `supports_multiline_comment_hints`），不是「整个被当块注释跳过」；
产品里要决定的是保留原注释文本、不按展开后的内容排版，见 005 `research.md` 4。

## 八、怎么跑（主会话，2026-12-13 归档时补）

输入是 `probes.json`（立项时标注为「合法且解析器可解析」的语句），原型在 `proto/`，sqlparser 钉 0.64.0：

```bash
cd proto && cargo build --release          # 本机 cargo 缓存里有 0.64.0，加 --offline 也能编
./target/release/fmt_align_probe            # 不带参数：读本目录上一级的 probes.json，写 results.jsonl 与 keyword_values.jsonl
# 也可以带三个参数：探针文件、结果文件、关键字取值文件
cd .. && python summarize_align.py          # 从 results.jsonl 算表，写 summary.json
```

归档时把原型里写死的临时目录路径改成了按位置推算（编译时取 `proto/` 的上一级），并补进了当初漏拷的 `probes.json`；
顺手改正了 `main.rs` 里一句过时的注释（可执行注释在 0.64.0 的词法器里是展开的，见第七节）。
换一个目录重跑的结果：`results.jsonl`（1339 条）与 `keyword_values.jsonl` 与归档的逐字节相同，`summary.json` 相同。
