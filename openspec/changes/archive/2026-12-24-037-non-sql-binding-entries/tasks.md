# Tasks

## 1. Python 绑定

- [x] 1.1 pyo3 模块级函数 `mongo/es/redis/milvus` 接收 JSON 文本与来源声明，复制输入后用 `py.detach` 调核心；薄门面返回递归冻结的 `ModelEnvelope`；验证：Python 单测与既有回归全绿。
- [x] 1.2 `python/liannu/__init__.pyi` 覆盖公开门面与四个模型调用，类型声明与递归冻结运行时对象一致；验证：类型检查器零告警且 wheel 含 `.pyi`。
- [x] 1.3 `python/tests/test_replay.py` 增四模型向量（同源 corpus）、冻结对象行为断言与 `to_json()`/CLI 逐字节一致断言；验证：`pytest python/tests` 通过（先核仓内 .so 新鲜度，build 后手动拷）。

## 2. Node 绑定

- [x] 2.1 napi 同步方法 `mongo_text/mongo`、`es_text/es`、`redis_text/redis`、`milvus_text/milvus` 与线程池异步方法 `mongo_async/es_async/redis_async/milvus_async`；验证：异步输出与对应文本方法逐字节相同，`cargo test --locked -p liannu-node` 通过。
- [x] 2.2 `gen_ts_types/core.rs` 增模型类型 + `ts_types_sync` 守卫；验证：`cargo test --locked -p liannu --test ts_types_sync` 通过。
- [x] 2.3 `crates/liannu-node` 构建（`napi build --platform --dts binding.d.ts`）+ `node --test crates/liannu-node/test/replay.test.mjs` 增四模型向量；验证：回放逐字节一致。

## 3. WASM 绑定

- [x] 3.1 wasm-bindgen 方法对与 Node 同名；验证：`cargo test --locked -p liannu-wasm` 通过。
- [x] 3.2 `wasm-pack build --target web --out-dir pkg` + `import_guard`（导入表白名单不变）+ `node --test packages/wasm/test/replay.test.mjs` 增四模型向量；验证：两测试通过。
- [x] 3.3 四运行时冒烟（Node/浏览器/Deno/Bun 回放向量）；验证：冒烟脚本输出逐字节一致记录。

## 4. 验收

- [x] 4.1 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/wasm32/各绑定回放；验证：AGENTS.md 门禁逐条记录。
- [x] 4.2 `openspec validate --strict`；验证：delta 与 proposal 的四个绑定能力名一致，无错误无警告。
