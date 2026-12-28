# Tasks

## 1. 核心库

- [x] 1.1 `WorkspaceConfig` 重构：`dialect`/`dialects`/`lint`/`format`/`policy_file`；
  新 `LintConfig`（`disable: Option<Vec<String>>` 保留显式空表语义、
  `thresholds: BTreeMap<PerfThreshold, usize>`）；删 `profile` 与平铺键。
- [x] 1.2 `WorkspaceConfig::merged_over(parent)`：标量近者优先、列表整体替换（按存在性）、
  映射（dialects/thresholds/format 逐字段）逐键合并；单元测试钉规格合并场景。
- [x] 1.3 `WorkspaceConfig::parse(text, file_name)` 单点：YAML（serde_yaml_ng）与 JSON
  按文件名后缀；JSON 重复键拒绝（`duplicate_json_key`）；未知键拒绝沿用
  deny_unknown_fields；YAML 重复键由解析器原生拒绝（测试钉住）。
- [x] 1.4 `FormatOptions` 加 `deny_unknown_fields`（005「未知选项被拒」）。
- [x] 1.5 `gen_contracts` 增 `config`；`contracts_sync` 清单扩容；两个 schema 重生成。

## 2. CLI

- [x] 2.1 工作区根：`--root` > 文件所在 Git 仓库根（向上找 `.git`）> 主目录；
  任何情况不越过主目录。
- [x] 2.2 就近发现：逐目录 `.liannu.yaml` 优先、`.liannu.json` 兜底；配置链近者优先
  级联合并；显式路径时只读那一份。
- [x] 2.3 `liannu lint`：`--root` 旗标；逐文件配置链 → 方言四级确定（旗标 > 首行 >
  路径规则 > 配置默认）+ 配置方言未登记退出 2；`lint.disable`/`lint.thresholds`
  接进 `AdvisoryOptions`。
- [x] 2.4 `liannu format`：按 SQL 文件目录（stdin 用 cwd）取配置 `format` 段为选项基座。
- [x] 2.5 `liannu config`：新发现逻辑 + `--show` 打印合并后的生效配置。
- [x] 2.6 新子命令 `liannu schema config`：输出 `contracts/config.schema.json`（include_str）。
- [x] 2.7 集成测试：规格 009 全部场景（子目录覆盖、不越根、主目录封顶、逐键合并、
  列表替换、拼错键、policy_file 不影响判定、路径匹配方言、重复执行一致、
  schema 八选项）+ lint/format/schema 接线。

## 3. LSP 与编辑器

- [x] 3.1 LSP `config::parse` 委托 `WorkspaceConfig::parse`；serde_yaml_ng 依赖移出 LSP。
- [x] 3.2 LSP 文档格式化选项改读 `config.format`。
- [x] 3.3 VS Code 扩展 `.liannu.yaml` 关联 `contracts/config.schema.json`。

## 4. 文档与收尾

- [x] 4.1 CHANGELOG 批次条目；docs/capabilities、docs/contract 提及面扫描。
- [x] 4.2 HANDOFF：E-1 出账（完成记录）；015-7.3 补可执行验收清单。
- [x] 4.3 全门禁 + 归档。
