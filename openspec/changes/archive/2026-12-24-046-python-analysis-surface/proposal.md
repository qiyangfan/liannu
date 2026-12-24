# Proposal

## Why

Python 门面（孔明的接入面）与 Node/WASM 面存在可见不对称：JS 面公开十三个操作，
Python Engine 缺 `analyze`（统一分析信封）、`lineage`、`catalog`（DDL 目录构造）、
`format` 四面——同一段调用方代码在两个绑定面拿到的能力不同，「一个内核、多个入口」
的跨入口一致性故事在评估时一眼露怯。4.0.0 未发布，此刻补齐零破坏；方法形状全部
镜像 napi 既有同名实现，无新绑定语义。

## What Changes

- `python-api`（MODIFIED）：接口面补齐为 check、guard、advisory、analyze、lineage、
  format、interpret、explain、workload 九个 SQL 调用与 `Engine.catalog` 目录构造；
  `analyze` 返回统一分析信封（判定 + 审核 + 血缘 + 画像），`format` 返回 `format/1`。
- `python-binding`（MODIFIED）：「接口与契约一一对应」清单同步九个调用与目录构造；
  新方法与对应 CLI 子命令输出逐字节一致。
- 一致性验证扩展：pytest 增 analyze/lineage/catalog/format 与 CLI 逐字节对照。

## Non-goals

- 不加异步/线程池语义（Python 面 `py.detach` 既有口径照用）。
- 不动 C/JVM/Go 绑定与契约 JSON 文件。
- 不动 Node/WASM 面（它们已是十三个操作）。

## Capabilities

### New Capabilities

（无——既有能力域的方法面补齐，不改行为契约。）

### Modified Capabilities

- `python-api`：接口面枚举补齐九个调用与目录构造。
- `python-binding`：一一对应清单与逐字节一致性要求扩展。

## Impact

- `crates/liannu-python`：PyEngine 新增四方法（analyze/lineage/catalog/format）。
- `python/liannu`：Engine 四个包装方法与两份 `.pyi` 类型桩。
- 测试：`python/tests/test_replay.py` 增与 CLI 逐字节一致断言。
- 规格：`python-api`、`python-binding` delta；归档时同步主规格。
