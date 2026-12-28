# Proposal

## Why

评审 2026-12-27 E-1 登记：config-file（009 归档规格）要求的面大于实现——规格是
owner 已批准的契约（015 现代化时还补了 `dialects` 键），实现欠账而非设计过时。
当前实现只有「就近找一份 `.liannu.json` 解析」，规格要求的级联合并、YAML 主形态、
CLI 审核命令按配置方言（含路径匹配）、lint 停用清单与阈值、`liannu schema config`
导出全部缺失；B-7 结构单点（`liannu::config::WorkspaceConfig`）已就位，欠的是特性面。
另修一处顺手违反 005 规格的点：`FormatOptions` 未拒未知选项键（005「未知选项与
越界取值一律被拒」）。

## What Changes

- `config-file`（MODIFIED 就近发现）：登记 `.liannu.json` 为 009 初版实现留存的
  等价形态（`.liannu.yaml` 优先）；其余需求按规格补实现，不改规格。
- CLI 就近发现升级：从文件所在目录向上收集配置链到工作区根（`--root` > Git 仓库
  根 > 主目录，任何情况不越过主目录），标量与列表近者优先、映射逐键合并。
- `liannu lint` 消费配置：方言确定顺序 = `--dialect` > 首行声明 > 配置路径规则
  （逐文件按所在目录取配置链）> 配置默认方言；`lint.disable` 进审核停用清单、
  `lint.thresholds` 进性能阈值覆盖；配置方言未登记按用法错误（退出 2）。
- `liannu format` 消费配置 `format` 段（八个排版选项，005 契约默认值兜底）。
- 新子命令 `liannu schema config`：导出由 `WorkspaceConfig` 类型派生的
  `contracts/config.schema.json`（gen_contracts 生成 + contracts_sync 守卫）。
- `WorkspaceConfig` 结构对齐规格场景：嵌套 `lint`（`disable` / `thresholds`）与
  `format` 段；删除无消费方的 `profile` 与平铺 `keyword_case`/`line_width`/
  `disabled_rules`（4.0.0 未发布，零破坏窗口内完成）。
- 解析单点进核心库：`WorkspaceConfig::parse(text, file_name)`（YAML/JSON 按文件名），
  JSON 重复键拒绝（复用 `duplicate_json_key`），LSP 与 CLI 共用；`serde_yaml_ng`
  依赖随单点移入核心库。
- 编辑器消费：VS Code 扩展把 `contracts/config.schema.json` 关联到 `.liannu.yaml`。

## Non-goals

- 不动 check/guard 的「方言必填」面（cli 规格钉死，config 只进审核命令 lint）。
- 不动 MCP 工具面（config-file 规格未要求 MCP 暴露 schema）。
- 不做 LSP 侧配置级联（015 的显式 `--config` 装载口径不变）。
- 不动冻结语料与判定内核（配置只影响入口取参，判定路径零变化）。

## Capabilities

### New Capabilities

（无——全部是对 config-file 归档规格的欠账补齐。）

### Modified Capabilities

- `config-file`：就近发现登记 `.liannu.json` 等价形态；实现补齐其余全部需求。

## Impact

- `crates/liannu`：config.rs 重构 + parse/merge + serde_yaml_ng 依赖；FormatOptions
  加 deny_unknown_fields；gen_contracts 增 config.schema.json（format-options 随
  additionalProperties 变化重生成）。
- `crates/liannu-cli`：发现/合并/工作区根、lint/format/config/schema 四处接线与测试。
- `crates/liannu-lsp`：parse 委托核心库；format 段字段迁移。
- `editors/vscode`：config schema 关联。
- 文档：CHANGELOG、HANDOFF（E-1 收敛出账；015-7.3 验收清单补细）。
