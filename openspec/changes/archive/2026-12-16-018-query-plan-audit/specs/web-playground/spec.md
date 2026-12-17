# Spec Delta

## MODIFIED Requirements

### Requirement: 全部计算在浏览器里完成

演练场 SHALL 是纯静态站；SQL 判定、静态审核、语义解释与计划分析均由浏览器里的 WASM 完成；SHALL NOT 把输入 SQL、计划载荷、策略或目录发送到任何服务器。

#### Scenario: 没有外联请求

- **WHEN** 加载演练场并操作全部功能，同时记录全部网络请求
- **THEN** 只有加载静态资源的请求，没有任何携带 SQL、计划载荷、策略或目录的请求

### Requirement: 四个面板与方言、策略选择

演练场 SHALL 提供 SQL 编辑器、方言选择、策略编辑与五个结果面板：判定与静态审核、格式化差异、语义解释、查询计划分析、血缘图。

#### Scenario: 一次完整体验

- **GIVEN** 选择 PostgreSQL 方言，输入 `SELECT * FROM orders`，策略里禁止函数 `pg_sleep`
- **WHEN** 查看判定、格式化、语义解释与血缘面板
- **THEN** 判定面板显示通过；格式化面板显示排版差异；语义解释面板显示通过理由；血缘面板显示读取的表 `orders`

#### Scenario: 粘贴计划并分析

- **GIVEN** 选择 PostgreSQL 方言并粘贴有效的 `postgres-json` 计划
- **WHEN** 查看查询计划分析面板
- **THEN** 输出与 `@qiuyefei/liannu-wasm` 对同一输入的 `query-plan-analysis/1` 结果逐字节相同

#### Scenario: 改方言结果跟着变

- **WHEN** 把同一条带反引号表名的 SQL 在 MySQL 与 PostgreSQL 之间切换方言
- **THEN** 判定面板的结果随之变化，与命令行对同一输入的结果一致

### Requirement: 可分享的只读链接

演练场 SHALL 能把当前 SQL、方言与策略编码进地址片段，生成只读链接；计划载荷 SHALL NOT 自动写入分享链接；打开链接 SHALL 还原 SQL、方言、策略与相应 SQL 面板结果，计划面板初始为空。

#### Scenario: 分享链接不包含计划载荷

- **GIVEN** 输入 SQL、策略与一份含计划元数据的计划载荷
- **WHEN** 生成只读链接并检查地址片段
- **THEN** 地址只含 SQL、方言与策略，不含计划载荷或其节点数据

#### Scenario: 分享链接

- **GIVEN** 一份只含 SQL、方言与策略的分享链接
- **WHEN** 在新的浏览器上下文打开
- **THEN** SQL 面板结果与原来相同，计划分析面板为空
