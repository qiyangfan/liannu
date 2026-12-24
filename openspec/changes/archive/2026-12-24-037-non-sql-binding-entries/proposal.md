# Proposal

## Why

032–035 的四个模型契约已有 CLI 与常驻服务面（036），缺库绑定面：AI 应用直连（Python——孔明的接入面；JS 生态——Node/WASM 覆盖应用与边缘）。四个绑定面的接线形状一致（每模型一个方法、契约生成的类型桩、逐字节一致回放），集中一个变更写一次评一次。语言绑定同属一个域（ADR-0044），捆绑一个变更符合既有域划分。

## What Changes

- `python-api`（MODIFIED）：接口面新增 mongo、es、redis、milvus 四个调用，接收模型请求 JSON 与显式来源声明，返回带类型标注的递归冻结 `ModelEnvelope`；类型声明位于 `python/liannu/__init__.pyi`。
- `python-binding`（MODIFIED）：「Python 接口与契约一一对应」的对应清单扩展到四个模型调用；纯计算期间不占解释器锁、序列化与其他入口一致照用。
- `node-binding`（MODIFIED）：八个操作 → 十二个，新增四个模型调用；同步文本/对象方法与线程池异步文本方法成组，异步结果与同步文本结果逐字节一致；声明文件由 napi 生成照用。
- `wasm-binding`（MODIFIED）：方法面与 Node 包保持相同（十二个）；导入表白名单不变（仍只有绑定生成器胶水函数）；四个运行时逐字节一致照用。
- 一致性验证扩展：Python 真引擎验证、Node/WASM 语料回放覆盖四个模型。

## Non-goals

- 不动 C/JVM/Go 绑定：同 036 的裁决（C ABI 接口清单是 008 既有裁决的 SQL 面；非 SQL 模型直接暴露属新 ABI 裁决，本变更不携带）。
- 不新增异步/流式语义：沿用各绑定既有的同步+异步（Node）与 GIL 释放（Python）模式。
- 不做浏览器端 UI 或 playground 集成：web-playground 是独立域，模型面板属独立裁决。
- 不定发布版本号。

## Capabilities

### New Capabilities

（无——本变更只把 032–035 的模型契约接到既有绑定面，不改行为契约。）

### Modified Capabilities

- `python-api`: 接口面与类型桩要求扩展到四个模型调用。
- `python-binding`: 接口与契约一一对应清单扩展。
- `node-binding`: 操作清单 8 → 12 及同步/异步要求扩展。
- `wasm-binding`: 方法面与 Node 包同步扩展，导入表白名单约束照用。

## Impact

- `crates/liannu-python`、`python/liannu`、`crates/liannu-node`、`crates/liannu-wasm`：新增四方法与类型桩。
- `contracts/`：Rust 类型生成的 JSON Schema 与 TypeScript 契约照用；Python `__init__.pyi` 随门面实现维护。
- 测试：Python 回归、`node --test` 回放、`import_guard` 扩展。
- 依赖：031、032、033、034、035 全部先行；与 036 无相互依赖（服务面与绑定面独立接线）。
