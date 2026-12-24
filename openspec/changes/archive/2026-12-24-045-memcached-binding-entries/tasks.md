# Tasks

## 1. Python 绑定

- [x] 1.1 `memcached` 模型调用 + `__init__.pyi` 类型桩 + 一一对应清单扩展；验证：Python 回归全绿（uv build 后从 wheel 手拷 `.so` 保证仓内新鲜度），与 CLI 输出逐字节一致断言通过。

## 2. Node/WASM 绑定

- [x] 2.1 Node 十三个操作（同步/异步成对）+ 契约 `.d.ts` 再生成；验证：`node --test crates/liannu-node/test/replay.test.mjs` 全绿。
- [x] 2.2 WASM 方法面同步 + 语料回放扩 memcached；验证：wasm-pack 重建后 `node --test packages/wasm/test/replay.test.mjs` 全绿，`import_guard` 白名单不变通过。

## 3. 记账与验收

- [x] 3.1 `openspec validate --strict`；验证：delta 能力名 `python-api`、`python-binding`、`node-binding`、`wasm-binding` 与 proposal 一致，无错误无警告。
