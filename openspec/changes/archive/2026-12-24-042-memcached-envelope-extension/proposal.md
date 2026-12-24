# Proposal

## Why

2026-12-24 全谱系重裁（blueprint 15.4 在档）把 Memcached 列为 P2 末位收录：KV 缓存双雄的存量对称面（Redis 已收 034），文本协议命令面比 Redis 更小，危险面 flush_all 与 FLUSHALL 同构，AI 改造存量双缓存系统正是关卡的主场景。非 SQL 模型唯一允许共享的证据外壳承载在封闭模型枚举上——Memcached 变体不入枚举，043 的模型契约无处挂载，入口面（044/045）也接不了。

## What Changes

- `ModelKind` 封闭枚举新增 `Memcached` 变体（序列化名 `memcached`）；「枚举外模型值一律拒绝」的 fail-closed 语义照用，未知值行为不变。
- `contracts/` 外壳 JSON Schema 重生成（生成物入库）；契约同步守卫断言扩展；TS/Java/Go 类型桩同源再生成。
- 外壳门禁零放松：五类白名单、结论三态、数值仅整数、确定性序列化全部照用，本变更不新增也不修改任何外壳字段。

## Non-goals

- 不定义 Memcached 负载结构（输入形态、命令登记表、拦截码、语料族）——那是 043 的内容；本变更只把壳扩到第五个模型。
- 不接任何入口：CLI 子命令随 043，MCP/HTTP 随 044，绑定随 045。
- 不动 SQL 主干与既有四模型契约；不新增 ADR 文件（裁决增补到 ADR-0087 篇末）。
- 不定发布版本号。

## Capabilities

### New Capabilities

（无——外壳字段与门禁不变，本变更只扩封闭枚举。）

### Modified Capabilities

- `multi-model-envelope`: 来源身份的封闭模型枚举扩入 `memcached`，验收场景随增。

## Impact

- `crates/liannu/src/envelope`：`ModelKind` 变体与对应序列化/展示映射。
- `contracts/`：外壳 JSON Schema 重生成；`contracts_sync` 断言更新。
- TS/Java/Go 类型桩：随契约同源再生成（既有 types_sync 守卫验证）。
- `corpus/envelope`：memcached 外壳样例随 043 的负载契约冻结后一并补入（本变更不产负载形态，不留占位样例）。
- 对外契约提示：`ModelKind` 是冻结契约的公开封闭枚举，扩变体对下游可见（墨斗 modou 走 check JSON 契约）；收录决策与影响面在 blueprint 15.4 与本次重裁中由 owner 确认。
- 依赖：043（模型契约）依赖本变更；044/045 依赖 043。
