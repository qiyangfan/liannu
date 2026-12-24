# Design

## Context

四个绑定面的接线形状一致：每模型一个方法/一对方法，契约生成的类型桩自动覆盖，语料回放扩展到各入口。Python 是孔明的接入面（3.0.2 刚补过 guard_with_catalog 族入口，模式成熟）；Node/WASM 共享 `_text`/Value 方法对模式与导入表白名单门禁。C/JVM/Go 不动（proposal 已述裁决）。

## Goals / Non-Goals

**Goals:**

- Python：pyo3 方法 + 薄门面 + `.pyi` 类型桩 + 真引擎回归。
- Node/WASM：napi/wasm-bindgen 方法对 + `.d.ts` 同步 + 四运行时回放。
- 全部经 032–035 契约单一来源，零平行定义。

**Non-Goals:**

- 不动 C ABI/JVM/Go；不新增异步语义模式（沿用既有同步+异步 Node 模式与 GIL 释放模式）；不做 playground。

## Decisions

### D1 方法命名与签名

Python：模型调用不依赖方言专属 SQL 引擎实例，沿用 explain/workload 的自由函数口径；模块级函数 `liannu.mongo(request, product, declared_version)`、`liannu.es(...)`、`liannu.redis(...)`、`liannu.milvus(...)` 接收请求 JSON 文本与显式来源声明（ES 另接 targets，Milvus 另接 endpoint），返回递归冻结的 `ModelEnvelope` dataclass。Node/WASM：模块级或 Engine 外的自由函数对 `mongo_text/mongo`、`es_text/es`、`redis_text/redis`、`milvus_text/milvus`（`_text` 收发规范 JSON 字符串，Value 版走 serde 桥）；Node 另提供每模型一个线程池异步方法，结果与同步文本方法逐字节一致。

### D2 类型桩生成管线

`gen_ts_types/core.rs` 生成 `ModelEnvelope` 与四个模型 payload 类型，`ts_types_sync` 守卫自动钉漂移；Node 声明由 napi 从函数签名生成；Python 门面用 `__init__.pyi` 声明模型外壳与新函数，回放测试核对运行时字段和不可变行为；Go/Java 生成器不动（不经 C ABI）。

### D3 回放与错误映射

python/tests/test_replay.py、`node --test` replay、wasm replay 各增四模型向量（复用 corpus/mongo|es|redis|milvus cases，同源不复制）；Python 扩展在解码输入后复制到 Rust 所有权，再经 `py.detach` 执行解析与分析，模型 verdict=ERROR 作为外壳对象返回；Node 异步模型方法在线程池运行并与同步文本结果一致；WASM import 表不变（`import_guard` 直接复验）。

### D4 napi/wasm 构建前置

Node：`napi build --platform --dts binding.d.ts` 后跑 replay（AGENTS 门禁既有命令）；WASM：`wasm-pack build --target web --out-dir pkg` 后跑 import_guard 与 replay（out-dir 以 crate 目录为基准）。两个包的平台子包版本 bump 属发布事务，不在本变更。

## Risks / Trade-offs

- [四个绑定 × 四模型的机械重复] → 同源语料 + 生成器单一来源，重复只在薄胶水层。
- [Node 平台子包与版本矩阵] → 本变更不发布；发布按 ADR-0077 staged publishing 走，版本 bump 三处同步（教训在档）。

## Migration Plan

1. Python → Node → WASM 顺序接线（各自测试绿再进下一个）。
2. 回退：移除方法注册与生成器登记即回 032–035 状态。

## Open Questions

（无。）
