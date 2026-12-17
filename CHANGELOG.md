# 变更日志

## 3.0.0（2026-12-16 起，未发布）

### 010 保障批次：名字折叠与 CTE 可见性修复

- **名字折叠改 ASCII 口径（KP-05）**：`allow_key`、名字解析（name_key/CTE 匹配）、
  策略清单成员侧、adapt/profile 的 CTE 判定统一改为 ASCII 折叠——Unicode 折叠会让
  İ(U+0130，展开两字符)、开尔文 K(U+212A，折成 k) 与 ASCII 名撞键误匹配。Kani 形式化
  证明同步收敛为纯函数切口（2026-12-17 owner 拍板，口径见 formal-verification 规格）。
- **CTE 可见性引号感知**：CTE 定义/引用携带引号形态，按目录大小写策略匹配——目录区分
  大小写时全精确（ClickHouse/MySQL 实测语义），否则未引号折叠、引号原文（PostgreSQL
  实测语义）；此前「一律折叠不看引号方言」会错误解析 CTE 遮蔽。

### 018：查询计划审计（破坏性 API 迁移）

- **`explain` → `interpret`**：旧语义解释报告（契约 `explain/1`）整体迁移为
  `interpret`（契约 `interpretation/1`）；`explain` 让位给查询计划分析（契约
  `query-plan-analysis/1`）。旧语义名称不留兼容别名（迁移表见 `docs/versioning.md`；
  ADR-0081）。
- 新增查询计划分析：调用方提供计划载荷（信封 dialect/format_id/product_version/
  source_kind/payload），14 种登记方言各至少一种官方格式轮廓（静态注册、版本门控），
  发现编号 `PLAN.001`–`.005`（ADR-0080）。计划发现不进 `advisories`、不改变
  `report.verdict`；BLOCKED 状态表示需复核，不是安全拦截。
- 接口面：CLI `interpret`/`explain` 子命令；MCP 工具 11 → 12（`interpret_sql`、
  `explain_plan`）；HTTP `/v1/interpret`、`/v1/explain`；C ABI 2（`liannu_interpret`、
  `liannu_explain`、`liannu_abi_version`；cbindgen 生成头文件入库）；LSP 显式
  `liannu/explainPlan`；VS Code 五命令（解释 SQL / 分析查询计划 / 查看血缘 / 检查
  文件 / 切换方言 + 复制血缘源码兜底）；演练场计划面板（载荷不进分享链接）。
- 计划语料：`corpus/plans/` 冻结 31 份样例（含 14 方言全覆盖与 ERROR/混格式对照），
  Rust/CLI/Python/Node/WASM 回放逐字节一致。

### 017：性能风险审核（破坏性 Rust API 批次）

#### Rust API：主版本（破坏性）

新增公开结构体字段使外部调用方的结构体字面量构造不再编译（Cargo SemVer 口径），核心库
与全部 Rust 包按 `3.0.0` 主版本发布。迁移说明：

- `advisory::RuleMetadata` 新增 `requires_column_completeness`、`requires_index_completeness`
  两个依赖标记（列完整 / 索引完整）。
- `advisory::Advisory` 新增 `location: Option<Span>`（可信源码范围；取不到时省略）。
- `advisory::AdvisoryOptions` 新增 `perf_thresholds: BTreeMap<PerfThreshold, usize>`
  （性能阈值覆盖；枚举键序列化名即 PERF 编号）。
- `catalog::Table` 新增 `indexes: Vec<IndexDefinition>` 与 `indexes_complete: bool`
  （索引元数据；缺省不完整）。
- 构造上述类型的调用方补 `..Default::default()`（AdvisoryOptions）或补显式字段值。
- 约束升级：`AdvisoryOptions::perf_thresholds` 的值类型为 `usize`（负数在反序列化即拒）。

### JSON 契约：兼容演进（各契约主版本不变）

JSON 与 Rust API 版本相互独立（版本政策见 `docs/versioning.md`）：

- 审核契约 `advisory/1`：新增可选字段 `location` 与可选阈值表，主版本不变；旧 JSON 可读。
- 目录契约：新增可选字段 `indexes` / `indexes_complete` / 索引定义，主版本不变；
  旧目录 JSON 缺省按索引信息不完整处理；目录摘要会因索引数据改变。
- 规则清单：总内置规则 216 → 217 条；PERF 输出编号 39 个（`.007` 空出），CNT 输出
  编号 14 个（`.010`/`.014` 随合并空出）。`v2.0.0` 已发布的 PERF.001–.004 与
  CNT.001–.004 含义不变；004 规划清单里冲突的旧编号迁移到 PERF.039/.040、CNT.015/.016，
  交叉映射见 `docs/rules.md` 第 9 节。
- 判定报告（report）、策略（policy）契约结构不变；审核结果只进 `advisories`，
  不改变 `report.verdict` 与 `report.findings`。

### 新能力

- 性能包 39 个静态风险规则（PERF.001–.006、.008–.040）：结构线索可定位（params 带观测值
  与阈值）、可解释；不连接数据库、不执行 SQL、不读执行计划，不输出「慢/不慢」结论。
- 目录索引元数据（索引名、唯一性、方法、key parts、前缀长度）与完整性标记；分片合并
  完整性取逻辑 AND。
- 审核 skipping 契约：依赖列完整 / 索引完整的规则（PERF.008/.016/.018/.023/.031/.033）
  在输入不完整时逐条进 `skipped_rules`（原因 `columns_complete` / `indexes_complete`）。
- 审核语料（`corpus/advisory/`）与 Rust / Node / WASM / Python 全入口回放。

### 兼容基线记录

- `v2.0.0` 运行时 PERF.001（SELECT 星号）、PERF.002（无行数上限）的触发实现从全文子串
  改为按查询块结构判定；编号含义不变（查询块无行数上限 / 投影含星号），词面干扰
  （注释、字符串里的 `limit` / `select *`）不再误判。
- 注册表此前只登记 30 条元数据，本版本补齐到 217 条；未实现的包（DDL/MIG/STY/ANA）
  只登记元数据，检查实现随各自域的后续变更交付。
