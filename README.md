# 连弩 liannu

**liannu** — a SQL security engine that judges every statement before it reaches the database.
连弩：一把弩，一次搭箭，连发十矢——一个内核，十四种方言，多个对外面。

## 这是什么

连弩是一个 SQL 安全引擎：把任意来源的 SQL 语句判成「放行 / 拦截 / 需人工复核」三种结论，
并附带查询理解、优化建议与格式化能力。目标是把「这条 SQL 到底干了什么、能不能放它过去」
变成一个有据可查、可离线复现的判定，而不是靠正则和运气。

- **14 种方言**：PostgreSQL、MySQL 为认证档；SQLite、DuckDB、ClickHouse、SQL Server、
  Hive、Spark、BigQuery、Oracle、Snowflake、Redshift、Databricks、Teradata 全部登记，
  按证据等级给出支持承诺，报告里注明每条结论的证据来源。
- **只读判定**：默认只放行真正的只读语句；藏在 CTE、派生表、子查询深处的数据修改一律拦截，
  判定方向永远倒向安全的一侧（fail-closed）。
- **查询理解**：名字解析、语义事实、数据血缘、语句画像与解释——判定之外还告诉你「为什么」。
- **一个内核，多个面**：Rust 内核库 + 命令行 + MCP 服务 + HTTP 边车 + CI 接入 + 多语言绑定。

## 当前状态

**立项阶段（未开始实现）。** 仓库里现在是完整的立项材料：

```text
openspec/
├── project.md      # 宪法：12 条红线
├── blueprint.md    # 蓝图：一弩十矢、依赖表、决策记录索引
└── changes/        # 11 个变更：001 内核契约 → 011 文档与发布
    ├── research.md # 调研（含官方裁判实测）
    ├── design.md   # 设计决策
    ├── specs/      # 需求规格（555 条要求 / 1000 个场景）
    ├── tasks.md    # 任务清单（431 项）
    └── probe-data/ # 实测证据（可复现）
```

## 立项时的实测数字

- **九种方言按官方裁判逐条裁定**：PostgreSQL pglast、MySQL `PREPARE`、SQLite、DuckDB、
  ClickHouse、SQL Server ScriptDom、Hive、Spark、BigQuery ZetaSQL，合计 1,217 条语句；
- 961 条跨方言只读语句语料，936 条在源方言合法，892 条（95.3%）可被解析；
- 人工标注被官方裁判纠正 17 处，语料与纠偏记录都在 `probe-data/`；
- 格式化双轨走法的对齐率 97.0%；
- Kani 有界模型检查的规模曲线实测：输入的树每深一层，耗时涨 6 到 29 倍——每个形式化证明
  的界与预算据此划定。

以上全部可复现，脚本与命令见
[`openspec/changes/001-foundation/probe-data/README.md`](openspec/changes/001-foundation/probe-data/README.md)。

## 许可证

[Apache-2.0](LICENSE)。
