# Design

## Context

Node/WASM 面公开十三操作，Python Engine 缺 analyze/lineage/catalog/format 四面。
方法形状无新语义：全部镜像 napi 绑定的同名实现，pyo3 侧只是类型转换与异常映射。

## Goals / Non-Goals

**Goals:**

- PyEngine 四方法（analyze/lineage/catalog/format）+ 门面包装 + 两份 `.pyi` 桩 +
  与 CLI 逐字节一致断言。

**Non-Goals:**

- 不加线程池/异步语义；不动 C/JVM/Go；不改契约 JSON 文件。

## Decisions

### D1 方法形状镜像 napi 同名实现

`analyze`/`lineage` 走内核 `Engine::analyze`（catalog 经既有 `catalog_from_py` 归一）；
`catalog` 走 `build_from_ddl`（无目录返回 `"null"`，门面转 None，与 Node catalog 同口径）；
`format` 走 `format_report`（options dict 经 json.dumps→FormatOptions 归一，
与 catalog 参数同一套 JSON 归一路径）。方言取 `inner.dialect()`，不新增存储字段。

### D2 测试同源

四方法各与对应 CLI 子命令（analyze/lineage/catalog/format --json）逐字节对照；
经 `uv build`→wheel 手拷 `.so` 的新鲜度纪律照用。

## Risks / Trade-offs

（无——纯方法面补齐，语义全部照用既有裁决。）

## Migration Plan

1. 四方法 + 门面 + 桩 + 回放 → `openspec validate --strict`。
2. 回退：移除四方法，其余零触碰。

## Open Questions

（无。）
