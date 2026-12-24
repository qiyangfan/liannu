# Tasks

## 1. 登记表生成管线

- [x] 1.1 冻结官方元数据快照入库（commands.json ≤7.2 + Redis 8.12 per-command JSON 增补）并写 `examples/gen_redis_commands.rs` 产出 `src/redis/commands_data.rs` 静态表；验证：生成可复现（两次生成逐字节一致），每条登记含 flags/复杂度类别/ACL 注记/证据等级/来源。
- [x] 1.2 人工甄别生成物（52 条 Valkey 差异与 Redis 8 模块域命令逐条过，弃用命令标注 replaced_by），冻结入库；验证：`KEYS`/`SCAN`/`FLUSHALL`/`SET`/`EVAL`/`CONFIG` 关键条目抽查与官方页一致，无 `DESTRUCTIVE`/`DANGEROUS` 撞名。

## 2. 模块与规则（测试先行）

- [x] 2.1 先写失败测试：六个拦截码各一拦截一放行、UNKNOWN_COMMAND fail-closed、inline/对象形态拒绝、arity 不合 ERROR、Valkey 声明不改变判定、报告无运行事实字段；验证：新增测试按预期失败。
- [x] 2.2 落地 `src/redis/`（输入类型、登记表读取、六规则、`RedisFinding`、三态判定）与门面入口；验证：`cargo test --locked -p liannu` 全绿，2.1 转绿。
- [x] 2.3 外壳承载接线（model=redis、证据类别=静态请求、负载整体挂载）；验证：外壳字段断言测试通过，031 外壳门禁不受影响。

## 3. 契约与语料

- [x] 3.1 `RedisInput`/模型负载登记 `gen_contracts.rs` + `contracts_sync.rs` 断言；验证：`cargo test --locked -p liannu --test contracts_sync` 通过。
- [x] 3.2 `corpus/redis/` 语料（六码拦截+放行成对、UNKNOWN_COMMAND、两类 ERROR、Valkey 对照）+ `gen_redis_corpus.rs` + `tests/redis_replay.rs`；验证：`cargo test --locked -p liannu --test redis_replay` 通过。
- [x] 3.3 WASM 与依赖门禁；验证：`cargo check --locked -p liannu --target wasm32-unknown-unknown`、`cargo machete`、`cargo deny check` 通过。

## 4. CLI 接线

- [x] 4.1 `liannu redis` 子命令（文件/stdin、规范 JSON 输出、退出码 0/1/2）；验证：与核心库函数输出逐字节一致的集成断言，`liannu redis --help` 文本齐全。
- [x] 4.2 AGENTS.md 门禁清单增 `redis_replay` 行；blueprint 第 15 节 Redis 状态更新；验证：文档与 `openspec list` 状态一致。

## 5. 记账与验收

- [x] 5.1 ADR-0087 篇末增补 Redis 契约落地裁决；验证：ADR 索引可定位，无新建 ADR 文件。
- [x] 5.2 全门禁：fmt/clippy/test/覆盖率 71/machete/deny/wasm32；验证：AGENTS.md 门禁逐条记录结果。
- [x] 5.3 `openspec validate --strict`；验证：delta 能力名 `redis-analysis` 与 proposal 一致，无错误无警告。
