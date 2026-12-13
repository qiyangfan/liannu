# 调研事实库（004-advisory-rules，2026-12-12）

> 口径：**实测**（本机跑过；第 1、2 节的实测由只读调研员从代码与官方目录数出来，带文件与行号）、
> **已核实**（主会话对照原始资料或亲手重跑确认）、**报告值**（调研员查官方文档后报告，带链接）、
> **推断**。

## 1. 墨斗（modou）的 26 条规则与逐条映射（实测）

来源：modou 仓 `src/modou/lint/`。注意该仓工作区有他人未提交的改动，行号基于未提交的版本。

**架构事实**：纯静态、零连库（`engine.py:1-4`）；每条语句用 sqlglot 以 MySQL 方言解析
（`engine.py:168`）；规则是平铺列表（`rules.py:216-515`，没有分组结构）；公共输入只有「单条语句的
语法树 + 阈值」（`engine.py:47-55`），没有表结构——文档因此明确排除了三条需要表结构或流程的规则
（`docs/rules.md:44-49`）。级别三级：error、warning、info（`engine.py:19-21`）。阈值默认 IN 列表
100、偏移 10000、索引数 10（`engine.py:32-34`）。没有自动改写。编号沿用小米 SOAR 的启发式编号。

| 墨斗编号 | 规则名 | 触发条件 | 墨斗级别 | 连弩编号 | 连弩级别 |
| --- | --- | --- | --- | --- | --- |
| ARG.001 | LIKE 前缀通配符 | LIKE 左侧是列、右侧是以 `%` 或 `_` 开头的字面量 | warning | PERF.004 | 警告 |
| ARG.004 | IN (NULL) 恒不为真 | 正向 IN 的列表里有 NULL 字面量 | error | PERF.019 | 严重（永远不为真的形态）|
| ARG.005 | IN 列表元素过多 | IN 列表元素数超过阈值 | warning | PERF.005 | 警告 |
| ARG.006 | 对列判 NULL | IS [NOT] NULL 左侧是列 | info | PERF.018 | 提示 |
| ARG.011 | 负向查询 | NOT IN 或 NOT LIKE | warning | PERF.006 | 警告 |
| CLA.001 | SELECT 无 WHERE | 最外层 SELECT 带 FROM 但无 WHERE | warning | PERF.001 | 警告 |
| CLA.002 | ORDER BY RAND() | 排序表达式是 RAND() | error | PERF.009 | 警告 |
| CLA.003 | 大 OFFSET 分页 | OFFSET 是整数字面量且超过阈值 | warning | PERF.010 | 警告 |
| CLA.015 | UPDATE 无 WHERE | UPDATE 没有 WHERE | error | PERF.002 | 严重 |
| COL.001 | SELECT * | 最外层 SELECT 里出现 `*` | warning | PERF.003 | 警告 |
| COL.002 | INSERT 未指定列名 | INSERT 目标没有列清单 | warning | PERF.027 | 警告 |
| COL.005 | 列缺注释 | 建表语句里有列没有 COMMENT | info | DDL.003 | 提示 |
| COL.013 | TIMESTAMP 列无默认值 | 时间戳列没有 DEFAULT | warning | DDL.018 | 警告 |
| DIS.001 | 疑似多余 DISTINCT | DISTINCT 且投影含 `*` 或名为 id 的裸列 | info | PERF.016 | 提示 |
| FUN.001 | 谓词中对列施加函数 | WHERE、HAVING、JOIN ON 里列被函数或算术包裹 | warning | PERF.007 | 警告 |
| FUN.005 | COUNT(col) 应为 COUNT(*) | COUNT 的参数是裸列 | info | PERF.017 | 提示 |
| JOI.001 | 逗号 JOIN 与 ANSI JOIN 混用 | 同一 SELECT 里既有逗号连接又有带 ON 的连接 | warning | PERF.013 | 警告 |
| KEY.002 | 表无主键/唯一键 | 建表语句没有任何主键或唯一键 | error | DDL.001 | 严重 |
| KEY.005 | 单表索引数过多 | 二级索引数超过阈值 | warning | DDL.011 | 警告 |
| KEY.007 | 主键应为整型 | 主键列类型不在整型族 | warning | DDL.002 | 警告 |
| LCK.002 | INSERT ON DUPLICATE KEY UPDATE | INSERT 带 ON DUPLICATE KEY UPDATE | warning | PERF.028 | 警告 |
| RES.002 | LIMIT 无 ORDER BY | 有 LIMIT 但无 ORDER BY | warning | PERF.011 | 警告 |
| RES.003 | UPDATE/DELETE 带 LIMIT | UPDATE 或 DELETE 带 LIMIT | error | PERF.012 | 严重 |
| SEC.002 | 疑似明文密码列 | 列名命中密码词表、类型是字符族、名字不含 hash 等后缀 | error | DDL.016 | 严重 |
| STA.003 | 索引命名前缀 | 二级索引不以 `idx_` 开头、唯一索引不以 `uk_` 开头 | info | DDL.012 | 提示 |
| SUB.002 | UNION 应为 UNION ALL | 去重的 UNION | info | PERF.015 | 提示 |
| PARSE.001 | （工具命中，不是规则） | 语句解析失败，按语句记录后继续审核其余语句 | warning | PARSE_ERROR | 错误 |

要点：

- **CLA.002 的定级口径不同**：墨斗定为 error，连弩定为警告。连弩的「严重」只给「数据库一定执行
  失败或必然出数据事故」的写法；按随机数排序是性能风险，不是必然事故。
- **ARG.004 的判据需要纠正（已报告 owner，墨斗仓未改）**：墨斗的说明是「IN 列表中出现 NULL 使整个
  条件永假」，按三值逻辑这只对了一半——`x IN (1, NULL)` 在 x = 1 时为真，不满足时得到 NULL 而
  不是假；只有 `x IN (NULL)`（列表里只有 NULL）与 `x NOT IN (…, NULL)` 才永远不为真。实测
  （DuckDB 2.0.1 与 SQLite 3.53.1 的内存库，结果一致）：`1 IN (1, NULL)` 为真、`2 IN (1, NULL)`
  为 NULL、`1 NOT IN (1, NULL)` 为假、`2 NOT IN (1, NULL)` 为 NULL、`1 IN (NULL)` 为 NULL。
  连弩的 PERF.019 按这个口径写：永远不为真的两种形态按严重，正向列表里多余的 NULL 按提示。
- **连弩比墨斗多做的**：目录在时 PERF.003 可以安全修正（展开星号）；墨斗因缺表结构而排除的
  ARG.003（隐式转换）连弩用目录做（PERF.008）。
- **墨斗的三条特有处理**：MySQL 可执行注释与版本条件注释——连弩的解析器本来就把注释内容当代码
  （001 实测）；`DELIMITER` 切分——那是 MySQL 客户端指令，不是 SQL，连弩在命令行层识别并跳过；
  反引号——方言词法轮廓已覆盖。
- **墨斗对引擎的五处接口需求**与连弩的对应：严格与宽松两种解析并给出位置 → 001 的解析契约加
  PARSE_ERROR 继续审核；建表语句的结构提取 → 003 的 `liannu catalog build`；谓词树 → 本变更的
  结构索引；表、别名、库的引用清单 → 003 的名字解析；分词器 → 003 的指纹。

## 2. 孔明（kongming）的分析口径护栏（实测）

来源：kongming 仓 `apps/agent/kongming_agent/`（`sqlsemantic.py`、`sqlprecheck.py`、`sqlamount.py`、
`sqltimebasis.py`、`sqlbridge.py`、`sqlattribution.py`、`schemagraph.py`）。

**输入的数据结构**（`schemagraph.py:18-66`）：表带列、主键、角色、注释；外键只有源与目标的列对，
**没有基数信息**；角色取值 `event`、`amount`、`dimension`、`unknown`，由 API 侧按结构证据推断；
`complete` 是总闸门——图不完整时整套语义校验**全部放行**（`sqlsemantic.py:195-198`）；`known_tables`
区分「召回子图之外的已知表」与「库里不存在的表」。

| 规则 | 触发条件（代码实际判断的内容） | 看不看问句 | 连弩编号 |
| --- | --- | --- | --- |
| EVENT_COUNT_FANOUT | COUNT 的目标表角色是事件表、参数不是 DISTINCT、同一 SELECT 里另有一张表经外键指向它。一对多只凭外键方向判断，不看主键唯一性。确定性改写只在「主键单列、参数恰为主键」时把 COUNT 换成 COUNT(DISTINCT 主键) | 不看 | ANA.001 |
| AMOUNT_TABLE_COUNT | COUNT 的目标表角色是金额表；同一 SELECT 已显式数事件表则命中，否则还要问句点名了相连的事件表才命中 | 第三分支要看 | ANA.004（只做不看问句的分支） |
| AMOUNT_TIME_FOR_EVENT | 按 GROUP BY 的列落表，角色是金额表且列是时间列；本层有事件表则命中，否则要问句点名 | 显式口径放行与第五步要看 | ANA.005（只做不看问句的分支） |
| ATTRIBUTION_BYPASS | 有聚合或分组；另一张表经外键指向维度表且源列被引用；主体到该维度有唯一的默认归属路径而这张表不在路径上；没有主体表按默认路径连过去 | 看点名的路径 | ANA.006 |
| BRIDGE_JOIN_LOSS | 基表是事件或金额表，经内连接到另一张事件或金额表（桥表）；桥表只用在连接条件里；桥表有外键指向维度；基表对该维度恰有一条直连外键 | 点名桥表则放行 | ANA.002 |
| JOIN_KEY_MISMATCH | 连接条件两侧是不同表的限定列，列名不同，没有被外键相连；一侧匹配标识列模式（`id`、`_id`、`_code`、`_no`、`_key`），另一侧匹配描述列模式（`name`、`title`、`description`、`label`、`comment`） | 不看 | ANA.003 |
| AMOUNT_SOURCE_MISMATCH | 问句含交易金额词；本层有事件表且图里有指向它的金额表；SUM 等聚合的列全部来自非金额表 | 强依赖 | ANA.007（只做不看问句的部分） |
| repair_distinct_order | DISTINCT 查询的排序键不在投影里就删掉它 | 不看 | SEM.005 加不安全修正 |
| TABLE_NOT_IN_GRAPH、COLUMN_NOT_IN_GRAPH | 表或列不在图里；图不完整或表在 known_tables 里则放行 | 不看 | SEM.001、SEM.002（003 的完整性三级） |

要点：

- **留在孔明的三条**：SORT_KEYS_MISSING、RANKING_FILTER_MISSING 与「点名放行」「时间口径提示」——
  它们依赖中文问句文本，连弩不接收问句。
- **连弩需要目录补的两样**：表的角色标签（事件表、金额表、维度表）与时间列标记；外键的基数
  （003 的目录结构已有 `cardinality`，可以比孔明更准）。
- **一处口径差异**：孔明图不完整时整套放行；连弩按对象粒度处理（003 的完整性三级）——某张表
  的列完整就查这张表，不受别的表拖累。
- 一条 SQL 在孔明的校验节点里被 sqlglot 解析 5 到 6 次（`graph/semantic_guard.py`、`nodes.py`）；
  连弩一次解析、多个规则共用结构索引（`design.md` D1）。

## 3. 业界规则清单的规模（报告值）

| 工具 | 规则数 | 分组 | 出处 |
| --- | --- | --- | --- |
| SQLFluff | 81 | 12 组：Aliasing 10、Ambiguous 9、Bigquery 1、Capitalisation 5、Convention 13、Jinja 1、Layout 15、Oracle 1、Postgres 2、References 7、Structure 12、Tsql 5 | 调研员用 GitHub 目录与官方文档两路核对一致（https://docs.sqlfluff.com/en/stable/rules.html ） |
| squawk | 约 90 | 不分组，面向 PostgreSQL 迁移安全（锁、重写、破坏兼容）；其中 33 条是「回滚兼容」家族 | 已核实：2026-12-13 核对主分支（v2.75.0，2026-12-06）——`crates/squawk_linter/src/rules/` 下 62 个规则模块，其中 `existing_object_compatibility` 一个模块承载 33 条规则（变更日志 v2.68.0 列出 9 条默认加 24 条可选），其余模块一条规则一个；官方文档页是动态渲染的，命令行取不到清单 |
| Bytebase | 约 60 | 约 10 组 | 前一轮调研员的报告值 |
| 墨斗 | 26 | 平铺，编号沿用小米 SOAR | 实测 |

（规则数先后有 40 条、80 条两个记录，都是不同时期文档页上的数字；以本表的源码核对为准。）

## 4. 先例里值得借的做法（报告值与已知公开做法，apply 阶段补链接）

| 先例 | 做法 | 连弩借什么 |
| --- | --- | --- |
| SQLFluff | 规则可配、有自动修正、修正分安全与不安全（不安全的要加 `--force`） | 修正的两分法（`design.md` D6） |
| squawk | 只看迁移文件；规则围绕「会不会长时间加锁、会不会重写整张表、会不会破坏现有客户端」 | MIG 包的三个主题 |
| gitleaks、trufflehog 一类的密钥扫描 | 规则是一份带编号的「前缀加长度」清单，带测试语料 | CNT.010 到 CNT.012 的做法 |
| Trojan Source 研究（CVE-2021-42574） | 双向控制字符可以让人看到的代码与编译器看到的不一样 | CNT.001、CNT.002 的威胁依据 |

## 5. 调研员指出的「大家都会做、却容易漏」的三点（报告值）

1. **检查与执行不一致**：没有先例在放行产物里带可核对的摘要——由 006 的执行计划承担。
2. **语句文本里的个人信息**：各家只管列权限，不管 SQL 文本里直接写着证件号、手机号——由本变更
   的内容扫描承担。
3. **对抗样本要能自动裁定**：由 010 的对抗项目承担。

## 6. 本机没有、需要 apply 阶段核实的

- 「低区分度列」「没有含义的列名」「占位注释」这几类规则的具体词表，先按小样本定初版，再用
  墨斗的建表语句与孔明的真实查询集调误报。
- 云密钥各前缀的精确长度与前缀清单（各厂商文档）。
- 身份证校验位算法与银行卡校验位算法的官方依据（国家标准与 ISO/IEC 7812-1）。
- 解析器 0.64.0 对 `CREATE PROCEDURE`、`CREATE FUNCTION` 体的语法树形态——决定过程体内部
  是不审核还是审核。
- Unicode 易混淆字符表（`unicode-security` 0.1.3 的 confusables 数据版本）与全角标点范围。
- `adding-serial-primary-key-field` 这个 squawk 规则名只在它 v0.8.0（2021 年）的变更日志里出现过，
  当前主分支的规则目录里没有对应模块；MIG.030 的出处在 apply 阶段换成能对上源码的名字。

## 7. 规则清单复核（已核实，主会话逐条，2026-12-13）

独立审计指出 `rules.md` 里「安全修正」的标注有硬伤，主会话把 216 条逐条过了一遍。

- **修正类别**：复核前安全 42、不安全 11、否 149。有 16 条原先标「安全」，却写不出「改写前后逐行
  等价」的理由：去掉 IN 列表里的 NULL（PERF.019）、布尔比较去掉 `= true`（STY.011，MySQL 的布尔是
  整数，`flag = true` 是与 1 比较）、数字字面量规整（STY.025，改写会改变数值的类型或标度：
  PostgreSQL 里整数相除截断，`1 / 2` 是 0 而 `1.0 / 2` 是 0.5）、双引号字符串换单引号（STY.023，
  `ANSI_QUOTES` 模式下双引号是标识符）、改名类（DDL.012，别处可能按旧名字引用索引）、补显式声明类
  （DDL.031、032、039、MIG.026、MIG.046，补什么取决于库的默认值与意图）、会改变结果的改写
  （PERF.007、017、022、024、034、ANA.008）。其中 PERF.019 没有保义的改法，改成「否」，其余改成
  「不安全」。复核后安全 26、不安全 26、否 150；26 条的等价性依据在 `rules.md` 第 9 节。
- **与 `design.md` 的两处矛盾**：PERF.024（条件从 HAVING 移到 WHERE）与 ANA.008（`NOT IN` 换
  `NOT EXISTS`）在设计的不安全清单里，表里却标「安全」，以设计为准改表。STY.023 的默认级别表里
  是警告、规格写「风格类不高于提示」，降到提示。
- **依赖**：8 条原先没说清靠什么判的规则写明了判据——DDL.010、DDL.014、MIG.037、MIG.048 只看语句
  或同一份文件里的语句序列（特定形态要有目录才判）；DDL.033 依赖方言的类型转换规则；PERF.033 与
  ANA.017 要目录（主键、唯一键、列的类型）。复核后按依赖列统计（202 条非内容扫描规则）：只看
  语句 140 条、方言 40 条、目录 14 条、角色 7 条、目录加方言 1 条。
- **语义包按实测的方言事实收口**（数据在 `003-query-understanding/research.md` 4）：SEM.005 只在
  要求排序列必须出现在选择列表的方言里报（SQLite、DuckDB、ClickHouse 不要求）；SEM.009 在 MySQL 与
  ClickHouse 上数据库并不报错，降为警告；SEM.008 增加方言不支持分组序号的形态。
- **级别**：复核后严重 36、警告 85、提示 80、停用 1。

