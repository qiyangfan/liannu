# query-plan-analysis Specification

## Purpose

分析调用方已经取得的数据库查询计划，按方言和格式版本提取可核实的访问路径与运行统计，提供独立于静态 SQL 审核和安全判定的性能风险线索。

## Requirements

### Requirement: 接收 14 方言显式标记的计划输入

计划分析 SHALL 接收方言、格式标识、必要的产品/格式版本、来源类别与计划载荷；SHALL 为 PostgreSQL、MySQL、SQLite、DuckDB、ClickHouse、Oracle、SQL Server、Snowflake、BigQuery、Redshift、Hive、Spark、Databricks、Teradata 各提供至少一种官方文档支持的输入格式。

#### Scenario: 解析已登记方言的官方格式

- **GIVEN** 输入包含所选方言已登记且版本已验证的计划格式
- **WHEN** 调用计划分析
- **THEN** 使用该方言专属格式解析器处理载荷，并在报告中回显方言、格式标识与来源类别

#### Scenario: BigQuery 使用作业计划输入

- **GIVEN** BigQuery 作业统计 JSON 中含 `queryPlan`
- **WHEN** 调用计划分析
- **THEN** 把该来源标为运行后计划，不将其描述为离线 EXPLAIN 估算

#### Scenario: 同一产品的估算和实测格式独立识别

- **GIVEN** DuckDB 或 ClickHouse 以显式格式 ID 提交估算计划 JSON、ANALYZE 计划 JSON 或 profiling JSON
- **WHEN** 调用计划分析
- **THEN** 只按对应格式轮廓解析，正确区分估算与实测字段，不因 JSON 语法相同而互相套用解析器

#### Scenario: ClickHouse 索引分析要求采集条件声明

- **GIVEN** ClickHouse 计划含索引过滤的 parts/granules 统计，但未声明满足官方要求的采集设置
- **WHEN** 调用计划分析
- **THEN** 保留来源节点事实，但不据此产生扫描范围发现

#### Scenario: Hive 元数据 JSON 不作为查询计划

- **GIVEN** Hive `AUTHORIZATION` 或 `LOCKS` 模式产生的 JSON 元数据
- **WHEN** 调用计划分析并将其声明为查询计划
- **THEN** 返回不支持的格式错误，不将授权实体或锁信息解释为执行计划

#### Scenario: Teradata 静态 XML 与动态计划来源区分

- **GIVEN** Teradata 官方静态 EXPLAIN XML，或标记为动态来源的计划
- **WHEN** 调用计划分析
- **THEN** 静态 XML 只按对应 XML 格式轮廓解析；动态来源保留其来源标记，不伪装成静态估算计划

#### Scenario: 格式不靠方言猜测

- **GIVEN** 计划格式标识与方言不匹配，或产品/格式版本没有受支持的解析轮廓
- **WHEN** 调用计划分析
- **THEN** 返回 `status=ERROR` 与稳定输入错误码，不回退到其他方言解析器

### Requirement: 计划分析只处理调用方提供的数据

核心计划分析 SHALL 只解析内存中的计划载荷，SHALL NOT 连接数据库、发出 SQL、执行 SQL、访问文件、网络、环境变量或进程；计划里的实测数据 SHALL 标明是调用方提供的运行后证据。

#### Scenario: 提交 ANALYZE 生成的计划

- **GIVEN** 调用方提交数据库已生成的 `EXPLAIN ANALYZE` 计划
- **WHEN** 连弩解析计划
- **THEN** 只分析提交的载荷，并标明实际统计来自外部计划；连弩不再执行该 SQL

#### Scenario: 未提供计划载荷

- **GIVEN** 只提供 SQL 文本而没有计划
- **WHEN** 调用计划分析
- **THEN** 返回 `status=ERROR`，不连接数据库或自动生成计划

### Requirement: 保留估算、实际统计与来源边界

计划报告 SHALL 分别保存估算值、实际值、循环次数、成本、时间、扫描量、分区与 spill 等源格式明确提供的事实；SHALL NOT 将优化器成本换算成耗时，或把不同方言的成本单位互相比大小。

#### Scenario: 估算计划不生成实测耗时

- **GIVEN** PostgreSQL JSON 估算计划只含 `Plan Rows` 与 `Total Cost`
- **WHEN** 解析计划
- **THEN** 保留估算行数与成本，不生成实际行数或耗时字段

#### Scenario: 实际计划保留两类行数

- **GIVEN** 计划节点同时含 estimated rows 与 actual rows
- **WHEN** 解析计划
- **THEN** 将两者分别保留在同一来源节点下，不覆盖或折算成一个数值

### Requirement: 扫描风险只陈述计划明确选择的访问路径

`PLAN.001` SHALL 仅在方言格式明确证明访问路径或计划扫描范围时报告扫描事实；格式只提供编译期上界时，发现 SHALL 明确限定为计划范围而非实际读取量。扫描发现 SHALL NOT 断言 SQL 必然慢、未使用索引或应当改写。

#### Scenario: 明确的全表扫描节点

- **GIVEN** MySQL JSON 计划节点的访问类型为 `ALL`
- **WHEN** 分析计划
- **THEN** 产生 `PLAN.001`，说明该访问节点选择了全表扫描

#### Scenario: 仓库扫描节点不能推成全表扫描

- **GIVEN** BigQuery 计划含表读取阶段，但没有总分区数、扫描范围或全量读取证据
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.001`，只保留可直接确认的读取阶段信息

#### Scenario: 编译期分区范围不声称实际读取量

- **GIVEN** Snowflake 计划含 `partitionsAssigned` 与 `partitionsTotal`，且两者相同
- **WHEN** 分析计划
- **THEN** 只报告编译期未剪枝的计划分区范围，并注明这是实际读取量的上界，不声称运行时读取了全部分区

#### Scenario: 合理扫描也只按事实报告

- **GIVEN** 小表的计划选择顺序扫描
- **WHEN** 分析计划
- **THEN** 报告访问路径事实，不宣称该查询必然慢或安全结论被拦截

### Requirement: 索引结论必须由计划中的候选与选择字段共同证明

`PLAN.002` SHALL 仅在输入明确同时给出非空候选索引集合与空的已选索引时，报告该节点的候选索引未被优化器选中；SHALL NOT 把扫描节点、缺失目录项或没有索引字段解释为索引失效。

#### Scenario: 候选索引未被选中

- **GIVEN** MySQL 计划节点的 `possible_keys` 非空且 `key` 为空
- **WHEN** 分析计划
- **THEN** 产生 `PLAN.002`，限定为该节点及该次计划

#### Scenario: 计划选择了候选索引

- **GIVEN** MySQL 计划节点的 `possible_keys` 与 `key` 均指向一个索引
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.002`

#### Scenario: 计划没有候选索引字段

- **GIVEN** PostgreSQL 计划只有 `Seq Scan` 节点，且没有完整索引目录输入
- **WHEN** 分析计划
- **THEN** 不推断候选索引未被选中或数据库缺少索引

### Requirement: 估算偏差与落盘风险使用可核实的实际字段

`PLAN.003` SHALL 只比较可可靠配对的同一计划节点之估算与实际行数，并按调用方显式配置的比例阈值触发；该阈值 SHALL 位于共享计划输入中，由所有入口原样传递；`PLAN.004` SHALL 只在计划明确标明磁盘 spill 且数值大于零时触发。

#### Scenario: 同一节点偏差超过配置阈值

- **GIVEN** 同一节点的估算行数为 10、实际行数为 200，配置偏差阈值为 10 倍
- **WHEN** 分析实际计划
- **THEN** 产生 `PLAN.003` 并分别保留两个原始行数

#### Scenario: 缺少实际行数时不比较偏差

- **GIVEN** 一个只有 estimated rows 的计划
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.003`

#### Scenario: 明确报告磁盘 spill

- **GIVEN** 一个实际计划节点报告 spill bytes 大于零
- **WHEN** 分析计划
- **THEN** 产生 `PLAN.004` 并保留 spill 数值与单位

#### Scenario: 无 spill 证据时不推测

- **GIVEN** 计划未提供 spill 字段
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.004`

### Requirement: 优化器建议保持其来源身份

`PLAN.005` SHALL 只转述计划载荷中明确存在的 missing-index recommendation；SHALL 标记该内容来自数据库优化器，不将其表述为连弩根据扫描路径推导出的建索引指令。

#### Scenario: 计划显式提供缺失索引建议

- **GIVEN** SQL Server Showplan XML 含优化器 `MissingIndexes` 建议
- **WHEN** 分析计划
- **THEN** 产生 `PLAN.005` 并标明建议来自输入计划

#### Scenario: 计划没有优化器建议

- **GIVEN** SQL Server Showplan XML 不含 `MissingIndexes`
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.005`

### Requirement: 计划报告表达完整度、结果状态与输入错误

报告 SHALL 含 `status`（PASS、BLOCKED、ERROR）、`completeness`、方言、格式与版本来源、计划类别、发现项、`skipped_rules` 及可核实节点事实；来源类别 SHALL 标为调用方提供且未验证，除非格式本身能确定；BLOCKED 表示需要复核或解析不完整，不表示 SQL 安全判定被拦截；ERROR SHALL 含稳定错误码且不得伪装成无发现的 PASS。

#### Scenario: 完整计划没有发现项

- **GIVEN** 格式受支持、所有节点可解析且未命中计划风险
- **WHEN** 分析计划
- **THEN** 返回 `status=PASS`、完整度为 complete、发现项为空

#### Scenario: 未知节点保留并标记不完整

- **GIVEN** 受支持格式中的计划树含未知操作符节点
- **WHEN** 分析计划
- **THEN** 保留未知节点类型，返回 `status=BLOCKED` 与 partial 完整度，不因跳过节点而返回 PASS

#### Scenario: 风险发现要求复核但不改安全判定

- **GIVEN** 完整计划命中 `PLAN.001`
- **WHEN** 分析计划
- **THEN** 返回 `status=BLOCKED` 并保留该发现；该状态不代表 SQL 被安全规则拦截

#### Scenario: 来源类别标记为未验证

- **GIVEN** 调用方提交并声明为 actual 的计划载荷，格式本身不含 actual 标记
- **WHEN** 分析计划
- **THEN** 报告标记来源类别为调用方声明且未验证，不宣称连弩验证过执行来源

#### Scenario: 未配置估算偏差阈值

- **GIVEN** 计划含同节点 estimated/actual rows，但没有配置 `PLAN.003` 的比例阈值
- **WHEN** 分析计划
- **THEN** 不产生 `PLAN.003`，并在 `skipped_rules` 说明未配置触发阈值

#### Scenario: 格式错误与输入超限

- **GIVEN** 计划载荷格式损坏，或超过配置的字节、嵌套深度、节点数上限
- **WHEN** 分析计划
- **THEN** 返回 `status=ERROR` 与相应错误码，不输出部分载荷作为成功报告

### Requirement: 计划分析输出精确且跨入口一致

所有入口 SHALL 调用同一计划分析实现并输出相同的 `query-plan-analysis/1` JSON；小数成本、时间与行数以精确十进制字符串表示，报告 SHALL 不包含原始载荷或 SQL 文本，排序与序列化 SHALL 确定。

#### Scenario: 同一计划在各入口一致

- **GIVEN** 同一方言、格式版本、来源类别、计划载荷与（可选的）`PLAN.003` 阈值
- **WHEN** 分别经 Rust、CLI、语言绑定、MCP 与 HTTP 入口分析
- **THEN** 规范 JSON 逐字节一致

#### Scenario: 同一输入重复分析

- **GIVEN** 同一计划输入
- **WHEN** 重复分析并序列化
- **THEN** 两份结果逐字节相同且不含原始载荷

### Requirement: 计划报告状态映射到命令退出码

CLI SHALL 以 0 表示 PASS、1 表示 BLOCKED、2 表示用法或输入错误；PASS 仅表示已支持的计划未命中当前规则，不构成 SQL 安全或性能保证。

#### Scenario: 三态退出码

- **GIVEN** 分别输入无发现的有效计划、有风险发现的有效计划、损坏的计划
- **WHEN** 执行 `liannu explain`
- **THEN** 退出码依次为 0、1、2，且分别输出 PASS、BLOCKED、ERROR
