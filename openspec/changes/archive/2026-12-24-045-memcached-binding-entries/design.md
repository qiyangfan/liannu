# Design

## Context

037 已为四个非 SQL 模型接好 Python/Node/WASM 绑定，形状固定：每模型一个方法、契约类型桩、语料同源逐字节一致回放、Node 同步+线程池异步成组。Memcached 是同形状的第五个绑定接线，无新绑定语义。

## Goals / Non-Goals

**Goals:**

- 四个绑定面各增一个 memcached 方法与类型桩，回放覆盖。

**Non-Goals:**

- 不动 C/JVM/Go；不新增异步语义；不动导入表白名单。

## Decisions

### D1 方法形状与命名

照 037：Python `memcached(...)` 自由调用、Node 同步 `memcachedText`/`memcached` 与线程池异步 `memcachedAsync` 成组、WASM 提供 `memcachedText`/`memcached` 两种同步形式。输入为 Memcached 命令数组请求文档 + 显式来源声明，输出 `model-envelope/1`。

### D2 回放同源

回放样例与 `corpus/memcached` 同源；Python 真引擎验证注意仓内 `.so` 新鲜度纪律（uv build 后从 wheel 手拷）。

## Risks / Trade-offs

（无——纯接线，语义全部照用既有裁决。）

## Migration Plan

1. 四绑定方法 + 类型桩 + 回放 → `openspec validate --strict`。
2. 回退：移除一方法，037 既有四模型方法零触碰。

## Open Questions

（无。）
