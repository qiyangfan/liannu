# Proposal

## Why

`http-sidecar` 已要求 `/v1/check`、`/v1/guard`、`/v1/lint`、`/v1/format`、`/v1/analyze`、`/v1/interpret`、`/v1/explain`、`/v1/lineage` 与对应 CLI 操作逐字节一致；当前服务缺少其中四条路由，CLI 也没有 `liannu lint` 子命令。036 已把这处漂移留给独立裁决；现裁决补齐四条路由并恢复 lint CLI 操作，使实现符合已有契约。

## What Changes

- 补齐 `POST /v1/guard`、`POST /v1/lint`、`POST /v1/format`、`POST /v1/lineage`。
- 增加 `liannu lint` CLI 操作，按现有 `lint-cli` 契约处理标准输入与文件、方言、失败线和迁移 profile。
- 补足 parity 必需的既有 CLI 契约：guard 的主体属性输入、format 的结构化 JSON 与范围输入、lineage 的目录输入。
- HTTP 请求以内联 JSON 传入策略、目录和主体属性，不读取调用方文件路径；四条路由与对应 CLI 操作共用同一库行为及规范 JSON 序列化。
- 增加四条路由及 CLI 对应行为的回归测试，并同步 HTTP 能力说明。

## Non-goals

- 不修改 `http-sidecar`、`guard-cli`、`lint-cli`、`formatter-cli` 或 `lineage` 的既有行为契约；本 change 是实现对既有契约的补齐，因此显式设置 `skip_specs: true`。
- 不新增 SQL 执行接口、数据库连接、HTTP 状态语义或新的判定规则。
- 不改动 MCP、非 SQL 模型路由及其契约。

## Capabilities

### New Capabilities

无。相关行为已由现有能力规格定义。

### Modified Capabilities

无。此 change 只补齐实现，不改变规格要求。

## Impact

- HTTP 服务：`crates/liannu-server/src/main.rs`。
- CLI：`crates/liannu-cli/src/lib.rs` 与相应 CLI 测试。
- HTTP 路由测试：`crates/liannu-server` 测试。
- 能力说明：`docs/capabilities.md`。
- 不增加依赖，不改变序列化契约或版本号。
