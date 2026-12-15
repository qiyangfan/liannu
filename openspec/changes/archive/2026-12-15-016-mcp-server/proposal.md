# 016 MCP 服务骨架与官方注册表上架

## Why

007 立项时 MCP 骨架的唯一阻塞是官方 Rust SDK：rmcp 3.14.0 已于 2026-12-14 上架 crates.io（MSRV 1.88、Apache-2.0、实现 MCP 2026-07-28 规范），阻塞解除。owner 已授权骨架实现与官方注册表（registry.modelcontextprotocol.io）上架。AI 代理在执行 SQL 之前调用连弩是「AI 时代的 SQL 关卡」最直接的产品面——11 个只检查不执行的工具， refusal 是正常结果。

## What Changes

- `liannu-cli` crate 增 rmcp 3.14.0 依赖与 `liannu mcp` 子命令（stdio 传输）；tokio 只进 liannu-cli 依赖树，核心库 `liannu` 零 IO 面与 wasm 编译证明不动；MCP 工具复用 007 1.1 已交付的服务函数层（与 HTTP 边车同源）
- 11 个工具（check_sql、guard_sql、lint_sql、format_sql、explain_sql、lineage_sql、analyze_sql、list_dialects、list_rules、get_default_policy、validate_policy）：`inputSchema`/`outputSchema` 由 schemars 从契约类型派生（与 contracts 单一来源同构）；`structuredContent` 返回契约 JSON，`content` 含英文摘要 + 同一份 JSON 文本
- 错误形态按规格：用法错误走 `isError` 工具结果（不回显 SQL、不含堆栈），输入超限走正常结果（verdict=ERROR 的报告）；参数不能引用文件路径（失败用例先行：绝对/相对/file:// 形态）
- 输入上限与并发限速（规格「输入上限与限速」两场景）；stdout 只跑协议、日志进 stderr、默认不记 SQL
- Streamable HTTP 传输（rmcp streamable-http）：`Origin` 校验、默认只绑定本机、显式参数才对外
- 发布工程：新版本（crates.io `liannu 2.1.0`，README 含**可见**的 `mcp-name: io.github.qiyangfan/liannu` 行——注册表 cargo 校验器探测 crates.io README，HTML 注释会被剥离）；`server.json`（`registryType: cargo` + `identifier: liannu` + `packageArguments: ["mcp"]`，description ≤100 字符，版本与 crate 同步）；`mcp-publisher` GitHub 认证（`io.github.qiyangfan/*` 命名空间）→ `validate` → `publish`
- ADR-0076 追加 `docs/adr/ADR-0040-integrations.md`（rmcp 采纳与 tokio 边界、子命令分发形态、注册表条目与命名空间）

## Capabilities

### New Capabilities

（无——mcp-server 能力域在 007 已立项，本 change 是对其的实现交付。）

### Modified Capabilities

- `release-engineering`：新增 1 条 requirement（MCP 官方注册表为发布渠道之一：server.json 形态、版本同步、可见 mcp-name 所有权令牌）

## Impact

- `liannu-cli` 依赖树增 rmcp 3.14（+tokio/tokio-util）；`cargo tree` 门禁确认核心库不受影响
- 发布面：crates.io `liannu 2.1.0`（服务函数面零变化，只增子命令）；MCP 注册表新增 `io.github.qiyangfan/liannu` 条目
- 全部门禁通过才上传（既有规格红线）；发布与上架动作记 `docs/release-auth-log.md`

## Non-goals

- 资源与提示模板（007 2.6 持续项）、执行类工具（规格红线，永不）、数据库确认侧（007 5.x 随 liannu-verify 另行）——本 change 只交付规格中骨架与传输两节的可观察行为
